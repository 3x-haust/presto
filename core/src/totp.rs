use data_encoding::BASE32_NOPAD;
use hmac::{Hmac, KeyInit, Mac};
use zeroize::Zeroizing;

use crate::error::{Error, Result};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Algorithm {
    Sha1,
    Sha256,
    Sha512,
}

pub struct Totp {
    secret: Zeroizing<Vec<u8>>,
    pub digits: u32,
    pub period: u64,
    pub algorithm: Algorithm,
}

impl Totp {
    pub fn parse(text: &str) -> Result<Totp> {
        let text = text.trim();
        let mut totp = Totp {
            secret: Zeroizing::new(Vec::new()),
            digits: 6,
            period: 30,
            algorithm: Algorithm::Sha1,
        };
        let secret = if let Some(rest) = text.strip_prefix("otpauth://") {
            let url = url::Url::parse(&format!("otpauth://{rest}"))
                .map_err(|_| Error::Invalid("bad otpauth link".into()))?;
            if url.host_str() != Some("totp") {
                return Err(Error::Invalid(
                    "only time-based codes (totp) are supported".into(),
                ));
            }
            let mut secret = None;
            for (k, v) in url.query_pairs() {
                match k.as_ref() {
                    "secret" => secret = Some(Zeroizing::new(v.into_owned())),
                    "digits" => {
                        totp.digits = v.parse().map_err(|_| Error::Invalid("bad digits".into()))?
                    }
                    "period" => {
                        totp.period = v.parse().map_err(|_| Error::Invalid("bad period".into()))?
                    }
                    "algorithm" => {
                        totp.algorithm = match v.to_ascii_uppercase().as_str() {
                            "SHA1" => Algorithm::Sha1,
                            "SHA256" => Algorithm::Sha256,
                            "SHA512" => Algorithm::Sha512,
                            _ => return Err(Error::Invalid("unknown algorithm".into())),
                        }
                    }
                    _ => {}
                }
            }
            secret.ok_or_else(|| Error::Invalid("otpauth link has no secret".into()))?
        } else {
            Zeroizing::new(text.to_owned())
        };
        let clean: Zeroizing<String> = Zeroizing::new(
            secret
                .chars()
                .filter(|c| !c.is_whitespace() && *c != '-' && *c != '=')
                .map(|c| c.to_ascii_uppercase())
                .collect(),
        );
        totp.secret = Zeroizing::new(
            BASE32_NOPAD
                .decode(clean.as_bytes())
                .map_err(|_| Error::Invalid("the 2FA key is not base32".into()))?,
        );
        if totp.secret.is_empty() || !(6..=8).contains(&totp.digits) || totp.period == 0 {
            return Err(Error::Invalid("bad 2FA settings".into()));
        }
        Ok(totp)
    }

    pub fn code_at(&self, unix_secs: u64) -> String {
        let counter = (unix_secs / self.period).to_be_bytes();
        let mac = match self.algorithm {
            Algorithm::Sha1 => mac::<Hmac<sha1::Sha1>>(&self.secret, &counter),
            Algorithm::Sha256 => mac::<Hmac<sha2::Sha256>>(&self.secret, &counter),
            Algorithm::Sha512 => mac::<Hmac<sha2::Sha512>>(&self.secret, &counter),
        };
        let off = (mac[mac.len() - 1] & 0x0f) as usize;
        let bin = u32::from_be_bytes([mac[off] & 0x7f, mac[off + 1], mac[off + 2], mac[off + 3]]);
        let code = bin % 10u32.pow(self.digits);
        format!("{code:0width$}", width = self.digits as usize)
    }

    pub fn seconds_left(&self, unix_secs: u64) -> u64 {
        self.period - unix_secs % self.period
    }
}

fn mac<M: Mac + KeyInit>(key: &[u8], msg: &[u8]) -> Vec<u8> {
    let mut m = <M as KeyInit>::new_from_slice(key).expect("HMAC takes any key length");
    m.update(msg);
    m.finalize().into_bytes().to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn b32(s: &str) -> String {
        BASE32_NOPAD.encode(s.as_bytes())
    }

    #[test]
    fn rfc6238_vectors() {
        let sha1 = Totp::parse(&format!(
            "otpauth://totp/x?secret={}&digits=8",
            b32("12345678901234567890")
        ))
        .unwrap();
        assert_eq!(sha1.code_at(59), "94287082");
        assert_eq!(sha1.code_at(1111111109), "07081804");
        assert_eq!(sha1.code_at(20000000000), "65353130");
        let key256 = b32("12345678901234567890123456789012");
        let sha256 = Totp::parse(&format!(
            "otpauth://totp/x?secret={key256}&digits=8&algorithm=SHA256"
        ))
        .unwrap();
        assert_eq!(sha256.code_at(59), "46119246");
        let key512 = b32("1234567890123456789012345678901234567890123456789012345678901234");
        let sha512 = Totp::parse(&format!(
            "otpauth://totp/x?secret={key512}&digits=8&algorithm=SHA512"
        ))
        .unwrap();
        assert_eq!(sha512.code_at(59), "90693936");
    }

    #[test]
    fn plain_keys_with_spaces() {
        let t = Totp::parse("gezd gnbv gy3t qojq gezd gnbv gy3t qojq").unwrap();
        assert_eq!(t.digits, 6);
        assert_eq!(t.code_at(59), "287082");
        assert!(Totp::parse("not base32 !!").is_err());
    }
}
