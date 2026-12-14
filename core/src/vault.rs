use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use crate::crypto::{self, Kdf, SecretBytes};
use crate::error::{Error, Result};
use crate::item::Item;
use crate::keys::{self, RecoveryKey, SecretKey};

pub const FORMAT: u32 = 1;
pub const MIN_PASSWORD: usize = 8;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Doc {
    pub presto: u32,
    pub keyring: Keyring,
    #[serde(default)]
    pub items: BTreeMap<String, Entry>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Keyring {
    pub vault_id: String,
    pub version: u64,
    pub at: u64,
    pub by: String,
    pub kdf: Kdf,
    pub pw: Slot,
    pub rc: Slot,
    pub check: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Slot {
    pub salt: String,
    pub wrapped: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub id: String,
    pub at: u64,
    pub by: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub deleted: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    pub data: String,
}

impl Entry {
    fn stamp(&self) -> (u64, &str, bool, &str) {
        // Two processes on one device can write in the same millisecond.
        // Prefer a deletion on that tie, then order by the stored ciphertext.
        (self.at, self.by.as_str(), self.deleted, self.data.as_str())
    }
}

impl Keyring {
    pub(crate) fn stamp(&self) -> (u64, u64, &str, &str) {
        (self.version, self.at, self.by.as_str(), self.check.as_str())
    }

    fn check_body(&self) -> String {
        format!(
            "{}|{}|{}|{}|{}|{}|{}|{}|{}",
            self.vault_id,
            self.version,
            self.at,
            self.by,
            self.kdf.iterations,
            self.kdf.memory_kib,
            self.kdf.parallelism,
            self.pw.salt,
            self.rc.salt
        )
    }
}

mod ad {
    pub fn key_pw(v: &str) -> String {
        format!("PRESTO1|{v}|key|pw")
    }
    pub fn key_rc(v: &str) -> String {
        format!("PRESTO1|{v}|key|rc")
    }
    pub fn keyring(v: &str) -> String {
        format!("PRESTO1|{v}|keyring")
    }
    pub fn item_key(v: &str, id: &str) -> String {
        format!("PRESTO1|{v}|item-key|{id}")
    }
    pub fn item(v: &str, id: &str, at: u64, by: &str) -> String {
        format!("PRESTO1|{v}|item|{id}|{at}|{by}")
    }
    pub fn deleted(v: &str, id: &str, at: u64, by: &str) -> String {
        format!("PRESTO1|{v}|deleted|{id}|{at}|{by}")
    }
}

impl Doc {
    pub fn vault_id(&self) -> &str {
        &self.keyring.vault_id
    }

    pub fn from_json(text: &str) -> Result<Doc> {
        let doc: Doc = serde_json::from_str(text)?;
        if doc.presto != FORMAT {
            return Err(Error::Format(format!(
                "vault format {} is not supported by this version",
                doc.presto
            )));
        }
        doc.keyring.kdf.check()?;
        for (id, e) in &doc.items {
            if *id != e.id {
                return Err(Error::Format(format!(
                    "entry {id} is filed under another id"
                )));
            }
        }
        Ok(doc)
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("vault document serializes")
    }

    pub fn live_ids(&self) -> impl Iterator<Item = &str> {
        self.items
            .values()
            .filter(|e| !e.deleted)
            .map(|e| e.id.as_str())
    }
}

pub fn check_new_password(password: &str) -> Result<()> {
    if password.chars().count() < MIN_PASSWORD {
        return Err(Error::Invalid(format!(
            "use {MIN_PASSWORD} or more characters"
        )));
    }
    Ok(())
}

pub struct Vault {
    doc: Doc,
    vk: SecretBytes,
    device: String,
}

pub struct Created {
    pub vault: Vault,
    pub secret_key: SecretKey,
    pub recovery: RecoveryKey,
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize)]
pub struct MergeReport {
    pub added: usize,
    pub updated: usize,
    pub deleted: usize,
    pub rejected: Vec<String>,
    pub keyring: bool,
}

impl MergeReport {
    pub fn changed(&self) -> bool {
        self.added + self.updated + self.deleted > 0 || self.keyring
    }
}

fn new_id() -> String {
    crypto::b64(&crypto::random::<16>())
}

pub fn new_device_id() -> String {
    crypto::b64(&crypto::random::<9>())
}

impl Vault {
    pub fn create(password: &str, device: &str, now: u64) -> Result<Created> {
        check_new_password(password)?;
        let vault_id = new_id();
        let vk = crypto::random_key();
        let secret_key = SecretKey::generate();
        let recovery = RecoveryKey::generate();
        let kdf = Kdf::DEFAULT;
        let pw = password_slot(&kdf, &vk, password, &secret_key, &vault_id)?;
        let rc = recovery_slot(&kdf, &vk, &recovery, &vault_id)?;
        let mut keyring = Keyring {
            vault_id,
            version: 1,
            at: now,
            by: device.to_owned(),
            kdf,
            pw,
            rc,
            check: String::new(),
        };
        keyring.check = crypto::seal(
            &vk,
            keyring.check_body().as_bytes(),
            &ad::keyring(&keyring.vault_id),
        );
        let doc = Doc {
            presto: FORMAT,
            keyring,
            items: BTreeMap::new(),
        };
        Ok(Created {
            vault: Vault {
                doc,
                vk,
                device: device.to_owned(),
            },
            secret_key,
            recovery,
        })
    }

    pub fn unlock(doc: Doc, password: &str, secret_key: &SecretKey, device: &str) -> Result<Vault> {
        let k = &doc.keyring;
        let salt = crypto::unb64(&k.pw.salt)?;
        let kek = keys::password_kek(&k.kdf, password, secret_key, &salt, &k.vault_id)?;
        let vk = crypto::open_key(&kek, &k.pw.wrapped, &ad::key_pw(&k.vault_id))
            .map_err(|_| Error::WrongSecret)?;
        Vault::with_key(doc, vk, device)
    }

    pub fn recover(doc: Doc, recovery: &RecoveryKey, device: &str) -> Result<Vault> {
        let k = &doc.keyring;
        let salt = crypto::unb64(&k.rc.salt)?;
        let kek = recovery.kek(&k.kdf, &salt)?;
        let vk = crypto::open_key(&kek, &k.rc.wrapped, &ad::key_rc(&k.vault_id))
            .map_err(|_| Error::WrongRecovery)?;
        Vault::with_key(doc, vk, device)
    }

    pub fn with_key(doc: Doc, vk: SecretBytes, device: &str) -> Result<Vault> {
        verify_keyring(&doc.keyring, &vk)?;
        Ok(Vault {
            doc,
            vk,
            device: device.to_owned(),
        })
    }

    pub fn key(&self) -> &SecretBytes {
        &self.vk
    }

    pub fn doc(&self) -> &Doc {
        &self.doc
    }

    pub fn into_doc(self) -> Doc {
        self.doc
    }

    pub fn vault_id(&self) -> &str {
        self.doc.vault_id()
    }

    pub fn device(&self) -> &str {
        &self.device
    }

    fn next_at(&self, id: Option<&str>, now: u64) -> u64 {
        let floor = id
            .and_then(|i| self.doc.items.get(i))
            .map(|e| e.at + 1)
            .unwrap_or(0);
        now.max(floor)
    }

    pub fn get(&self, id: &str) -> Result<Item> {
        let e = self
            .doc
            .items
            .get(id)
            .filter(|e| !e.deleted)
            .ok_or_else(|| Error::NoItem(id.to_owned()))?;
        open_entry(self.vault_id(), &self.vk, e)
    }

    pub fn item_key(&self, id: &str) -> Result<SecretBytes> {
        let e = self
            .doc
            .items
            .get(id)
            .filter(|e| !e.deleted)
            .ok_or_else(|| Error::NoItem(id.to_owned()))?;
        let key = e
            .key
            .as_deref()
            .ok_or_else(|| Error::Format("entry has no key".into()))?;
        crypto::open_key(&self.vk, key, &ad::item_key(self.vault_id(), id))
    }

    pub fn items(&self) -> Vec<(String, Result<Item>)> {
        self.doc
            .live_ids()
            .map(|id| (id.to_owned(), self.get(id)))
            .filter(|(_, i)| !matches!(i, Ok(item) if item.trashed_at.is_some()))
            .collect()
    }

    pub fn trashed(&self) -> Vec<(String, Item)> {
        self.doc
            .live_ids()
            .filter_map(|id| Some((id.to_owned(), self.get(id).ok()?)))
            .filter(|(_, i)| i.trashed_at.is_some())
            .collect()
    }

    pub fn trash(&mut self, id: &str, now: u64) -> Result<()> {
        let mut item = self.get(id)?;
        if item.trashed_at.is_some() {
            return Ok(());
        }
        item.trashed_at = Some(now);
        self.write(id, &item, now)
    }

    pub fn restore(&mut self, id: &str, now: u64) -> Result<()> {
        let mut item = self.get(id)?;
        if item.trashed_at.is_none() {
            return Ok(());
        }
        item.trashed_at = None;
        self.write(id, &item, now)
    }

    pub fn purge_trash(&mut self, now: u64, keep_ms: u64) -> Result<usize> {
        let old: Vec<String> = self
            .trashed()
            .into_iter()
            .filter(|(_, i)| {
                i.trashed_at
                    .is_some_and(|t| now.saturating_sub(t) >= keep_ms)
            })
            .map(|(id, _)| id)
            .collect();
        for id in &old {
            self.delete(id, now)?;
        }
        Ok(old.len())
    }

    pub fn add(&mut self, mut item: Item, now: u64) -> Result<String> {
        check_item(&item)?;
        let id = new_id();
        item.created_at = now;
        item.updated_at = now;
        self.write(&id, &item, now)?;
        Ok(id)
    }

    pub fn update(&mut self, id: &str, mut item: Item, now: u64) -> Result<()> {
        check_item(&item)?;
        let before = self.get(id)?;
        item.created_at = before.created_at;
        item.updated_at = now;
        self.write(id, &item, now)
    }

    fn write(&mut self, id: &str, item: &Item, now: u64) -> Result<()> {
        let at = self.next_at(Some(id), now);
        let vid = self.vault_id().to_owned();
        let ik = crypto::random_key();
        let body = Zeroizing::new(serde_json::to_vec(item)?);
        let entry = Entry {
            id: id.to_owned(),
            at,
            by: self.device.clone(),
            deleted: false,
            key: Some(crypto::seal(&self.vk, ik.as_ref(), &ad::item_key(&vid, id))),
            data: crypto::seal(&ik, &body, &ad::item(&vid, id, at, &self.device)),
        };
        self.doc.items.insert(id.to_owned(), entry);
        Ok(())
    }

    pub fn delete(&mut self, id: &str, now: u64) -> Result<()> {
        if !self.doc.items.get(id).is_some_and(|e| !e.deleted) {
            return Err(Error::NoItem(id.to_owned()));
        }
        let at = self.next_at(Some(id), now);
        let vid = self.vault_id().to_owned();
        let entry = Entry {
            id: id.to_owned(),
            at,
            by: self.device.clone(),
            deleted: true,
            key: None,
            data: crypto::seal(&self.vk, b"", &ad::deleted(&vid, id, at, &self.device)),
        };
        self.doc.items.insert(id.to_owned(), entry);
        Ok(())
    }

    fn rekey(&mut self, pw: Option<Slot>, rc: Option<Slot>, now: u64) {
        let old = &self.doc.keyring;
        let mut keyring = Keyring {
            vault_id: old.vault_id.clone(),
            version: old.version + 1,
            at: now.max(old.at + 1),
            by: self.device.clone(),
            kdf: old.kdf,
            pw: pw.unwrap_or_else(|| old.pw.clone()),
            rc: rc.unwrap_or_else(|| old.rc.clone()),
            check: String::new(),
        };
        keyring.check = crypto::seal(
            &self.vk,
            keyring.check_body().as_bytes(),
            &ad::keyring(&keyring.vault_id),
        );
        self.doc.keyring = keyring;
    }

    pub fn change_password(
        &mut self,
        password: &str,
        secret_key: &SecretKey,
        now: u64,
    ) -> Result<()> {
        check_new_password(password)?;
        let k = &self.doc.keyring;
        let slot = password_slot(&k.kdf, &self.vk, password, secret_key, &k.vault_id)?;
        self.rekey(Some(slot), None, now);
        Ok(())
    }

    pub fn new_recovery(&mut self, now: u64) -> Result<RecoveryKey> {
        let recovery = RecoveryKey::generate();
        let k = &self.doc.keyring;
        let slot = recovery_slot(&k.kdf, &self.vk, &recovery, &k.vault_id)?;
        self.rekey(None, Some(slot), now);
        Ok(recovery)
    }

    pub fn merge(&mut self, other: &Doc) -> Result<MergeReport> {
        if other.vault_id() != self.vault_id() {
            return Err(Error::OtherVault);
        }
        let mut report = MergeReport::default();
        if other.keyring.stamp() > self.doc.keyring.stamp() {
            if verify_keyring(&other.keyring, &self.vk).is_ok() {
                self.doc.keyring = other.keyring.clone();
                report.keyring = true;
            } else {
                report.rejected.push("keyring".into());
            }
        }
        let vid = self.vault_id().to_owned();
        for (id, theirs) in &other.items {
            let mine = self.doc.items.get(id);
            if mine.is_some_and(|m| m.stamp() >= theirs.stamp()) {
                continue;
            }
            if verify_entry(&vid, &self.vk, theirs).is_err() {
                report.rejected.push(id.clone());
                continue;
            }
            match (mine.map(|m| m.deleted), theirs.deleted) {
                (None | Some(false), true) => report.deleted += 1,
                (Some(true), true) => report.updated += 1,
                (None | Some(true), false) => report.added += 1,
                (Some(false), false) => report.updated += 1,
            }
            self.doc.items.insert(id.clone(), theirs.clone());
        }
        Ok(report)
    }

    pub fn find(&self, query: &str) -> Result<String> {
        let q = query.trim();
        if self.doc.items.get(q).is_some_and(|e| !e.deleted) {
            return Ok(q.to_owned());
        }
        let ql = q.to_lowercase();
        let mut hits: Vec<String> = Vec::new();
        for (id, item) in self.items() {
            if let Ok(item) = item
                && item.title.to_lowercase() == ql
            {
                hits.push(id);
            }
        }
        if hits.is_empty() && q.len() >= 4 {
            hits = self
                .doc
                .live_ids()
                .filter(|id| id.starts_with(q))
                .map(str::to_owned)
                .collect();
        }
        match hits.len() {
            1 => Ok(hits.remove(0)),
            0 => Err(Error::NoItem(q.to_owned())),
            n => Err(Error::Invalid(format!(
                "{n} items are called \"{q}\"; use the id"
            ))),
        }
    }
}

fn check_item(item: &Item) -> Result<()> {
    if item.title.trim().is_empty() {
        return Err(Error::Invalid("item name is required".into()));
    }
    Ok(())
}

fn password_slot(
    kdf: &Kdf,
    vk: &SecretBytes,
    password: &str,
    sk: &SecretKey,
    vault_id: &str,
) -> Result<Slot> {
    let salt = crypto::random::<{ crypto::SALT_LEN }>();
    let kek = keys::password_kek(kdf, password, sk, &salt, vault_id)?;
    Ok(Slot {
        salt: crypto::b64(&salt),
        wrapped: crypto::seal(&kek, vk.as_ref(), &ad::key_pw(vault_id)),
    })
}

fn recovery_slot(
    kdf: &Kdf,
    vk: &SecretBytes,
    recovery: &RecoveryKey,
    vault_id: &str,
) -> Result<Slot> {
    let salt = crypto::random::<{ crypto::SALT_LEN }>();
    let kek = recovery.kek(kdf, &salt)?;
    Ok(Slot {
        salt: crypto::b64(&salt),
        wrapped: crypto::seal(&kek, vk.as_ref(), &ad::key_rc(vault_id)),
    })
}

fn verify_keyring(k: &Keyring, vk: &SecretBytes) -> Result<()> {
    let body = crypto::open(vk, &k.check, &ad::keyring(&k.vault_id))?;
    if crypto::ct_eq(&body, k.check_body().as_bytes()) {
        Ok(())
    } else {
        Err(Error::Decrypt)
    }
}

fn verify_entry(vid: &str, vk: &SecretBytes, e: &Entry) -> Result<()> {
    if e.deleted {
        crypto::open(vk, &e.data, &ad::deleted(vid, &e.id, e.at, &e.by)).map(|_| ())
    } else {
        open_entry(vid, vk, e).map(|_| ())
    }
}

pub fn open_with_item_key(doc: &Doc, id: &str, ik: &SecretBytes) -> Result<Item> {
    let e = doc
        .items
        .get(id)
        .filter(|e| !e.deleted)
        .ok_or_else(|| Error::NoItem(id.to_owned()))?;
    let body = crypto::open(ik, &e.data, &ad::item(doc.vault_id(), id, e.at, &e.by))?;
    Ok(serde_json::from_slice(&body)?)
}

fn open_entry(vid: &str, vk: &SecretBytes, e: &Entry) -> Result<Item> {
    let key = e
        .key
        .as_deref()
        .ok_or_else(|| Error::Format("entry has no key".into()))?;
    let ik = crypto::open_key(vk, key, &ad::item_key(vid, &e.id))?;
    let body = crypto::open(&ik, &e.data, &ad::item(vid, &e.id, e.at, &e.by))?;
    Ok(serde_json::from_slice(&body)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item::ItemType;

    fn login(title: &str, pw: &str) -> Item {
        let mut i = Item::new(ItemType::Login, title);
        i.url = format!("https://{title}.example");
        i.set("username", "me");
        i.set("password", pw);
        i
    }

    fn reopen(v: &Vault, device: &str) -> Vault {
        let doc = Doc::from_json(&v.doc().to_json()).unwrap();
        Vault::with_key(doc, Zeroizing::new(**v.key()), device).unwrap()
    }

    #[test]
    fn create_unlock_recover() {
        let c = Vault::create("correct horse", "a", 10).unwrap();
        let mut v = c.vault;
        let id = v.add(login("site", "pw1"), 11).unwrap();
        let doc = Doc::from_json(&v.doc().to_json()).unwrap();
        assert!(matches!(
            Vault::unlock(doc.clone(), "wrong pass", &c.secret_key, "a"),
            Err(Error::WrongSecret)
        ));
        assert!(matches!(
            Vault::unlock(doc.clone(), "correct horse", &SecretKey::generate(), "a"),
            Err(Error::WrongSecret)
        ));
        let opened = Vault::unlock(doc.clone(), "correct horse", &c.secret_key, "a").unwrap();
        assert_eq!(opened.get(&id).unwrap().get("password"), Some("pw1"));
        let recovered = Vault::recover(doc.clone(), &c.recovery, "b").unwrap();
        assert_eq!(recovered.get(&id).unwrap().title, "site");
        assert!(matches!(
            Vault::recover(doc, &RecoveryKey::generate(), "b"),
            Err(Error::WrongRecovery)
        ));
        assert!(Vault::create("short", "a", 1).is_err());
    }

    #[test]
    fn trash_hides_restores_and_purges_after_keep_time() {
        let c = Vault::create("correct horse", "a", 10).unwrap();
        let mut v = c.vault;
        let a = v.add(login("a", "x"), 11).unwrap();
        let b = v.add(login("b", "y"), 12).unwrap();
        v.trash(&a, 20).unwrap();
        v.trash(&b, 50).unwrap();
        assert!(v.items().is_empty());
        assert_eq!(v.trashed().len(), 2);
        let mut other = reopen(&v, "b");
        assert_eq!(other.trashed().len(), 2);
        v.restore(&b, 60).unwrap();
        assert_eq!(v.items().len(), 1);
        assert_eq!(v.get(&b).unwrap().updated_at, 12);
        assert_eq!(v.purge_trash(40, 20).unwrap(), 1);
        assert!(v.get(&a).is_err());
        assert_eq!(other.purge_trash(100, 1000).unwrap(), 0);
    }

    #[test]
    fn password_change_keeps_items_and_drops_old_password() {
        let c = Vault::create("first password", "a", 10).unwrap();
        let mut v = c.vault;
        let id = v.add(login("site", "x"), 11).unwrap();
        v.change_password("second password", &c.secret_key, 12)
            .unwrap();
        let doc = v.into_doc();
        assert!(Vault::unlock(doc.clone(), "first password", &c.secret_key, "a").is_err());
        let v = Vault::unlock(doc, "second password", &c.secret_key, "a").unwrap();
        assert_eq!(v.get(&id).unwrap().title, "site");
    }

    #[test]
    fn new_recovery_key_replaces_the_old_one() {
        let c = Vault::create("first password", "a", 10).unwrap();
        let mut v = c.vault;
        let fresh = v.new_recovery(11).unwrap();
        let doc = v.into_doc();
        assert!(Vault::recover(doc.clone(), &c.recovery, "a").is_err());
        assert!(Vault::recover(doc, &fresh, "a").is_ok());
    }

    #[test]
    fn two_devices_merge_by_last_writer() {
        let c = Vault::create("correct horse", "a", 10).unwrap();
        let mut a = c.vault;
        let shared = a.add(login("shared", "one"), 11).unwrap();
        let gone = a.add(login("gone", "x"), 12).unwrap();
        let mut b = reopen(&a, "b");

        let mut edited = a.get(&shared).unwrap();
        edited.set_password("from a", 20);
        a.update(&shared, edited, 20).unwrap();
        let mut edited = b.get(&shared).unwrap();
        edited.set_password("from b", 30);
        b.update(&shared, edited, 30).unwrap();
        b.delete(&gone, 31).unwrap();
        let only_a = a.add(login("only a", "y"), 32).unwrap();

        let report = a.merge(b.doc()).unwrap();
        assert_eq!((report.added, report.updated, report.deleted), (0, 1, 1));
        let report = b.merge(a.doc()).unwrap();
        assert_eq!((report.added, report.updated, report.deleted), (1, 0, 0));
        assert_eq!(a.doc(), b.doc());
        assert_eq!(a.get(&shared).unwrap().get("password"), Some("from b"));
        assert!(a.get(&gone).is_err());
        assert_eq!(b.get(&only_a).unwrap().title, "only a");
        assert!(!a.merge(b.doc()).unwrap().changed());
    }

    #[test]
    fn edits_from_two_sessions_on_the_same_device_converge() {
        let mut base = Vault::create("test passphrase", "desktop", 0)
            .unwrap()
            .vault;
        let id = base.add(login("base", "test"), 1).unwrap();
        let mut a = reopen(&base, "desktop");
        let mut b = reopen(&base, "desktop");
        a.update(&id, login("first", "test"), 2).unwrap();
        b.update(&id, login("second", "test"), 2).unwrap();
        let left = a.doc().clone();
        let right = b.doc().clone();
        a.merge(&right).unwrap();
        b.merge(&left).unwrap();
        assert_eq!(a.get(&id).unwrap().title, b.get(&id).unwrap().title);
        assert_eq!(a.doc(), b.doc());
        assert!(!a.merge(&right).unwrap().changed());

        let mut removed = reopen(&base, "desktop");
        removed.delete(&id, 2).unwrap();
        let edit = a.doc().clone();
        a.merge(removed.doc()).unwrap();
        removed.merge(&edit).unwrap();
        assert!(a.doc().items[&id].deleted);
        assert_eq!(a.doc(), removed.doc());
    }

    #[test]
    fn a_newer_deletion_is_reported_once() {
        let mut a = Vault::create("test passphrase", "a", 0).unwrap().vault;
        let id = a.add(login("original", "test"), 1).unwrap();
        let mut b = reopen(&a, "b");
        a.delete(&id, 2).unwrap();
        b.delete(&id, 3).unwrap();
        let report = a.merge(b.doc()).unwrap();
        assert!(report.changed());
        assert_eq!(report.deleted, 0);
        assert_eq!(a.doc(), b.doc());
        assert!(!a.merge(b.doc()).unwrap().changed());
    }

    #[test]
    fn concurrent_recovery_rotations_on_one_device_agree_after_merge() {
        let mut a = Vault::create("test passphrase", "a", 0).unwrap().vault;
        let mut b = reopen(&a, "a");
        let first_key = a.new_recovery(2).unwrap();
        let second_key = b.new_recovery(2).unwrap();
        let left = a.doc().clone();
        let right = b.doc().clone();
        a.merge(&right).unwrap();
        b.merge(&left).unwrap();
        assert_eq!(a.doc(), b.doc());
        let first_works = Vault::recover(a.doc().clone(), &first_key, "new").is_ok();
        let second_works = Vault::recover(b.doc().clone(), &second_key, "new").is_ok();
        assert_ne!(first_works, second_works);
    }

    #[test]
    fn forged_entries_and_tombstones_are_rejected() {
        let c = Vault::create("correct horse", "a", 10).unwrap();
        let mut a = c.vault;
        let id = a.add(login("keep", "x"), 11).unwrap();
        let mut forged = a.doc().clone();
        let e = forged.items.get_mut(&id).unwrap();
        e.at = 999;
        let report = a.merge(&forged).unwrap();
        assert_eq!(report.rejected, vec![id.clone()]);

        let mut forged = a.doc().clone();
        let e = forged.items.get_mut(&id).unwrap();
        e.at = 999;
        e.deleted = true;
        e.key = None;
        e.data = crypto::seal(&crypto::random_key(), b"", "x");
        assert_eq!(a.merge(&forged).unwrap().rejected, vec![id.clone()]);
        assert_eq!(a.get(&id).unwrap().title, "keep");

        let mut forged = a.doc().clone();
        forged.keyring.version = 99;
        assert_eq!(
            a.merge(&forged).unwrap().rejected,
            vec!["keyring".to_owned()]
        );
    }

    #[test]
    fn swapped_bodies_do_not_open() {
        let c = Vault::create("correct horse", "a", 10).unwrap();
        let mut a = c.vault;
        let one = a.add(login("one", "1"), 11).unwrap();
        let two = a.add(login("two", "2"), 12).unwrap();
        let mut doc = a.doc().clone();
        let body = doc.items[&one].clone();
        let e = doc.items.get_mut(&two).unwrap();
        e.key = body.key;
        e.data = body.data;
        let v = Vault::with_key(doc, Zeroizing::new(**a.key()), "a").unwrap();
        assert!(v.get(&two).is_err());
        assert!(v.get(&one).is_ok());
    }

    #[test]
    fn a_device_with_a_slow_clock_still_moves_an_item_forward() {
        let c = Vault::create("correct horse", "a", 10).unwrap();
        let mut a = c.vault;
        let id = a.add(login("x", "1"), 1000).unwrap();
        let mut item = a.get(&id).unwrap();
        item.set_password("2", 5);
        a.update(&id, item, 5).unwrap();
        assert!(a.doc().items[&id].at > 1000);
    }

    #[test]
    fn find_by_title_or_id() {
        let c = Vault::create("correct horse", "a", 10).unwrap();
        let mut a = c.vault;
        let id = a.add(login("Naver", "1"), 11).unwrap();
        assert_eq!(a.find("naver").unwrap(), id);
        assert_eq!(a.find(&id).unwrap(), id);
        a.add(login("naver", "2"), 12).unwrap();
        assert!(a.find("Naver").is_err());
    }
}
