use bip39::Language;
use zeroize::Zeroizing;

use crate::crypto;
use crate::error::{Error, Result};

pub const SYMBOLS: &str = "!@#$%^&*()_+-=[]{}|;:,.<>?";
const LOOK_ALIKES: &str = "O0l1I";

#[derive(Clone, Debug)]
pub struct PasswordRules {
    pub length: usize,
    pub upper: bool,
    pub lower: bool,
    pub digits: bool,
    pub symbols: bool,
    pub min_digits: usize,
    pub min_symbols: usize,
    pub avoid_look_alikes: bool,
    pub symbol_set: String,
}

impl Default for PasswordRules {
    fn default() -> Self {
        PasswordRules {
            length: 20,
            upper: true,
            lower: true,
            digits: true,
            symbols: true,
            min_digits: 1,
            min_symbols: 1,
            avoid_look_alikes: true,
            symbol_set: SYMBOLS.into(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct PassphraseRules {
    pub words: usize,
    pub separator: String,
    pub capitalize: bool,
    pub number: bool,
}

impl Default for PassphraseRules {
    fn default() -> Self {
        PassphraseRules {
            words: 4,
            separator: "-".into(),
            capitalize: true,
            number: false,
        }
    }
}

fn below(n: usize) -> usize {
    assert!(n > 0 && n <= u32::MAX as usize);
    let n = n as u32;
    let zone = u32::MAX - (u32::MAX % n);
    loop {
        let r = u32::from_le_bytes(crypto::random::<4>());
        if r < zone {
            return (r % n) as usize;
        }
    }
}

fn pick(set: &[char]) -> char {
    set[below(set.len())]
}

fn set_of(chars: &str, avoid: bool) -> Vec<char> {
    chars
        .chars()
        .filter(|c| !(avoid && LOOK_ALIKES.contains(*c)))
        .collect()
}

pub fn password(rules: &PasswordRules) -> Result<Zeroizing<String>> {
    if !(8..=64).contains(&rules.length) {
        return Err(Error::Invalid("password length is 8 to 64".into()));
    }
    if !(rules.upper || rules.lower || rules.digits || rules.symbols) {
        return Err(Error::Invalid("select at least one character type".into()));
    }
    let a = rules.avoid_look_alikes;
    let upper = set_of("ABCDEFGHIJKLMNOPQRSTUVWXYZ", a);
    let lower = set_of("abcdefghijklmnopqrstuvwxyz", a);
    let digits = set_of("0123456789", a);
    let symbols = set_of(&rules.symbol_set, false);
    if rules.symbols && symbols.is_empty() {
        return Err(Error::Invalid("the symbol set is empty".into()));
    }
    let min_d = if rules.digits { rules.min_digits } else { 0 };
    let min_s = if rules.symbols { rules.min_symbols } else { 0 };
    if min_d + min_s > rules.length {
        return Err(Error::Invalid(
            "too many required digits and symbols for this length".into(),
        ));
    }
    let mut all: Vec<char> = Vec::new();
    for (on, set) in [
        (rules.upper, &upper),
        (rules.lower, &lower),
        (rules.digits, &digits),
        (rules.symbols, &symbols),
    ] {
        if on {
            all.extend(set.iter());
        }
    }
    let mut out: Zeroizing<Vec<char>> = Zeroizing::new(Vec::with_capacity(rules.length));
    out.extend((0..min_d).map(|_| pick(&digits)));
    out.extend((0..min_s).map(|_| pick(&symbols)));
    while out.len() < rules.length {
        out.push(pick(&all));
    }
    for i in (1..out.len()).rev() {
        let j = below(i + 1);
        out.swap(i, j);
    }
    Ok(Zeroizing::new(out.iter().collect()))
}

pub fn passphrase(rules: &PassphraseRules) -> Result<Zeroizing<String>> {
    if !(3..=10).contains(&rules.words) {
        return Err(Error::Invalid("a passphrase has 3 to 10 words".into()));
    }
    let n = rules.separator.chars().count();
    if !(1..=3).contains(&n) {
        return Err(Error::Invalid("the separator is 1 to 3 characters".into()));
    }
    let list = Language::English.word_list();
    let number_at = if rules.number {
        Some(below(rules.words))
    } else {
        None
    };
    let mut words: Vec<Zeroizing<String>> = Vec::with_capacity(rules.words);
    for i in 0..rules.words {
        let w = list[below(list.len())];
        let mut word = if rules.capitalize {
            let mut c = w.chars();
            let first = c.next().map(|f| f.to_ascii_uppercase()).into_iter();
            first.chain(c).collect::<String>()
        } else {
            w.to_owned()
        };
        if number_at == Some(i) {
            word.push_str(&below(10).to_string());
        }
        words.push(Zeroizing::new(word));
    }
    let joined: Vec<&str> = words.iter().map(|w| w.as_str()).collect();
    Ok(Zeroizing::new(joined.join(&rules.separator)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn password_follows_the_rules() {
        for _ in 0..200 {
            let p = password(&PasswordRules::default()).unwrap();
            assert_eq!(p.chars().count(), 20);
            assert!(p.chars().any(|c| c.is_ascii_digit()));
            assert!(p.chars().any(|c| SYMBOLS.contains(c)));
            assert!(!p.chars().any(|c| LOOK_ALIKES.contains(c)));
        }
        let digits_only = PasswordRules {
            upper: false,
            lower: false,
            symbols: false,
            length: 8,
            ..Default::default()
        };
        assert!(
            password(&digits_only)
                .unwrap()
                .chars()
                .all(|c| c.is_ascii_digit())
        );
        assert!(
            password(&PasswordRules {
                length: 7,
                ..Default::default()
            })
            .is_err()
        );
    }

    #[test]
    fn passphrase_follows_the_rules() {
        let p = passphrase(&PassphraseRules::default()).unwrap();
        let parts: Vec<&str> = p.split('-').collect();
        assert_eq!(parts.len(), 4);
        assert!(
            parts
                .iter()
                .all(|w| w.chars().next().unwrap().is_ascii_uppercase())
        );
        let n = passphrase(&PassphraseRules {
            number: true,
            ..Default::default()
        })
        .unwrap();
        assert_eq!(n.chars().filter(|c| c.is_ascii_digit()).count(), 1);
    }

    #[test]
    fn below_is_roughly_uniform() {
        let mut counts = [0usize; 7];
        for _ in 0..70_000 {
            counts[below(7)] += 1;
        }
        assert!(counts.iter().all(|&c| (9_000..11_000).contains(&c)));
    }
}
