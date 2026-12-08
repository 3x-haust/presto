use data_encoding::BASE32_NOPAD;
use sha2::{Digest, Sha256};
use zeroize::Zeroizing;

use crate::crypto;
use crate::error::{Error, Result};
use crate::keys::RecoveryKey;

fn mul(mut a: u8, mut b: u8) -> u8 {
    let mut p = 0u8;
    while b != 0 {
        if b & 1 != 0 {
            p ^= a;
        }
        let hi = a & 0x80;
        a <<= 1;
        if hi != 0 {
            a ^= 0x1b;
        }
        b >>= 1;
    }
    p
}

fn inv(a: u8) -> u8 {
    let mut r = 1u8;
    let mut base = a;
    let mut e = 254u8;
    while e > 0 {
        if e & 1 != 0 {
            r = mul(r, base);
        }
        base = mul(base, base);
        e >>= 1;
    }
    r
}

fn eval(coeffs: &[u8], x: u8) -> u8 {
    coeffs.iter().rev().fold(0u8, |acc, c| mul(acc, x) ^ c)
}

#[derive(Clone)]
pub struct Share {
    pub x: u8,
    pub need: u8,
    pub group: [u8; 4],
    pub y: Zeroizing<Vec<u8>>,
}

pub fn split(secret: &[u8], need: u8, count: u8) -> Result<Vec<Share>> {
    if need < 2 || count < need || count > 16 {
        return Err(Error::Invalid(
            "pick 2 to 16 people, and need at least 2 of them".into(),
        ));
    }
    let group = crypto::random::<4>();
    let mut ys: Vec<Zeroizing<Vec<u8>>> = (0..count)
        .map(|_| Zeroizing::new(Vec::with_capacity(secret.len())))
        .collect();
    for &byte in secret {
        let mut coeffs = Zeroizing::new(vec![byte]);
        coeffs.extend_from_slice(&crypto::random::<16>()[..(need - 1) as usize]);
        for (i, y) in ys.iter_mut().enumerate() {
            y.push(eval(&coeffs, i as u8 + 1));
        }
    }
    Ok(ys
        .into_iter()
        .enumerate()
        .map(|(i, y)| Share {
            x: i as u8 + 1,
            need,
            group,
            y,
        })
        .collect())
}

pub fn combine(shares: &[Share]) -> Result<Zeroizing<Vec<u8>>> {
    let first = shares
        .first()
        .ok_or_else(|| Error::Invalid("no pieces".into()))?;
    if shares.len() < first.need as usize {
        return Err(Error::Invalid(format!(
            "{} of the pieces are needed",
            first.need
        )));
    }
    let len = first.y.len();
    let mut seen = Vec::new();
    for s in shares {
        if s.group != first.group || s.need != first.need || s.y.len() != len {
            return Err(Error::Invalid(
                "these pieces are from different kits".into(),
            ));
        }
        if seen.contains(&s.x) {
            return Err(Error::Invalid("the same piece was given twice".into()));
        }
        seen.push(s.x);
    }
    let use_ = &shares[..first.need as usize];
    let mut out = Zeroizing::new(vec![0u8; len]);
    for (j, sj) in use_.iter().enumerate() {
        let mut basis = 1u8;
        for (m, sm) in use_.iter().enumerate() {
            if m != j {
                basis = mul(basis, mul(sm.x, inv(sm.x ^ sj.x)));
            }
        }
        for (b, o) in out.iter_mut().enumerate() {
            *o ^= mul(sj.y[b], basis);
        }
    }
    Ok(out)
}

impl Share {
    fn body(&self) -> Vec<u8> {
        let mut raw = vec![1u8, self.need, self.x];
        raw.extend_from_slice(&self.group);
        raw.extend_from_slice(&self.y);
        raw
    }

    pub fn encode(&self) -> Zeroizing<String> {
        let mut raw = Zeroizing::new(self.body());
        let check = Sha256::digest([b"presto/v1/share|".as_slice(), &raw].concat());
        raw.extend_from_slice(&check[..3]);
        let text = BASE32_NOPAD.encode(&raw);
        let groups: Vec<&str> = text
            .as_bytes()
            .chunks(5)
            .map(|c| std::str::from_utf8(c).expect("ascii"))
            .collect();
        Zeroizing::new(format!("PS-{}", groups.join("-")))
    }

    pub fn decode(text: &str) -> Result<Share> {
        let upper = text.trim().to_ascii_uppercase();
        let clean: String = upper
            .trim_start_matches("PS-")
            .chars()
            .filter(|c| c.is_ascii_alphanumeric())
            .collect();
        let raw = Zeroizing::new(
            BASE32_NOPAD
                .decode(clean.as_bytes())
                .map_err(|_| Error::Invalid("this piece is mistyped".into()))?,
        );
        if raw.len() < 3 + 4 + 1 + 3 {
            return Err(Error::Invalid("this piece is too short".into()));
        }
        let (body, check) = raw.split_at(raw.len() - 3);
        let want = Sha256::digest([b"presto/v1/share|".as_slice(), body].concat());
        if !crypto::ct_eq(check, &want[..3]) || body[0] != 1 {
            return Err(Error::Invalid("this piece is mistyped".into()));
        }
        Ok(Share {
            need: body[1],
            x: body[2],
            group: body[3..7].try_into().expect("4 bytes"),
            y: Zeroizing::new(body[7..].to_vec()),
        })
    }
}

pub fn split_recovery(recovery: &RecoveryKey, need: u8, count: u8) -> Result<Vec<Share>> {
    split(&recovery.entropy()?, need, count)
}

pub fn recovery_from(pieces: &[&str]) -> Result<RecoveryKey> {
    let shares = pieces
        .iter()
        .map(|p| Share::decode(p))
        .collect::<Result<Vec<_>>>()?;
    let entropy = combine(&shares)?;
    RecoveryKey::from_entropy(&entropy)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn field_inverse() {
        for a in 1..=255u8 {
            assert_eq!(mul(a, inv(a)), 1);
        }
    }

    #[test]
    fn any_two_of_three_open_it_and_one_does_not() {
        let rk = RecoveryKey::generate();
        let shares = split_recovery(&rk, 2, 3).unwrap();
        let text: Vec<Zeroizing<String>> = shares.iter().map(|s| s.encode()).collect();
        for (a, b) in [(0, 1), (0, 2), (2, 1)] {
            let back = recovery_from(&[&text[a], &text[b]]).unwrap();
            assert_eq!(back.phrase(), rk.phrase());
        }
        assert!(recovery_from(&[&text[0]]).is_err());
        assert!(recovery_from(&[&text[0], &text[0]]).is_err());
        let other = split_recovery(&RecoveryKey::generate(), 2, 3).unwrap();
        assert!(recovery_from(&[&text[0], &other[1].encode()]).is_err());
    }

    #[test]
    fn typos_are_caught() {
        let rk = RecoveryKey::generate();
        let s = split_recovery(&rk, 3, 5).unwrap()[0].encode();
        let mut chars: Vec<char> = s.chars().collect();
        let i = 8;
        chars[i] = if chars[i] == 'A' { 'B' } else { 'A' };
        assert!(Share::decode(&chars.into_iter().collect::<String>()).is_err());
        assert!(Share::decode(&s.to_lowercase()).is_ok());
    }

    #[test]
    fn three_of_five() {
        let rk = RecoveryKey::generate();
        let t: Vec<Zeroizing<String>> = split_recovery(&rk, 3, 5)
            .unwrap()
            .iter()
            .map(|s| s.encode())
            .collect();
        assert_eq!(
            recovery_from(&[&t[4], &t[1], &t[3]]).unwrap().phrase(),
            rk.phrase()
        );
        assert!(recovery_from(&[&t[4], &t[1]]).is_err());
    }
}
