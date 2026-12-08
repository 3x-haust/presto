use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use anyhow::{Result, anyhow};
use presto_core::Vault;
use presto_core::crypto::{b64, unb64};
use presto_local::platform::Platform;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use tauri::Runtime;
use tauri::plugin::PluginHandle;
use zeroize::Zeroizing;

pub struct Native<R: Runtime> {
    handle: PluginHandle<R>,
    paths: OnceLock<Paths>,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Paths {
    home: PathBuf,
    device_id: Option<String>,
    name: Option<String>,
}

#[derive(Deserialize)]
struct Got<T> {
    value: T,
}

impl<R: Runtime> Native<R> {
    pub fn new(handle: PluginHandle<R>) -> Self {
        Native {
            handle,
            paths: OnceLock::new(),
        }
    }

    fn call<T: DeserializeOwned>(&self, command: &str, args: Value) -> Result<T> {
        self.handle
            .run_mobile_plugin(command, args)
            .map_err(|e| anyhow!("{e}"))
    }

    fn paths(&self) -> Result<Paths> {
        if let Some(p) = self.paths.get() {
            return Ok(p.clone());
        }
        let p: Paths = self.call("paths", json!({}))?;
        let _ = self.paths.set(p.clone());
        Ok(p)
    }
}

impl<R: Runtime> Platform for Native<R> {
    fn home(&self) -> Result<PathBuf> {
        Ok(self.paths()?.home)
    }

    fn device_id(&self) -> Option<String> {
        self.paths().ok().and_then(|p| p.device_id)
    }

    fn device_name(&self) -> Option<String> {
        self.paths().ok().and_then(|p| p.name)
    }

    fn get(&self, account: &str) -> Result<Option<Zeroizing<Vec<u8>>>> {
        let got: Got<Option<String>> = self.call("secretGet", json!({ "account": account }))?;
        match got.value {
            Some(v) => Ok(Some(Zeroizing::new(
                unb64(&v).map_err(|_| anyhow!("damaged keychain value"))?,
            ))),
            None => Ok(None),
        }
    }

    fn set(&self, account: &str, value: &[u8]) -> Result<()> {
        let value = Zeroizing::new(b64(value));
        let _: Value = self.call(
            "secretSet",
            json!({ "account": account, "value": value.as_str() }),
        )?;
        Ok(())
    }

    fn delete(&self, account: &str) -> Result<()> {
        let _: Value = self.call("secretDelete", json!({ "account": account }))?;
        Ok(())
    }

    fn biometrics_available(&self) -> bool {
        self.call::<Got<bool>>("biometrics", json!({}))
            .map(|g| g.value)
            .unwrap_or(false)
    }

    fn authenticate(&self, reason: &str, allow_password: bool) -> Result<bool> {
        let got: Got<bool> = self.call(
            "authenticate",
            json!({ "reason": reason, "allowPassword": allow_password }),
        )?;
        Ok(got.value)
    }

    fn guards_biometric_items(&self) -> bool {
        true
    }

    fn clipboard_set(&self, text: &str, secret: bool) -> Result<()> {
        let _: Value = self.call("clipboardSet", json!({ "text": text, "secret": secret }))?;
        Ok(())
    }

    fn clipboard_clear_if_unchanged(&self) {
        let _ = self.call::<Value>("clipboardClear", json!({}));
    }

    fn password_unlocked(&self, vault_id: &str) {
        let _ = self.call::<Value>("passwordUnlocked", json!({ "vault": vault_id }));
    }

    fn verify_days(&self, days: u32) {
        let _ = self.call::<Value>("verifyDays", json!({ "days": days }));
    }

    fn vault_changed(&self, vault: &Vault) {
        let Ok(ids) = presto_ffi::identities_of(vault) else {
            return;
        };
        let sharing = presto_ffi::sharing_key_of(vault).ok();
        let index = json!({
            "vault": vault.vault_id(),
            "sharingKey": sharing,
            "passwords": ids.passwords.iter().map(|p| json!({
                "item": p.item_id, "title": p.title, "user": p.user, "service": p.service,
            })).collect::<Vec<_>>(),
            "codes": ids.one_time_codes.iter().map(|p| json!({
                "item": p.item_id, "title": p.title, "user": p.user, "service": p.service,
            })).collect::<Vec<_>>(),
            "passkeys": ids.passkeys.iter().map(|k| json!({
                "item": k.item_id, "title": k.title, "rpId": k.rp_id, "user": k.user_name,
                "credentialId": b64(&k.credential_id), "userHandle": b64(&k.user_handle),
            })).collect::<Vec<_>>(),
        });
        let _ = self.call::<Value>("vaultChanged", json!({ "index": index }));
    }

    fn accept_inbox(&self, home: &Path, vault: &mut Vault) -> usize {
        let Ok(dir) = std::fs::read_dir(home.join("inbox")) else {
            return 0;
        };
        let mut n = 0;
        for entry in dir.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("presto-share") {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            if presto_ffi::accept_sealed_into(vault, &text).is_ok() {
                let _ = std::fs::remove_file(&path);
                n += 1;
            }
        }
        n
    }

    fn open_autofill_settings(&self) {
        let _ = self.call::<Value>("openAutofillSettings", json!({}));
    }

    fn vault_removed(&self, vault_id: &str) {
        let _ = self.call::<Value>("vaultRemoved", json!({ "vault": vault_id }));
    }
}
