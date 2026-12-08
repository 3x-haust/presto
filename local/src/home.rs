use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use presto_core::{Doc, SecretKey, Vault};
use presto_core::{crypto, sync};
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use crate::store::Store;

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Device {
    pub device_id: String,
    #[serde(default)]
    pub vault: Option<PathBuf>,
    #[serde(default = "default_lock")]
    pub auto_lock_minutes: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sync: Option<PathBuf>,
    #[serde(default)]
    pub always_while_locked: bool,
}

fn default_lock() -> u64 {
    10080
}

pub struct Home {
    pub dir: PathBuf,
    pub device: Device,
    pub store: Store,
    pub vault_override: Option<PathBuf>,
}

pub fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub fn write_private(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension(format!("tmp-{}", std::process::id()));
    {
        let mut opts = OpenOptions::new();
        opts.write(true).create(true).truncate(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        let mut f = opts
            .open(&tmp)
            .with_context(|| format!("writing {}", tmp.display()))?;
        f.write_all(bytes)?;
        f.sync_all()?;
    }
    std::fs::rename(&tmp, path).with_context(|| format!("saving {}", path.display()))?;
    Ok(())
}

#[derive(Serialize, Deserialize)]
struct Session {
    vk: String,
    expires: u64,
}

impl Home {
    pub fn open(vault: Option<PathBuf>) -> Result<Home> {
        let platform = crate::platform::get();
        let dir = match (std::env::var_os("PRESTO_HOME"), platform) {
            (Some(d), _) => PathBuf::from(d),
            (None, Some(p)) => p.home()?,
            (None, None) => dirs::data_dir()
                .context("no data folder on this system")?
                .join("Presto"),
        };
        Self::open_in(dir, vault)
    }

    pub fn open_in(dir: PathBuf, vault: Option<PathBuf>) -> Result<Home> {
        let platform = crate::platform::get();
        std::fs::create_dir_all(&dir)?;
        let cfg = dir.join("device.json");
        let device = match std::fs::read_to_string(&cfg) {
            Ok(text) => serde_json::from_str(&text).context("device.json is damaged")?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                let d = Device {
                    device_id: platform
                        .and_then(|p| p.device_id())
                        .unwrap_or_else(presto_core::vault::new_device_id),
                    vault: None,
                    auto_lock_minutes: default_lock(),
                    sync: None,
                    always_while_locked: false,
                };
                write_private(&cfg, serde_json::to_string_pretty(&d)?.as_bytes())?;
                d
            }
            Err(e) => return Err(e.into()),
        };
        let store = Store::open(&dir)?;
        Ok(Home {
            dir,
            device,
            store,
            vault_override: vault.or_else(|| std::env::var_os("PRESTO_VAULT").map(PathBuf::from)),
        })
    }

    pub fn save_device(&self) -> Result<()> {
        write_private(
            &self.dir.join("device.json"),
            serde_json::to_string_pretty(&self.device)?.as_bytes(),
        )
    }

    pub fn vault_path(&self) -> PathBuf {
        self.vault_override
            .clone()
            .or_else(|| self.device.vault.clone())
            .unwrap_or_else(|| self.dir.join("vault.presto"))
    }

    pub fn exists(&self) -> bool {
        self.vault_path().exists()
    }

    pub fn read_doc(&self) -> Result<Doc> {
        let path = self.vault_path();
        let text = std::fs::read_to_string(&path).with_context(|| {
            format!("no vault at {} (run `presto init`, or `presto join` with a vault from another device)", path.display())
        })?;
        Ok(Doc::from_json(&text)?)
    }

    fn lock_file(&self) -> Result<File> {
        let path = self.vault_path();
        let lock = path.with_extension("presto.lock");
        let f = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&lock)?;
        f.lock()?;
        Ok(f)
    }

    pub fn write_new(&self, vault: &Vault) -> Result<()> {
        let path = self.vault_path();
        if path.exists() {
            bail!("a vault already exists at {}", path.display());
        }
        let _lock = self.lock_file()?;
        write_private(&path, vault.doc().to_json().as_bytes())
    }

    pub fn save(&self, vault: &mut Vault) -> Result<presto_core::MergeReport> {
        let path = self.vault_path();
        let _lock = self.lock_file()?;
        let report = if path.exists() {
            let disk = Doc::from_json(&std::fs::read_to_string(&path)?)?;
            vault.merge(&disk)?
        } else {
            Default::default()
        };
        write_private(&path, vault.doc().to_json().as_bytes())?;
        if let Some(root) = &self.device.sync
            && let Err(e) = sync::push(vault, root, |p, b| {
                write_private(p, b).map_err(|e| std::io::Error::other(e.to_string()))
            })
        {
            eprintln!("presto: saved here, but could not write to the sync folder: {e}");
        }
        let _ = self.keep_always(vault);
        crate::platform::vault_changed(vault);
        Ok(report)
    }

    pub fn sync_now(&self, vault: &mut Vault) -> Result<Option<sync::SyncReport>> {
        let Some(root) = self.device.sync.clone() else {
            return Ok(None);
        };
        let mut report = sync::pull(vault, &root);
        let path = self.vault_path();
        {
            let _lock = self.lock_file()?;
            if path.exists() {
                let disk = Doc::from_json(&std::fs::read_to_string(&path)?)?;
                vault.merge(&disk)?;
            }
            write_private(&path, vault.doc().to_json().as_bytes())?;
        }
        report.wrote = sync::push(vault, &root, |p, b| {
            write_private(p, b).map_err(|e| std::io::Error::other(e.to_string()))
        })?;
        let _ = self.keep_always(vault);
        crate::platform::vault_changed(vault);
        Ok(Some(report))
    }

    fn sk_account(vault_id: &str) -> String {
        format!("secret-key:{vault_id}")
    }

    fn session_account(vault_id: &str) -> String {
        format!("session:{vault_id}")
    }

    pub fn secret_key(&self, vault_id: &str) -> Result<Option<SecretKey>> {
        match self.store.get(&Self::sk_account(vault_id))? {
            Some(raw) => Ok(Some(SecretKey::parse(std::str::from_utf8(&raw)?)?)),
            None => Ok(None),
        }
    }

    pub fn keep_secret_key(&self, vault_id: &str, sk: &SecretKey) -> Result<()> {
        self.store
            .set(&Self::sk_account(vault_id), sk.display().as_bytes())
    }

    pub fn keep_session(&self, vault: &Vault, minutes: Option<u64>) -> Result<u64> {
        let minutes = minutes.unwrap_or(self.device.auto_lock_minutes);
        let expires = if minutes == 0 {
            0
        } else {
            now_ms() + minutes * 60_000
        };
        let s = Session {
            vk: crypto::b64(vault.key().as_ref()),
            expires,
        };
        let json = Zeroizing::new(serde_json::to_vec(&s)?);
        self.store
            .set(&Self::session_account(vault.vault_id()), &json)?;
        let _ = self.keep_always(vault);
        Ok(expires)
    }

    pub fn session(&self, doc: &Doc) -> Result<Option<(Zeroizing<[u8; 32]>, u64)>> {
        let account = Self::session_account(doc.vault_id());
        let Some(raw) = self.store.get(&account)? else {
            return Ok(None);
        };
        let s: Session = serde_json::from_slice(&raw)?;
        if s.expires != 0 && s.expires <= now_ms() {
            self.store.delete(&account)?;
            return Ok(None);
        }
        let bytes = Zeroizing::new(crypto::unb64(&s.vk)?);
        let key: [u8; 32] = bytes
            .as_slice()
            .try_into()
            .context("session key has the wrong length")?;
        Ok(Some((Zeroizing::new(key), s.expires)))
    }

    fn always_account(vault_id: &str) -> String {
        format!("always:{vault_id}")
    }

    pub fn keep_always(&self, vault: &Vault) -> Result<usize> {
        let account = Self::always_account(vault.vault_id());
        if !self.device.always_while_locked {
            self.store.delete(&account)?;
            return Ok(0);
        }
        let mut keys = std::collections::BTreeMap::new();
        for (id, item) in vault.items() {
            let Ok(item) = item else { continue };
            if item.access_for(presto_core::Access::Unlocked) == presto_core::Access::Always {
                keys.insert(id.clone(), crypto::b64(vault.item_key(&id)?.as_ref()));
            }
        }
        let json = Zeroizing::new(serde_json::to_vec(&keys)?);
        self.store.set(&account, &json)?;
        Ok(keys.len())
    }

    pub fn forget_always(&self, vault_id: &str) -> Result<()> {
        self.store.delete(&Self::always_account(vault_id))
    }

    pub fn always_item(&self, query: &str) -> Result<Option<(String, presto_core::Item)>> {
        let q = query.trim().to_lowercase();
        let mut hits: Vec<(String, presto_core::Item)> = self
            .always_items()?
            .into_iter()
            .filter(|(id, item)| *id == query.trim() || item.title.to_lowercase() == q)
            .collect();
        Ok(if hits.len() == 1 { hits.pop() } else { None })
    }

    pub fn always_items(&self) -> Result<Vec<(String, presto_core::Item)>> {
        if !self.device.always_while_locked {
            return Ok(Vec::new());
        }
        let doc = self.read_doc()?;
        let Some(raw) = self.store.get(&Self::always_account(doc.vault_id()))? else {
            return Ok(Vec::new());
        };
        let keys: std::collections::BTreeMap<String, String> = serde_json::from_slice(&raw)?;
        let mut out = Vec::new();
        for (id, k) in keys {
            let bytes = Zeroizing::new(crypto::unb64(&k)?);
            let Ok(arr) = <[u8; 32]>::try_from(bytes.as_slice()) else {
                continue;
            };
            let ik = Zeroizing::new(arr);
            if let Ok(item) = presto_core::vault::open_with_item_key(&doc, &id, &ik)
                && item.access_for(presto_core::Access::Unlocked) == presto_core::Access::Always
            {
                out.push((id, item));
            }
        }
        Ok(out)
    }

    pub fn end_session(&self, vault_id: &str) -> Result<()> {
        self.store.delete(&Self::session_account(vault_id))
    }

    pub fn unlocked(&self) -> Result<Vault> {
        let doc = self.read_doc()?;
        match self.session(&doc)? {
            Some((vk, _)) => match Vault::with_key(doc.clone(), vk, &self.device.device_id) {
                Ok(mut v) => {
                    if self.device.sync.is_some()
                        && let Err(e) = self.sync_now(&mut v)
                    {
                        eprintln!("presto: could not sync: {e:#}");
                    }
                    Ok(v)
                }
                Err(_) => {
                    self.end_session(doc.vault_id())?;
                    bail!("the vault is locked (its key changed); run `presto unlock`")
                }
            },
            None => bail!("the vault is locked; ask the person to run `presto unlock`"),
        }
    }
}
