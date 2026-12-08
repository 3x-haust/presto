use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use zeroize::Zeroizing;

use crate::crypto;
use crate::error::{Error, Result};
use crate::hybrid::{self, Identity, Public, Sealed};
use crate::item::Item;
use crate::vault::Vault;

const AD: &str = "PRESTO1|share";

pub fn identity(vault: &Vault) -> Result<Identity> {
    let salt = vault.vault_id().as_bytes();
    let mut seed = Zeroizing::new(Vec::with_capacity(96));
    for part in ["a", "b", "c"] {
        seed.extend_from_slice(
            crypto::hkdf(
                vault.key().as_ref(),
                salt,
                &format!("presto/v1/identity|{part}"),
            )
            .as_ref(),
        );
    }
    Identity::from_seed(&seed)
}

pub fn encode_public(p: &Public) -> Result<String> {
    let mut raw = crypto::unb64(&p.x25519)?;
    raw.extend_from_slice(&crypto::unb64(&p.mlkem768)?);
    Ok(format!("PP1-{}", crypto::b64(&raw)))
}

pub fn decode_public(text: &str) -> Result<Public> {
    let body: String = text
        .trim()
        .trim_start_matches("PP1-")
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    let raw = crypto::unb64(&body)
        .map_err(|_| Error::Invalid("this is not a Presto sharing key".into()))?;
    if raw.len() != 32 + 1184 {
        return Err(Error::Invalid("this is not a Presto sharing key".into()));
    }
    Ok(Public {
        x25519: crypto::b64(&raw[..32]),
        mlkem768: crypto::b64(&raw[32..]),
    })
}

pub fn fingerprint(p: &Public) -> Result<String> {
    let enc = encode_public(p)?;
    let h = Sha256::digest(enc.as_bytes());
    let digits: Vec<String> = h[..10]
        .chunks(2)
        .map(|c| format!("{:05}", u16::from_be_bytes([c[0], c[1]])))
        .collect();
    Ok(digits.join(" "))
}

#[derive(Serialize, Deserialize)]
pub struct Package {
    pub presto_share: u32,
    pub from: String,
    pub from_key: String,
    pub sealed: Sealed,
}

#[derive(Serialize, Deserialize)]
struct Inner {
    to: String,
    from_key: String,
    item: Item,
}

pub fn seal_item(sender: &Identity, from_name: &str, to: &Public, item: &Item) -> Result<String> {
    let mut item = item.clone();
    item.history.clear();
    item.access = None;
    let from_key = encode_public(&sender.public())?;
    let inner = Zeroizing::new(serde_json::to_vec(&Inner {
        to: encode_public(to)?,
        from_key: from_key.clone(),
        item,
    })?);
    let sealed = hybrid::seal(to, &inner, AD)?;
    Ok(serde_json::to_string_pretty(&Package {
        presto_share: 1,
        from: from_name.to_owned(),
        from_key,
        sealed,
    })?)
}

pub struct Received {
    pub from: String,
    pub from_key: String,
    pub item: Item,
}

pub fn open_item(me: &Identity, text: &str) -> Result<Received> {
    let pkg: Package = serde_json::from_str(text)
        .map_err(|_| Error::Invalid("this is not a Presto share file".into()))?;
    if pkg.presto_share != 1 {
        return Err(Error::Invalid("made by a newer Presto".into()));
    }
    let plain = me
        .open(&pkg.sealed, AD)
        .map_err(|_| Error::Invalid("this was not shared with this vault".into()))?;
    let inner: Inner = serde_json::from_slice(&plain)?;
    if inner.to != encode_public(&me.public())? || inner.from_key != pkg.from_key {
        return Err(Error::Invalid("this share file was changed".into()));
    }
    Ok(Received {
        from: pkg.from,
        from_key: inner.from_key,
        item: inner.item,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item::ItemType;

    #[test]
    fn share_an_item_between_two_vaults() {
        let a = Vault::create("password one", "dev-a", 1).unwrap().vault;
        let b = Vault::create("password two", "dev-b", 1).unwrap().vault;
        let ia = identity(&a).unwrap();
        let ib = identity(&b).unwrap();
        assert_eq!(
            encode_public(&identity(&a).unwrap().public()).unwrap(),
            encode_public(&ia.public()).unwrap()
        );
        let key_b = encode_public(&ib.public()).unwrap();
        assert_eq!(decode_public(&key_b).unwrap(), ib.public());
        assert_eq!(fingerprint(&ib.public()).unwrap().len(), 29);

        let mut item = Item::new(ItemType::Login, "Netflix");
        item.set("password", "family-pass");
        item.set_password("newer-pass", 5);
        let file = seal_item(&ia, "Mom", &decode_public(&key_b).unwrap(), &item).unwrap();
        assert!(!file.contains("family-pass"));
        let got = open_item(&ib, &file).unwrap();
        assert_eq!(got.from, "Mom");
        assert_eq!(got.item.get("password"), Some("newer-pass"));
        assert!(got.item.history.is_empty());
        assert!(open_item(&ia, &file).is_err());
    }
}
