use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use anyhow::Result;
use presto_core::Vault;
use zeroize::Zeroizing;

pub const BIOMETRIC_PREFIX: &str = "touch-id:";

pub trait Platform: Send + Sync {
    fn home(&self) -> Result<PathBuf>;
    fn device_id(&self) -> Option<String>;
    fn device_name(&self) -> Option<String> {
        None
    }
    fn get(&self, account: &str) -> Result<Option<Zeroizing<Vec<u8>>>>;
    fn set(&self, account: &str, value: &[u8]) -> Result<()>;
    fn delete(&self, account: &str) -> Result<()>;
    fn biometrics_available(&self) -> bool;
    fn authenticate(&self, reason: &str, allow_password: bool) -> Result<bool>;
    fn guards_biometric_items(&self) -> bool {
        false
    }
    fn clipboard_set(&self, text: &str, secret: bool) -> Result<()>;
    fn clipboard_clear_if_unchanged(&self);
    fn password_unlocked(&self, _vault_id: &str) {}
    fn verify_days(&self, _days: u32) {}
    fn vault_changed(&self, _vault: &Vault) {}
    fn accept_inbox(&self, _home: &std::path::Path, _vault: &mut Vault) -> usize {
        0
    }
    fn vault_removed(&self, _vault_id: &str) {}
    fn open_autofill_settings(&self) {}
}

static PLATFORM: OnceLock<Arc<dyn Platform>> = OnceLock::new();

pub fn install(p: Arc<dyn Platform>) {
    let _ = PLATFORM.set(p);
}

pub fn get() -> Option<&'static Arc<dyn Platform>> {
    PLATFORM.get()
}

pub fn guards_biometric_items() -> bool {
    get().is_some_and(|p| p.guards_biometric_items())
}

pub fn password_unlocked(vault_id: &str) {
    if let Some(p) = get() {
        p.password_unlocked(vault_id);
    }
}

pub fn verify_days(days: u32) {
    if let Some(p) = get() {
        p.verify_days(days);
    }
}

pub fn vault_changed(vault: &Vault) {
    if let Some(p) = get() {
        p.vault_changed(vault);
    }
}

pub fn accept_inbox(home: &std::path::Path, vault: &mut Vault) -> usize {
    get().map_or(0, |p| p.accept_inbox(home, vault))
}

pub fn vault_removed(vault_id: &str) {
    if let Some(p) = get() {
        p.vault_removed(vault_id);
    }
}
