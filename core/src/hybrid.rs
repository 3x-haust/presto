use libcrux_ml_kem::mlkem768::{self, MlKem768Ciphertext, MlKem768PublicKey};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use x25519_dalek::{PublicKey, StaticSecret};
use zeroize::Zeroizing;

use crate::crypto::{self, SecretBytes};
use crate::error::{Error, Result};

const LABEL: &str = "presto/v1/hybrid-x25519-mlkem768";
const MLKEM_PK: usize = 1184;
const MLKEM_CT: usize = 1088;

pub struct Identity {
    seed: Zeroizing<[u8; 96]>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Public {
    pub x25519: String,
    pub mlkem768: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sealed {
    pub eph: String,
    pub kem: String,
    pub data: String,
}

impl Identity {
    pub fn generate() -> Identity {
        Identity {
            seed: Zeroizing::new(crypto::random::<96>()),
        }
    }

    pub fn from_seed(seed: &[u8]) -> Result<Identity> {
        let seed: [u8; 96] = seed
            .try_into()
            .map_err(|_| Error::Format("identity seed must be 96 bytes".into()))?;
        Ok(Identity {
            seed: Zeroizing::new(seed),
        })
    }

    pub fn seed(&self) -> &[u8] {
        self.seed.as_ref()
    }

    fn x25519(&self) -> StaticSecret {
        let mut k = [0u8; 32];
        k.copy_from_slice(&self.seed[..32]);
        StaticSecret::from(k)
    }

    fn mlkem(&self) -> mlkem768::MlKem768KeyPair {
        let mut r = Zeroizing::new([0u8; 64]);
        r.copy_from_slice(&self.seed[32..]);
        mlkem768::generate_key_pair(*r)
    }

    pub fn public(&self) -> Public {
        let x = PublicKey::from(&self.x25519());
        Public {
            x25519: crypto::b64(x.as_bytes()),
            mlkem768: crypto::b64(self.mlkem().pk()),
        }
    }

    pub fn open(&self, sealed: &Sealed, ad: &str) -> Result<Zeroizing<Vec<u8>>> {
        let eph: [u8; 32] = crypto::unb64(&sealed.eph)?
            .try_into()
            .map_err(|_| Error::Format("bad ephemeral key".into()))?;
        let ct: [u8; MLKEM_CT] = crypto::unb64(&sealed.kem)?
            .try_into()
            .map_err(|_| Error::Format("bad ML-KEM ciphertext".into()))?;
        let x_ss = self.x25519().diffie_hellman(&PublicKey::from(eph));
        let pair = self.mlkem();
        let m_ss = mlkem768::decapsulate(pair.private_key(), &MlKem768Ciphertext::from(ct));
        let mine = self.public();
        let key = combine(
            &m_ss,
            x_ss.as_bytes(),
            &eph,
            &crypto::unb64(&mine.x25519)?,
            &ct,
        );
        crypto::open(&key, &sealed.data, ad)
    }
}

pub fn seal(to: &Public, plaintext: &[u8], ad: &str) -> Result<Sealed> {
    let their_x: [u8; 32] = crypto::unb64(&to.x25519)?
        .try_into()
        .map_err(|_| Error::Format("bad X25519 public key".into()))?;
    let their_m: [u8; MLKEM_PK] = crypto::unb64(&to.mlkem768)?
        .try_into()
        .map_err(|_| Error::Format("bad ML-KEM public key".into()))?;
    let their_m = MlKem768PublicKey::from(their_m);
    if !mlkem768::validate_public_key(&their_m) {
        return Err(Error::Format("ML-KEM public key does not validate".into()));
    }
    let eph = StaticSecret::from(crypto::random::<32>());
    let eph_pub = PublicKey::from(&eph);
    let x_ss = eph.diffie_hellman(&PublicKey::from(their_x));
    let (ct, m_ss) = mlkem768::encapsulate(&their_m, crypto::random::<32>());
    let key = combine(
        &m_ss,
        x_ss.as_bytes(),
        eph_pub.as_bytes(),
        &their_x,
        ct.as_slice(),
    );
    Ok(Sealed {
        eph: crypto::b64(eph_pub.as_bytes()),
        kem: crypto::b64(ct.as_slice()),
        data: crypto::seal(&key, plaintext, ad),
    })
}

fn combine(m_ss: &[u8], x_ss: &[u8], x_ct: &[u8], x_pk: &[u8], m_ct: &[u8]) -> SecretBytes {
    let mut ikm = Zeroizing::new(Vec::with_capacity(64 + 32 + 32 + 32));
    ikm.extend_from_slice(m_ss);
    ikm.extend_from_slice(x_ss);
    ikm.extend_from_slice(x_ct);
    ikm.extend_from_slice(x_pk);
    ikm.extend_from_slice(&Sha256::digest(m_ct));
    crypto::hkdf(&ikm, LABEL.as_bytes(), LABEL)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seal_and_open() {
        let bob = Identity::generate();
        let sealed = seal(&bob.public(), b"vault key", "share|1").unwrap();
        assert_eq!(
            bob.open(&sealed, "share|1").unwrap().as_slice(),
            b"vault key"
        );
        assert!(bob.open(&sealed, "share|2").is_err());
        assert!(Identity::generate().open(&sealed, "share|1").is_err());
    }

    #[test]
    fn identity_is_restored_from_its_seed() {
        let a = Identity::generate();
        let b = Identity::from_seed(a.seed()).unwrap();
        assert_eq!(a.public(), b.public());
        let sealed = seal(&a.public(), b"x", "").unwrap();
        assert_eq!(b.open(&sealed, "").unwrap().as_slice(), b"x");
    }

    #[test]
    fn swapping_the_kem_half_breaks_it() {
        let bob = Identity::generate();
        let one = seal(&bob.public(), b"x", "").unwrap();
        let two = seal(&bob.public(), b"x", "").unwrap();
        let mixed = Sealed {
            kem: two.kem,
            ..one
        };
        assert!(bob.open(&mixed, "").is_err());
    }
}
