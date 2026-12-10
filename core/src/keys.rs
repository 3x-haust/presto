use bip39::{Language, Mnemonic};
use data_encoding::BASE32_NOPAD;
use sha2::{Digest, Sha256};
use zeroize::Zeroizing;

use crate::crypto::{self, Kdf, SecretBytes};
use crate::error::{Error, Result};

const SECRET_KEY_PREFIX: &str = "P1";
const SECRET_ENTROPY: usize = 16;
const SECRET_CHECK: usize = 4;
const RECOVERY_WORD_COUNTS: [usize; 5] = [12, 15, 18, 21, 24];

#[derive(Clone)]
pub struct SecretKey(Zeroizing<[u8; SECRET_ENTROPY]>);

impl SecretKey {
    pub fn generate() -> Self {
        SecretKey(Zeroizing::new(crypto::random::<SECRET_ENTROPY>()))
    }

    pub fn bytes(&self) -> &[u8] {
        self.0.as_ref()
    }

    fn check(entropy: &[u8]) -> [u8; SECRET_CHECK] {
        let digest = Sha256::digest([b"presto/v1/secret-key|".as_slice(), entropy].concat());
        digest[..SECRET_CHECK]
            .try_into()
            .expect("digest is longer than the check")
    }

    pub fn display(&self) -> Zeroizing<String> {
        let mut raw = Zeroizing::new(Vec::with_capacity(SECRET_ENTROPY + SECRET_CHECK));
        raw.extend_from_slice(self.bytes());
        raw.extend_from_slice(&Self::check(self.bytes()));
        let text = Zeroizing::new(BASE32_NOPAD.encode(&raw));
        let groups: Vec<&str> = text
            .as_bytes()
            .chunks(4)
            .map(|c| std::str::from_utf8(c).expect("base32 is ascii"))
            .collect();
        Zeroizing::new(format!("{SECRET_KEY_PREFIX}-{}", groups.join("-")))
    }

    pub fn parse(text: &str) -> Result<Self> {
        let mut clean: Zeroizing<String> = Zeroizing::new(
            text.chars()
                .filter(|c| c.is_ascii_alphanumeric())
                .map(|c| match c.to_ascii_uppercase() {
                    '0' => 'O',
                    '1' => 'I',
                    '8' => 'B',
                    other => other,
                })
                .collect(),
        );
        let prefix = "PI";
        if clean.starts_with(prefix) && clean.len() == prefix.len() + 32 {
            clean.drain(..prefix.len());
        }
        let raw = Zeroizing::new(
            BASE32_NOPAD
                .decode(clean.as_bytes())
                .map_err(|_| Error::InvalidSecretKey)?,
        );
        if raw.len() != SECRET_ENTROPY + SECRET_CHECK {
            return Err(Error::InvalidSecretKey);
        }
        let (entropy, check) = raw.split_at(SECRET_ENTROPY);
        if !crypto::ct_eq(check, &Self::check(entropy)) {
            return Err(Error::InvalidSecretKey);
        }
        Ok(SecretKey(Zeroizing::new(
            entropy.try_into().expect("length checked"),
        )))
    }
}

pub fn password_kek(
    kdf: &Kdf,
    password: &str,
    secret_key: &SecretKey,
    salt: &[u8],
    vault_id: &str,
) -> Result<SecretBytes> {
    let pw = crypto::normalize_password(password);
    let stretched = crypto::argon2id(kdf, pw.as_bytes(), salt)?;
    let mut ikm = Zeroizing::new(Vec::with_capacity(crypto::KEY_LEN + SECRET_ENTROPY));
    ikm.extend_from_slice(stretched.as_ref());
    ikm.extend_from_slice(secret_key.bytes());
    Ok(crypto::hkdf(
        &ikm,
        salt,
        &format!("presto/v1/kek-pw|{vault_id}"),
    ))
}

#[derive(Clone)]
pub struct RecoveryKey(Zeroizing<String>);

impl RecoveryKey {
    pub fn generate() -> Self {
        let entropy = Zeroizing::new(crypto::random::<16>());
        let words = Mnemonic::from_entropy_in(Language::English, entropy.as_ref())
            .expect("16 bytes is valid BIP39 entropy");
        RecoveryKey(Zeroizing::new(words.words().collect::<Vec<_>>().join(" ")))
    }

    pub fn parse(text: &str) -> Result<Self> {
        let words = words_in(text);
        let count = words.split(' ').filter(|w| !w.is_empty()).count();
        if !RECOVERY_WORD_COUNTS.contains(&count) {
            return Err(Error::InvalidRecovery);
        }
        Mnemonic::parse_in_normalized(Language::English, &words)
            .map_err(|_| Error::InvalidRecovery)?;
        Ok(RecoveryKey(words))
    }

    pub fn entropy(&self) -> Result<Zeroizing<Vec<u8>>> {
        let m = Mnemonic::parse_in_normalized(Language::English, &self.0)
            .map_err(|_| Error::InvalidRecovery)?;
        Ok(Zeroizing::new(m.to_entropy()))
    }

    pub fn from_entropy(entropy: &[u8]) -> Result<Self> {
        let m = Mnemonic::from_entropy_in(Language::English, entropy)
            .map_err(|_| Error::InvalidRecovery)?;
        Ok(RecoveryKey(Zeroizing::new(
            m.words().collect::<Vec<_>>().join(" "),
        )))
    }

    pub fn phrase(&self) -> &str {
        &self.0
    }

    pub fn words(&self) -> Vec<&str> {
        self.0.split(' ').collect()
    }

    pub fn kek(&self, kdf: &Kdf, salt: &[u8]) -> Result<SecretBytes> {
        crypto::argon2id(kdf, self.0.as_bytes(), salt)
    }

    pub fn file(&self, secret_key: Option<&SecretKey>, vault_id: &str) -> Zeroizing<String> {
        let mut out = String::new();
        out.push_str("Presto recovery kit\n\n");
        out.push_str("What you will need this for:\n");
        out.push_str("- Opening your Presto vault on a new device\n");
        out.push_str("- Setting a new vault password when you forgot it\n\n");
        out.push_str("Anyone with this file can open your vault. Keep it outside this device:\n");
        out.push_str(
            "printed, or in an offline backup. Presto cannot reset or recover it for you.\n\n",
        );
        out.push_str(&format!("Vault: {vault_id}\n"));
        if let Some(sk) = secret_key {
            out.push_str(&format!("Secret key: {}\n", sk.display().as_str()));
        }
        out.push_str("\n-----BEGIN PRESTO RECOVERY KEY-----\n");
        for (i, w) in self.words().iter().enumerate() {
            out.push_str(&format!("{:02}. {w}\n", i + 1));
        }
        out.push_str("-----END PRESTO RECOVERY KEY-----\n\n");
        out.push_str("Copy/paste recovery key:\n");
        out.push_str(self.phrase());
        out.push('\n');
        Zeroizing::new(out)
    }
}

fn bip39_tokens(text: &str) -> Option<Vec<String>> {
    let list = Language::English.word_list();
    let mut words = Vec::new();
    for raw in text.split(|c: char| !c.is_ascii_alphabetic()) {
        if raw.is_empty() {
            continue;
        }
        let w = raw.to_ascii_lowercase();
        if list.binary_search(&w.as_str()).is_err() {
            return None;
        }
        words.push(w);
    }
    Some(words)
}

pub fn words_in(text: &str) -> Zeroizing<String> {
    let begin = "BEGIN PRESTO RECOVERY KEY";
    let end = "END PRESTO RECOVERY KEY";
    let body = match (text.find(begin), text.find(end)) {
        (Some(b), Some(e)) if e > b => &text[b + begin.len()..e],
        _ => text,
    };
    let lines: Vec<Vec<String>> = body
        .lines()
        .filter_map(bip39_tokens)
        .filter(|w| !w.is_empty())
        .collect();
    let total = lines.iter().map(Vec::len).sum();
    if !RECOVERY_WORD_COUNTS.contains(&total)
        && let Some(line) = lines
            .iter()
            .find(|words| RECOVERY_WORD_COUNTS.contains(&words.len()))
    {
        return Zeroizing::new(line.join(" "));
    }
    Zeroizing::new(lines.into_iter().flatten().collect::<Vec<_>>().join(" "))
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

    #[test]
    fn recovery_kek_matches_reference_vector() {
        let words = Mnemonic::from_entropy(&hex("77777777777777777777777777777777")).unwrap();
        let phrase = words.words().collect::<Vec<_>>().join(" ");
        assert_eq!(
            phrase,
            "jazz roof tape upon jazz roof tape upon jazz roof tape urban"
        );
        let rk = RecoveryKey::parse(&phrase).unwrap();
        let kek = rk
            .kek(&Kdf::DEFAULT, &hex("0f0e0d0c0b0a09080706050403020100"))
            .unwrap();
        assert_eq!(
            kek.to_vec(),
            hex("a5929dcca9096e3d6372c90d3ebc84dca57cd478ae04ae2e49092abc82533ceb")
        );
    }

    #[test]
    fn recovery_words_are_found_in_a_pasted_file() {
        let rk = RecoveryKey::generate();
        let sk = SecretKey::generate();
        let file = rk.file(Some(&sk), "v1");
        let back = RecoveryKey::parse(&file.replace(sk.display().as_str(), "")).unwrap();
        assert_eq!(back.phrase(), rk.phrase());
        assert_eq!(
            RecoveryKey::parse(&rk.phrase().to_uppercase())
                .unwrap()
                .phrase(),
            rk.phrase()
        );
    }

    #[test]
    fn a_wrapped_24_word_recovery_key_uses_both_lines() {
        let key = RecoveryKey::from_entropy(&[42; 32]).unwrap();
        let words = key.words();
        let wrapped = format!("{}\r\n{}", words[..12].join(" "), words[12..].join(" "));
        let parsed = RecoveryKey::parse(&wrapped).unwrap();
        assert_eq!(parsed.entropy().unwrap().as_slice(), &[42; 32]);
    }

    #[test]
    fn recovery_checksum_is_enforced() {
        let bad = "jazz roof tape upon jazz roof tape upon jazz roof tape upon";
        assert!(matches!(
            RecoveryKey::parse(bad),
            Err(Error::InvalidRecovery)
        ));
        assert!(RecoveryKey::parse("jazz roof").is_err());
    }

    #[test]
    fn secret_key_round_trips_and_catches_typos() {
        let sk = SecretKey::generate();
        let shown = sk.display();
        assert!(shown.starts_with("P1-"));
        assert_eq!(SecretKey::parse(&shown).unwrap().bytes(), sk.bytes());
        assert_eq!(
            SecretKey::parse(&shown.to_lowercase().replace('-', " "))
                .unwrap()
                .bytes(),
            sk.bytes()
        );
        let mut typo: Vec<char> = shown.chars().collect();
        let i = 5;
        typo[i] = if typo[i] == 'A' { 'B' } else { 'A' };
        assert!(SecretKey::parse(&typo.into_iter().collect::<String>()).is_err());
    }
}
