use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::error::{Error, Result};
use crate::vault::{Doc, MergeReport, Vault};

pub const DIR: &str = "Presto";
const EXT: &str = "presto";

#[derive(Debug, Default, Clone, Serialize)]
pub struct SyncReport {
    pub devices: usize,
    pub merged: MergeReport,
    pub unreadable: Vec<String>,
    pub wrote: bool,
}

pub fn vault_dir(root: &Path, vault_id: &str) -> PathBuf {
    root.join(DIR).join(vault_id)
}

pub fn device_file(root: &Path, vault_id: &str, device: &str) -> PathBuf {
    vault_dir(root, vault_id).join(format!("{device}.{EXT}"))
}

pub fn vaults_in(root: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(root.join(DIR)) else {
        return Vec::new();
    };
    let mut out: Vec<String> = entries
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| !n.starts_with('.'))
        .collect();
    out.sort();
    out
}

fn device_docs(root: &Path, vault_id: &str) -> Vec<(String, Result<Doc>)> {
    let Ok(entries) = std::fs::read_dir(vault_dir(root, vault_id)) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for e in entries.filter_map(|e| e.ok()) {
        let p = e.path();
        let name = e.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') || p.extension().and_then(|x| x.to_str()) != Some(EXT) {
            continue;
        }
        let doc = std::fs::read_to_string(&p)
            .map_err(|e| Error::Format(e.to_string()))
            .and_then(|t| Doc::from_json(&t))
            .and_then(|d| {
                if d.vault_id() == vault_id {
                    Ok(d)
                } else {
                    Err(Error::OtherVault)
                }
            });
        out.push((name, doc));
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

pub fn first_doc(root: &Path, vault_id: &str) -> Result<Doc> {
    let mut docs: Vec<Doc> = device_docs(root, vault_id)
        .into_iter()
        .filter_map(|(_, d)| d.ok())
        .collect();
    docs.sort_by(|a, b| b.keyring.stamp().cmp(&a.keyring.stamp()));
    docs.into_iter()
        .next()
        .ok_or_else(|| Error::Format("no readable vault file in the sync folder".into()))
}

pub fn pull(vault: &mut Vault, root: &Path) -> SyncReport {
    let mut report = SyncReport::default();
    let vid = vault.vault_id().to_owned();
    for (name, doc) in device_docs(root, &vid) {
        report.devices += 1;
        match doc.and_then(|d| vault.merge(&d)) {
            Ok(r) => add(&mut report.merged, r),
            Err(_) => report.unreadable.push(name),
        }
    }
    report
}

pub fn push(
    vault: &Vault,
    root: &Path,
    write: impl Fn(&Path, &[u8]) -> std::io::Result<()>,
) -> Result<bool> {
    let path = device_file(root, vault.vault_id(), vault.device());
    let json = vault.doc().to_json();
    if std::fs::read_to_string(&path).is_ok_and(|t| t == json) {
        return Ok(false);
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| Error::Format(e.to_string()))?;
    }
    write(&path, json.as_bytes()).map_err(|e| Error::Format(e.to_string()))?;
    Ok(true)
}

fn add(total: &mut MergeReport, r: MergeReport) {
    total.added += r.added;
    total.updated += r.updated;
    total.deleted += r.deleted;
    total.keyring |= r.keyring;
    total.rejected.extend(r.rejected);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item::{Item, ItemType};
    use zeroize::Zeroizing;

    fn plain_write(p: &Path, b: &[u8]) -> std::io::Result<()> {
        std::fs::write(p, b)
    }

    #[test]
    fn first_doc_and_merge_choose_the_same_concurrent_keyring() {
        let root = std::env::temp_dir().join(format!("presto-sync-{}", uuid::Uuid::new_v4()));
        let mut a = Vault::create("test passphrase", "dev-a", 1).unwrap().vault;
        let mut b = Vault::with_key(a.doc().clone(), a.key().clone(), "dev-b").unwrap();
        a.new_recovery(2).unwrap();
        let recovery = b.new_recovery(2).unwrap();
        push(&a, &root, plain_write).unwrap();
        push(&b, &root, plain_write).unwrap();
        let joined = first_doc(&root, a.vault_id()).unwrap();
        std::fs::remove_dir_all(&root).unwrap();

        assert!(a.merge(b.doc()).unwrap().keyring);
        assert_eq!(joined.keyring.by, a.doc().keyring.by);
        assert!(Vault::recover(joined, &recovery, "dev-c").is_ok());
    }

    #[test]
    fn pull_reports_an_unreadable_local_device_copy_and_keeps_its_items() {
        let root = std::env::temp_dir().join(format!("presto-sync-{}", uuid::Uuid::new_v4()));
        let mut v = Vault::create("test passphrase", "dev-a", 1).unwrap().vault;
        let id = v.add(Item::new(ItemType::Note, "still local"), 2).unwrap();
        push(&v, &root, plain_write).unwrap();
        let path = device_file(&root, v.vault_id(), v.device());
        std::fs::write(&path, b"").unwrap();
        let report = pull(&mut v, &root);
        std::fs::remove_dir_all(&root).unwrap();
        assert_eq!(report.unreadable, ["dev-a.presto"]);
        assert_eq!(v.get(&id).unwrap().title, "still local");
    }

    #[test]
    fn devices_meet_in_a_folder_without_overwriting_each_other() {
        let root = std::env::temp_dir().join(format!("presto-sync-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let c = Vault::create("correct horse", "dev-a", 1).unwrap();
        let mut a = c.vault;
        a.add(Item::new(ItemType::Note, "from a"), 2).unwrap();
        assert!(push(&a, &root, plain_write).unwrap());
        assert!(!push(&a, &root, plain_write).unwrap());

        let doc = first_doc(&root, a.vault_id()).unwrap();
        let mut b = Vault::with_key(doc, Zeroizing::new(**a.key()), "dev-b").unwrap();
        b.add(Item::new(ItemType::Note, "from b"), 3).unwrap();
        push(&b, &root, plain_write).unwrap();
        assert_eq!(vaults_in(&root), vec![a.vault_id().to_owned()]);

        let report = pull(&mut a, &root);
        assert_eq!(report.devices, 2);
        assert_eq!(report.merged.added, 1);
        assert_eq!(a.doc().live_ids().count(), 2);

        std::fs::write(
            vault_dir(&root, a.vault_id()).join("junk.presto"),
            "{not json",
        )
        .unwrap();
        let report = pull(&mut a, &root);
        assert_eq!(report.unreadable, vec!["junk.presto".to_owned()]);
        let _ = std::fs::remove_dir_all(&root);
    }
}
