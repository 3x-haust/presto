use argon2::{Algorithm, Argon2, Params, Version};
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{Key, XChaCha20Poly1305, XNonce};
use hkdf::Hkdf;
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use unicode_normalization::UnicodeNormalization;
use zeroize::Zeroizing;

use crate::error::{Error, Result};

pub const KEY_LEN: usize = 32;
pub const NONCE_LEN: usize = 24;
pub const TAG_LEN: usize = 16;
pub const SALT_LEN: usize = 16;

pub type SecretBytes = Zeroizing<[u8; KEY_LEN]>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Kdf {
    pub alg: KdfAlg,
    pub iterations: u32,
    #[serde(rename = "memoryKiB")]
    pub memory_kib: u32,
    pub parallelism: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum KdfAlg {
    Argon2id,
}

impl Kdf {
    pub const DEFAULT: Kdf = Kdf {
        alg: KdfAlg::Argon2id,
        iterations: 3,
        memory_kib: 65536,
        parallelism: 4,
    };

    pub fn check(&self) -> Result<()> {
        if self.iterations < 3
            || self.memory_kib < 65536
            || self.parallelism < 1
            || self.parallelism > 16
        {
            return Err(Error::Format(
                "key derivation settings are weaker than allowed".into(),
            ));
        }
        if self.memory_kib > 4 * 1024 * 1024 || self.iterations > 64 {
            return Err(Error::Format(
                "key derivation settings are out of range".into(),
            ));
        }
        Ok(())
    }
}

pub fn random<const N: usize>() -> [u8; N] {
    let mut out = [0u8; N];
    getrandom::fill(&mut out).expect("operating system random source failed");
    out
}

pub fn random_key() -> SecretBytes {
    Zeroizing::new(random::<KEY_LEN>())
}

pub fn b64(bytes: &[u8]) -> String {
    URL_SAFE_NO_PAD.encode(bytes)
}

pub fn unb64(text: &str) -> Result<Vec<u8>> {
    URL_SAFE_NO_PAD
        .decode(text.as_bytes())
        .map_err(|_| Error::Format("bad base64url".into()))
}

pub fn normalize_password(password: &str) -> Zeroizing<String> {
    Zeroizing::new(password.nfkc().collect())
}

pub fn argon2id(kdf: &Kdf, secret: &[u8], salt: &[u8]) -> Result<SecretBytes> {
    kdf.check()?;
    let params = Params::new(
        kdf.memory_kib,
        kdf.iterations,
        kdf.parallelism,
        Some(KEY_LEN),
    )
    .map_err(|e| Error::Crypto(format!("argon2 params: {e}")))?;
    let argon = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let mut out = Zeroizing::new([0u8; KEY_LEN]);
    argon
        .hash_password_into(secret, salt, out.as_mut())
        .map_err(|e| Error::Crypto(format!("argon2: {e}")))?;
    Ok(out)
}

pub fn hkdf(ikm: &[u8], salt: &[u8], info: &str) -> SecretBytes {
    let hk = Hkdf::<Sha256>::new(Some(salt), ikm);
    let mut out = Zeroizing::new([0u8; KEY_LEN]);
    hk.expand(info.as_bytes(), out.as_mut())
        .expect("32 bytes is a valid HKDF-SHA256 length");
    out
}

pub fn seal(key: &[u8; KEY_LEN], plaintext: &[u8], ad: &str) -> String {
    seal_with_nonce(key, &random::<NONCE_LEN>(), plaintext, ad)
}

pub fn seal_with_nonce(
    key: &[u8; KEY_LEN],
    nonce: &[u8; NONCE_LEN],
    plaintext: &[u8],
    ad: &str,
) -> String {
    let cipher = XChaCha20Poly1305::new(&Key::from(*key));
    let body = cipher
        .encrypt(
            &XNonce::from(*nonce),
            Payload {
                msg: plaintext,
                aad: ad.as_bytes(),
            },
        )
        .expect("XChaCha20-Poly1305 accepts any message this size");
    let mut out = Vec::with_capacity(NONCE_LEN + body.len());
    out.extend_from_slice(nonce);
    out.extend_from_slice(&body);
    b64(&out)
}

pub fn open(key: &[u8; KEY_LEN], sealed: &str, ad: &str) -> Result<Zeroizing<Vec<u8>>> {
    let raw = unb64(sealed)?;
    if raw.len() < NONCE_LEN + TAG_LEN {
        return Err(Error::Format("sealed value too short".into()));
    }
    let (nonce, body) = raw.split_at(NONCE_LEN);
    let nonce: [u8; NONCE_LEN] = nonce.try_into().expect("split at nonce length");
    let cipher = XChaCha20Poly1305::new(&Key::from(*key));
    cipher
        .decrypt(
            &XNonce::from(nonce),
            Payload {
                msg: body,
                aad: ad.as_bytes(),
            },
        )
        .map(Zeroizing::new)
        .map_err(|_| Error::Decrypt)
}

pub fn open_key(key: &[u8; KEY_LEN], sealed: &str, ad: &str) -> Result<SecretBytes> {
    let plain = open(key, sealed, ad)?;
    let arr: [u8; KEY_LEN] = plain
        .as_slice()
        .try_into()
        .map_err(|_| Error::Format("wrapped key has the wrong length".into()))?;
    Ok(Zeroizing::new(arr))
}

pub fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    use subtle::ConstantTimeEq;
    a.len() == b.len() && bool::from(a.ct_eq(b))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(s: &str) -> Vec<u8> {
        (0..s.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
            .collect()
    }

    fn arr<const N: usize>(s: &str) -> [u8; N] {
        hex(s).try_into().unwrap()
    }

    #[test]
    fn argon2id_matches_reference_vector() {
        let pw = normalize_password("correct horse 배터리");
        let kek = argon2id(
            &Kdf::DEFAULT,
            pw.as_bytes(),
            &hex("000102030405060708090a0b0c0d0e0f"),
        )
        .unwrap();
        assert_eq!(
            kek.to_vec(),
            hex("22f7264da69168469cb8f58c24fe2d381e9cf37b63f42315fef4e38b0ab72962")
        );
    }

    #[test]
    fn seal_matches_reference_vector() {
        let key = arr::<32>("22f7264da69168469cb8f58c24fe2d381e9cf37b63f42315fef4e38b0ab72962");
        let vk = hex("1111111111111111111111111111111111111111111111111111111111111111");
        let nonce = arr::<24>("222222222222222222222222222222222222222222222222");
        let sealed = seal_with_nonce(&key, &nonce, &vk, "YV2|key|pw");
        assert_eq!(
            sealed,
            "IiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiKkGauNWRfV3wpcUyAPf5bQaSMx2cKooasHeg2icIMxxz3-V2yRB8uaGjI4fehxLR"
        );
        assert_eq!(open(&key, &sealed, "YV2|key|pw").unwrap().to_vec(), vk);
    }

    #[test]
    fn open_rejects_other_slot_and_tampering() {
        let key = *random_key();
        let sealed = seal(&key, b"hello", "a");
        assert!(matches!(open(&key, &sealed, "b"), Err(Error::Decrypt)));
        let mut raw = unb64(&sealed).unwrap();
        let last = raw.len() - 1;
        raw[last] ^= 1;
        assert!(matches!(open(&key, &b64(&raw), "a"), Err(Error::Decrypt)));
        assert!(open(&random_key(), &sealed, "a").is_err());
    }

    #[test]
    fn weak_kdf_is_refused() {
        let weak = Kdf {
            iterations: 1,
            ..Kdf::DEFAULT
        };
        assert!(argon2id(&weak, b"x", &[0u8; 16]).is_err());
    }
}
