use p256::ecdsa::signature::Signer;
use p256::ecdsa::{Signature, SigningKey};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use zeroize::Zeroizing;

use crate::crypto;
use crate::error::{Error, Result};

pub const AAGUID: [u8; 16] = [
    0x9a, 0x3c, 0x52, 0x8e, 0x1f, 0x47, 0x4d, 0x2b, 0xb6, 0x0e, 0x7c, 0x31, 0x88, 0x5f, 0xa4, 0x13,
];

const UP: u8 = 0x01;
const UV: u8 = 0x04;
const BE: u8 = 0x08;
const BS: u8 = 0x10;
const AT: u8 = 0x40;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Passkey {
    pub credential_id: String,
    pub rp_id: String,
    pub user_handle: String,
    #[serde(default)]
    pub user_name: String,
    #[serde(default)]
    pub display_name: String,
    pub key: String,
    pub created_at: u64,
}

pub struct Registration {
    pub passkey: Passkey,
    pub credential_id: Vec<u8>,
    pub authenticator_data: Vec<u8>,
    pub attestation_object: Vec<u8>,
    pub public_key_cose: Vec<u8>,
    pub public_key_spki: Vec<u8>,
}

pub struct Assertion {
    pub credential_id: Vec<u8>,
    pub authenticator_data: Vec<u8>,
    pub signature: Vec<u8>,
    pub user_handle: Vec<u8>,
}

pub fn rp_id_ok(rp_id: &str, origin: &str) -> bool {
    let Ok(u) = url::Url::parse(origin) else {
        return false;
    };
    let Some(host) = u.host_str().map(|h| h.to_lowercase()) else {
        return false;
    };
    let local = host == "localhost";
    if u.scheme() != "https" && !local {
        return false;
    }
    let rp = rp_id.trim().to_lowercase();
    if rp.is_empty() {
        return false;
    }
    if rp == host {
        return true;
    }
    let suffix_ok = host.ends_with(&format!(".{rp}"));
    let is_public_suffix = psl::suffix_str(&rp) == Some(rp.as_str());
    suffix_ok && !is_public_suffix && psl::domain_str(&rp).is_some()
}

fn signing_key() -> SigningKey {
    loop {
        let bytes = Zeroizing::new(crypto::random::<32>());
        if let Ok(k) = SigningKey::from_bytes(&(*bytes).into()) {
            return k;
        }
    }
}

fn cbor_head(out: &mut Vec<u8>, major: u8, n: u64) {
    let m = major << 5;
    match n {
        0..=23 => out.push(m | n as u8),
        24..=0xff => out.extend_from_slice(&[m | 24, n as u8]),
        0x100..=0xffff => {
            out.push(m | 25);
            out.extend_from_slice(&(n as u16).to_be_bytes());
        }
        _ => {
            out.push(m | 26);
            out.extend_from_slice(&(n as u32).to_be_bytes());
        }
    }
}

fn cbor_int(out: &mut Vec<u8>, v: i64) {
    if v >= 0 {
        cbor_head(out, 0, v as u64);
    } else {
        cbor_head(out, 1, (-1 - v) as u64);
    }
}

fn cbor_bytes(out: &mut Vec<u8>, b: &[u8]) {
    cbor_head(out, 2, b.len() as u64);
    out.extend_from_slice(b);
}

fn cbor_text(out: &mut Vec<u8>, s: &str) {
    cbor_head(out, 3, s.len() as u64);
    out.extend_from_slice(s.as_bytes());
}

fn cose_key(key: &SigningKey) -> Vec<u8> {
    let point = key.verifying_key().to_encoded_point(false);
    let x = point.x().expect("uncompressed point has x");
    let y = point.y().expect("uncompressed point has y");
    let mut out = Vec::new();
    cbor_head(&mut out, 5, 5);
    cbor_int(&mut out, 1);
    cbor_int(&mut out, 2);
    cbor_int(&mut out, 3);
    cbor_int(&mut out, -7);
    cbor_int(&mut out, -1);
    cbor_int(&mut out, 1);
    cbor_int(&mut out, -2);
    cbor_bytes(&mut out, x);
    cbor_int(&mut out, -3);
    cbor_bytes(&mut out, y);
    out
}

fn auth_data(rp_id: &str, flags: u8, attested: Option<(&[u8], &[u8])>) -> Vec<u8> {
    let mut out = Vec::with_capacity(37 + 200);
    out.extend_from_slice(&Sha256::digest(rp_id.as_bytes()));
    out.push(flags);
    out.extend_from_slice(&0u32.to_be_bytes());
    if let Some((cred_id, cose)) = attested {
        out.extend_from_slice(&AAGUID);
        out.extend_from_slice(&(cred_id.len() as u16).to_be_bytes());
        out.extend_from_slice(cred_id);
        out.extend_from_slice(cose);
    }
    out
}

pub fn create(
    rp_id: &str,
    user_handle: &[u8],
    user_name: &str,
    display_name: &str,
    now: u64,
) -> Result<Registration> {
    if rp_id.is_empty() || user_handle.is_empty() || user_handle.len() > 64 {
        return Err(Error::Invalid("bad passkey request".into()));
    }
    let key = signing_key();
    let cred_id = crypto::random::<16>().to_vec();
    let cose = cose_key(&key);
    let flags = UP | UV | BE | BS | AT;
    let ad = auth_data(rp_id, flags, Some((&cred_id, &cose)));
    let mut att = Vec::new();
    cbor_head(&mut att, 5, 3);
    cbor_text(&mut att, "fmt");
    cbor_text(&mut att, "none");
    cbor_text(&mut att, "attStmt");
    cbor_head(&mut att, 5, 0);
    cbor_text(&mut att, "authData");
    cbor_bytes(&mut att, &ad);
    let spki = {
        use p256::pkcs8::EncodePublicKey;
        key.verifying_key()
            .to_public_key_der()
            .map_err(|_| Error::Format("public key".into()))?
            .as_bytes()
            .to_vec()
    };
    let secret = Zeroizing::new(key.to_bytes().to_vec());
    Ok(Registration {
        passkey: Passkey {
            credential_id: crypto::b64(&cred_id),
            rp_id: rp_id.to_owned(),
            user_handle: crypto::b64(user_handle),
            user_name: user_name.to_owned(),
            display_name: display_name.to_owned(),
            key: crypto::b64(&secret),
            created_at: now,
        },
        credential_id: cred_id,
        authenticator_data: ad,
        attestation_object: att,
        public_key_cose: cose,
        public_key_spki: spki,
    })
}

pub fn assert(
    passkey: &Passkey,
    client_data_hash: &[u8],
    user_verified: bool,
) -> Result<Assertion> {
    if client_data_hash.len() != 32 {
        return Err(Error::Invalid("clientDataHash must be 32 bytes".into()));
    }
    let raw = Zeroizing::new(crypto::unb64(&passkey.key)?);
    let bytes: [u8; 32] = raw
        .as_slice()
        .try_into()
        .map_err(|_| Error::Format("bad passkey key".into()))?;
    let key = SigningKey::from_bytes(&bytes.into())
        .map_err(|_| Error::Format("bad passkey key".into()))?;
    let flags = UP | BE | BS | if user_verified { UV } else { 0 };
    let ad = auth_data(&passkey.rp_id, flags, None);
    let mut msg = ad.clone();
    msg.extend_from_slice(client_data_hash);
    let sig: Signature = key.sign(&msg);
    Ok(Assertion {
        credential_id: crypto::unb64(&passkey.credential_id)?,
        authenticator_data: ad,
        signature: sig.to_der().as_bytes().to_vec(),
        user_handle: crypto::unb64(&passkey.user_handle)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use p256::ecdsa::signature::Verifier;
    use p256::ecdsa::{DerSignature, VerifyingKey};

    fn cose_to_key(cose: &[u8]) -> VerifyingKey {
        let x_at = cose
            .windows(3)
            .position(|w| w == [0x21, 0x58, 0x20])
            .unwrap()
            + 3;
        let y_at = cose
            .windows(3)
            .position(|w| w == [0x22, 0x58, 0x20])
            .unwrap()
            + 3;
        let mut sec1 = vec![4u8];
        sec1.extend_from_slice(&cose[x_at..x_at + 32]);
        sec1.extend_from_slice(&cose[y_at..y_at + 32]);
        VerifyingKey::from_sec1_bytes(&sec1).unwrap()
    }

    #[test]
    fn register_then_sign_in() {
        let reg = create("github.com", b"user-1", "me", "Me", 1).unwrap();
        let ad = &reg.authenticator_data;
        assert_eq!(&ad[..32], Sha256::digest(b"github.com").as_slice());
        assert_eq!(ad[32] & (UP | UV | AT), UP | UV | AT);
        assert_eq!(&ad[37..53], &AAGUID);
        let id_len = u16::from_be_bytes([ad[53], ad[54]]) as usize;
        assert_eq!(&ad[55..55 + id_len], reg.credential_id.as_slice());
        assert_eq!(&ad[55 + id_len..], reg.public_key_cose.as_slice());
        assert_eq!(reg.attestation_object[0], 0xa3);

        let vk = cose_to_key(&reg.public_key_cose);
        let cdh = Sha256::digest(b"{\"type\":\"webauthn.get\"}");
        let a = assert(&reg.passkey, &cdh, true).unwrap();
        assert_eq!(a.user_handle, b"user-1");
        let mut msg = a.authenticator_data.clone();
        msg.extend_from_slice(&cdh);
        let sig = DerSignature::try_from(a.signature.as_slice()).unwrap();
        vk.verify(&msg, &sig).unwrap();
        msg[0] ^= 1;
        assert!(vk.verify(&msg, &sig).is_err());
    }

    #[test]
    fn relying_party_must_match_the_origin() {
        assert!(rp_id_ok("github.com", "https://github.com"));
        assert!(rp_id_ok("github.com", "https://gist.github.com/x"));
        assert!(!rp_id_ok("github.com", "http://github.com"));
        assert!(!rp_id_ok("github.com", "https://github.com.evil.test"));
        assert!(!rp_id_ok("com", "https://github.com"));
        assert!(!rp_id_ok("co.kr", "https://naver.co.kr"));
        assert!(!rp_id_ok("github.io", "https://alice.github.io"));
        assert!(rp_id_ok("localhost", "http://localhost:3000"));
    }
}
