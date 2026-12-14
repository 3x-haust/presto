use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock, mpsc};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, anyhow};
use presto_core::generator::{PassphraseRules, PasswordRules};
use presto_core::item::is_password_name;
use presto_core::{
    Access, Doc, Item, ItemType, RecoveryKey, SecretKey, Vault, check, crypto, generator, io, totp,
};
use presto_local::{Home, activity, biometric, now_ms, peers, platform, write_private};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use zeroize::Zeroizing;

use crate::prefs::Prefs;

pub type Notify = Arc<dyn Fn(&str, Value) + Send + Sync>;

pub const LOCK_CHOICES: [u64; 7] = [15, 60, 240, 480, 1440, 10080, 0];
pub const VERIFY_CHOICES: [u32; 4] = [0, 14, 30, 90];
pub const CLIPBOARD_SECONDS: u64 = 30;
const SESSION_CACHE: Duration = Duration::from_secs(3);

const TRASH_KEEP_MS: u64 = 30 * 24 * 60 * 60 * 1000;

#[derive(Debug)]
pub struct Coded(pub &'static str, pub String);

impl std::fmt::Display for Coded {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.1)
    }
}

impl std::error::Error for Coded {}

pub fn coded(code: &'static str, message: impl Into<String>) -> anyhow::Error {
    anyhow::Error::new(Coded(code, message.into()))
}

#[derive(Debug, Serialize)]
pub struct Fail {
    pub code: &'static str,
    pub message: String,
}

impl From<anyhow::Error> for Fail {
    fn from(e: anyhow::Error) -> Fail {
        if let Some(c) = e.downcast_ref::<Coded>() {
            return Fail {
                code: c.0,
                message: c.1.clone(),
            };
        }
        let code = match e.downcast_ref::<presto_core::Error>() {
            Some(presto_core::Error::WrongSecret) => "wrong-password",
            Some(presto_core::Error::WrongRecovery) => "wrong-recovery",
            Some(presto_core::Error::InvalidRecovery) => "invalid-recovery",
            Some(presto_core::Error::InvalidSecretKey) => "invalid-secret-key",
            Some(presto_core::Error::NoItem(_)) => "no-item",
            Some(presto_core::Error::Import(_)) => "import",
            Some(presto_core::Error::Invalid(_)) => "invalid",
            _ => "other",
        };
        Fail {
            code,
            message: format!("{e:#}"),
        }
    }
}

struct Cached {
    vault_id: String,
    vk: Zeroizing<[u8; 32]>,
    expires: u64,
    read: Instant,
}

struct PendingSetup {
    vault_id: String,
    recovery: RecoveryKey,
    secret_key: SecretKey,
}

struct PendingRecovery {
    vault: Vault,
    recovery: RecoveryKey,
    picks: [usize; 3],
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DraftField {
    pub label: String,
    pub value: String,
    pub secret: bool,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Draft {
    #[serde(rename = "type")]
    pub kind: String,
    pub title: String,
    pub sites: Vec<String>,
    pub fields: Vec<DraftField>,
    pub totp: Option<String>,
    pub notes: String,
    pub favorite: bool,
    pub tags: Vec<String>,
    pub folder: Option<String>,
    pub access: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct GenOptions {
    pub mode: String,
    pub length: usize,
    pub upper: bool,
    pub lower: bool,
    pub digits: bool,
    pub symbols: bool,
    pub min_digits: usize,
    pub min_symbols: usize,
    pub avoid_look_alikes: bool,
    pub words: usize,
    pub separator: String,
    pub capitalize: bool,
    pub number: bool,
}

impl Default for GenOptions {
    fn default() -> Self {
        let p = PasswordRules::default();
        let w = PassphraseRules::default();
        GenOptions {
            mode: "password".into(),
            length: p.length,
            upper: p.upper,
            lower: p.lower,
            digits: p.digits,
            symbols: p.symbols,
            min_digits: p.min_digits,
            min_symbols: p.min_symbols,
            avoid_look_alikes: p.avoid_look_alikes,
            words: w.words,
            separator: w.separator,
            capitalize: w.capitalize,
            number: w.number,
        }
    }
}

pub struct AppCore {
    cache: Mutex<Option<Cached>>,
    setup: Mutex<Option<PendingSetup>>,
    recovery: Mutex<Option<PendingRecovery>>,
    prompts: Mutex<HashMap<u64, mpsc::Sender<bool>>>,
    next_prompt: AtomicU64,
    clip_gen: AtomicU64,
    clip_last: Mutex<Option<Zeroizing<String>>>,
    test_clipboard: Mutex<Option<Zeroizing<String>>>,
    last_sync: Mutex<Option<Value>>,
    was_unlocked: AtomicBool,
    lang: Mutex<String>,
    notify: OnceLock<Notify>,
    on_lock: OnceLock<Notify>,
    joining: Mutex<Option<peers::Paired>>,
    peer_server: OnceLock<Arc<peers::Server>>,
    peer_ticks: AtomicU64,
}

pub fn access_name(a: Access) -> &'static str {
    match a {
        Access::Always => "always",
        Access::Unlocked => "unlocked",
        Access::Never => "never",
    }
}

fn kit_name(vault_id: &str) -> String {
    format!(
        "presto-recovery-kit-{}.txt",
        &vault_id[..vault_id.len().min(6)]
    )
}

fn check_new(password: &str, confirm: &str) -> Result<()> {
    if password.chars().count() < presto_core::vault::MIN_PASSWORD {
        return Err(coded("short", "use 8 or more characters"));
    }
    if password != confirm {
        return Err(coded("mismatch", "passwords do not match"));
    }
    Ok(())
}

fn pieces_in(text: &str) -> Vec<String> {
    text.split(|c: char| c.is_whitespace() || c == ',' || c == ';')
        .filter_map(|t| {
            let up = t.trim().to_ascii_uppercase();
            up.starts_with("PS-").then_some(up)
        })
        .collect()
}

pub fn parse_recovery(text: &str) -> Result<RecoveryKey> {
    let pieces = pieces_in(text);
    if pieces.is_empty() {
        return Ok(RecoveryKey::parse(text)?);
    }
    let mut unique: Vec<String> = Vec::new();
    for p in pieces {
        if !unique.contains(&p) {
            unique.push(p);
        }
    }
    let need = presto_core::shamir::Share::decode(&unique[0])?.need as usize;
    if unique.len() < need {
        return Err(coded(
            "pieces",
            format!("{need} pieces are needed, {} given", unique.len()),
        ));
    }
    let refs: Vec<&str> = unique.iter().map(String::as_str).collect();
    presto_core::shamir::recovery_from(&refs).map_err(|e| coded("pieces", e.to_string()))
}

fn bio_account(vault_id: &str) -> String {
    format!("touch-id:{vault_id}")
}

fn subtitle(item: &Item) -> String {
    if item.kind == ItemType::Card
        && let Some(n) = item.get("card number")
    {
        let digits: String = n.chars().filter(|c| c.is_ascii_digit()).collect();
        if digits.len() >= 4 {
            return format!("•••• {}", &digits[digits.len() - 4..]);
        }
    }
    if let Some(u) = item.user_field().and_then(|k| item.fields.get(k))
        && !u.is_empty()
    {
        return u.clone();
    }
    item.fields
        .iter()
        .find(|(k, v)| !v.is_empty() && !item.is_secret(k))
        .map(|(_, v)| v.lines().next().unwrap_or_default().to_owned())
        .unwrap_or_default()
}

pub fn strength(value: &str) -> u8 {
    if value.is_empty() {
        return 0;
    }
    zxcvbn::zxcvbn(value, &[]).score() as u8
}

impl Default for AppCore {
    fn default() -> Self {
        Self::new()
    }
}

impl AppCore {
    pub fn new() -> AppCore {
        AppCore {
            cache: Mutex::new(None),
            setup: Mutex::new(None),
            recovery: Mutex::new(None),
            prompts: Mutex::new(HashMap::new()),
            next_prompt: AtomicU64::new(1),
            clip_gen: AtomicU64::new(0),
            clip_last: Mutex::new(None),
            test_clipboard: Mutex::new(None),
            last_sync: Mutex::new(None),
            was_unlocked: AtomicBool::new(false),
            lang: Mutex::new("en".into()),
            notify: OnceLock::new(),
            on_lock: OnceLock::new(),
            joining: Mutex::new(None),
            peer_server: OnceLock::new(),
            peer_ticks: AtomicU64::new(0),
        }
    }

    pub fn set_notify(&self, f: Notify) {
        let _ = self.notify.set(f);
    }

    pub fn set_peer_server(&self, s: Arc<peers::Server>) {
        let _ = self.peer_server.set(s);
    }

    pub fn set_on_lock(&self, f: Notify) {
        let _ = self.on_lock.set(f);
    }

    fn emit(&self, event: &str, payload: Value) {
        if let Some(f) = self.notify.get() {
            f(event, payload);
        }
    }

    pub fn home(&self) -> Result<Home> {
        Home::open(None)
    }

    pub fn korean(&self) -> bool {
        self.lang.lock().unwrap().starts_with("ko")
    }

    pub fn hello(&self, lang: String) -> Result<Value> {
        *self.lang.lock().unwrap() = lang;
        self.status()
    }

    pub fn bio_available(&self, home: &Home) -> bool {
        !home.store.is_test() && biometric::available()
    }

    pub fn forget_cache(&self) {
        *self.cache.lock().unwrap() = None;
    }

    fn read_doc(&self, home: &Home) -> Result<Doc> {
        if !home.exists() {
            return Err(coded("no-vault", "there is no vault on this device yet"));
        }
        home.read_doc()
    }

    fn session_key(&self, home: &Home, doc: &Doc) -> Result<Zeroizing<[u8; 32]>> {
        let now = now_ms();
        let mut cache = self.cache.lock().unwrap();
        if let Some(c) = cache.as_ref()
            && c.vault_id == doc.vault_id()
            && c.read.elapsed() < SESSION_CACHE
            && (c.expires == 0 || c.expires > now)
        {
            return Ok(c.vk.clone());
        }
        match home.session(doc)? {
            Some((vk, expires)) => {
                *cache = Some(Cached {
                    vault_id: doc.vault_id().to_owned(),
                    vk: vk.clone(),
                    expires,
                    read: Instant::now(),
                });
                Ok(vk)
            }
            None => {
                *cache = None;
                Err(coded("locked", "the vault is locked"))
            }
        }
    }

    pub fn open(&self) -> Result<(Home, Vault)> {
        let home = self.home()?;
        let doc = self.read_doc(&home)?;
        let vid = doc.vault_id().to_owned();
        let vk = self.session_key(&home, &doc)?;
        match Vault::with_key(doc, vk, &home.device.device_id) {
            Ok(v) => Ok((home, v)),
            Err(_) => {
                home.end_session(&vid)?;
                self.forget_cache();
                Err(coded("locked", "the vault key changed; unlock again"))
            }
        }
    }

    fn locks_at(&self, home: &Home, doc: &Doc) -> Option<u64> {
        if self.session_key(home, doc).is_err() {
            return None;
        }
        self.cache.lock().unwrap().as_ref().map(|c| c.expires)
    }

    pub fn status(&self) -> Result<Value> {
        let home = self.home()?;
        let prefs = Prefs::load(&home);
        let doc = if home.exists() {
            Some(home.read_doc()?)
        } else {
            None
        };
        let locks_at = doc.as_ref().and_then(|d| self.locks_at(&home, d));
        let unlocked = locks_at.is_some();
        self.was_unlocked.store(unlocked, Ordering::Relaxed);
        let available = self.bio_available(&home);
        Ok(json!({
            "exists": doc.is_some(),
            "locked": !unlocked,
            "locksAt": locks_at,
            "vaultId": doc.as_ref().map(|d| d.vault_id().to_owned()),
            "items": doc.as_ref().map(|d| d.live_ids().count()),
            "secretKeyOnDevice": match &doc { Some(d) => home.secret_key(d.vault_id())?.is_some(), None => false },
            "autoLockMinutes": home.device.auto_lock_minutes,
            "device": home.device.device_id,
            "vaultPath": home.vault_path(),
            "sync": home.device.sync,
            "lastSync": *self.last_sync.lock().unwrap(),
            "biometric": {
                "available": available,
                "enabled": prefs.biometric && available,
                "offered": prefs.biometric_offered,
                "verifyDays": prefs.verify_days,
                "due": prefs.password_due(now_ms()),
            },
            "agentDefault": access_name(prefs.agent_default),
            "ui": { "sidebarHidden": prefs.sidebar_hidden, "sidebarWidth": prefs.sidebar_width },
            "alwaysWhileLocked": home.device.always_while_locked,
            "testStore": home.store.is_test(),
            "platform": std::env::consts::OS,
            "canPair": self.peer_server.get().is_some(),
            "peers": peers::list(&home.dir),
        }))
    }

    fn merge_peers(&self, home: &Home, vault: &mut Vault) -> bool {
        let rep = presto_core::sync::pull(vault, &peers::root(&home.dir));
        let m = &rep.merged;
        let changed = m.added + m.updated + m.deleted > 0 || m.keyring;
        if changed {
            let _ = Self::store(home, vault);
            self.forget_cache();
        }
        changed
    }

    pub fn peer_arrived(&self) {
        if let Ok((home, mut vault)) = self.open()
            && self.merge_peers(&home, &mut vault)
        {
            self.emit("changed", json!({ "from": "peer" }));
        }
        self.emit("peers", json!({}));
    }

    pub fn pair_offer(&self) -> Result<Value> {
        self.open()?;
        let server = self
            .peer_server
            .get()
            .ok_or_else(|| coded("unsupported", "add phones from a computer"))?;
        let mut offer = server
            .offer()
            .map_err(|e| coded("network", e.to_string()))?;
        #[cfg(desktop)]
        if let Some(code) = offer["code"].as_str()
            && let Ok(qr) = qrcode::QrCode::with_error_correction_level(code, qrcode::EcLevel::M)
        {
            offer["svg"] = json!(
                qr.render::<qrcode::render::svg::Color>()
                    .quiet_zone(true)
                    .min_dimensions(220, 220)
                    .dark_color(qrcode::render::svg::Color("#111"))
                    .light_color(qrcode::render::svg::Color("#fff"))
                    .build()
            );
        }
        Ok(offer)
    }

    pub fn pair_cancel(&self) -> Result<Value> {
        if let Some(s) = self.peer_server.get() {
            s.cancel();
        }
        *self.joining.lock().unwrap() = None;
        Ok(json!({}))
    }

    pub fn pair_join(&self, code: String) -> Result<Value> {
        let home = self.home()?;
        let code = peers::parse_code(&code).map_err(|e| coded("pair-code", e.to_string()))?;
        let paired = peers::pair(&code, &home.device.device_id)
            .map_err(|e| coded("pair-failed", format!("{e:#}")))?;
        if home.exists() && home.read_doc()?.vault_id() != paired.doc.vault_id() {
            return Err(coded(
                "other-vault",
                "this device already has another vault",
            ));
        }
        let name = paired.peer.name.clone();
        *self.joining.lock().unwrap() = Some(paired);
        Ok(json!({ "name": name }))
    }

    pub fn pair_finish(&self, password: String) -> Result<Value> {
        let password = Zeroizing::new(password);
        let home = self.home()?;
        let paired = self
            .joining
            .lock()
            .unwrap()
            .take()
            .ok_or_else(|| coded("pair-failed", "start again"))?;
        let sk = SecretKey::parse(&paired.secret_key)?;
        let mut vault =
            match Vault::unlock(paired.doc.clone(), &password, &sk, &home.device.device_id) {
                Ok(v) => v,
                Err(e) => {
                    *self.joining.lock().unwrap() = Some(paired);
                    return Err(e.into());
                }
            };
        if home.exists() {
            Self::store(&home, &mut vault)?;
        } else {
            home.write_new(&vault)?;
        }
        home.keep_secret_key(vault.vault_id(), &sk)?;
        peers::keep(&home, &paired)?;
        home.keep_session(&vault, None)?;
        let mut prefs = Prefs::load(&home);
        prefs.last_password_at = now_ms();
        prefs.save(&home)?;
        platform::password_unlocked(vault.vault_id());
        self.after_unlock(&home, &mut vault);
        let offer = self.bio_available(&home) && !prefs.biometric && !prefs.biometric_offered;
        let mut status = self.status()?;
        status["offerBiometric"] = json!(offer);
        Ok(status)
    }

    pub fn peer_forget(&self, device: String) -> Result<Value> {
        let home = self.home()?;
        peers::forget(&home, &device)?;
        self.status()
    }

    pub fn peers_sync(&self) -> Result<Value> {
        let home = self.home()?;
        let report = peers::sync_all(&home, true)?;
        if let Ok((home, mut vault)) = self.open()
            && self.merge_peers(&home, &mut vault)
        {
            self.emit("changed", json!({ "from": "peer" }));
        }
        Ok(serde_json::to_value(report)?)
    }

    pub fn open_autofill_settings(&self) -> Result<Value> {
        if let Some(p) = platform::get() {
            p.open_autofill_settings();
        }
        Ok(json!({}))
    }

    fn after_unlock(&self, home: &Home, vault: &mut Vault) {
        self.forget_cache();
        if platform::accept_inbox(&home.dir, vault) > 0 {
            let _ = Self::store(home, vault);
        }
        self.merge_peers(home, vault);
        if home.device.sync.is_some() {
            self.record_sync(home.sync_now(vault));
        }
        platform::vault_changed(vault);
        self.was_unlocked.store(true, Ordering::Relaxed);
        self.emit("unlocked", json!({}));
    }

    fn record_sync(&self, r: Result<Option<presto_core::sync::SyncReport>>) -> Value {
        let v = match r {
            Ok(Some(rep)) => json!({
                "at": now_ms(), "ok": true, "devices": rep.devices,
                "added": rep.merged.added, "updated": rep.merged.updated, "deleted": rep.merged.deleted,
                "unreadable": rep.unreadable,
            }),
            Ok(None) => Value::Null,
            Err(e) => json!({ "at": now_ms(), "ok": false, "error": format!("{e:#}") }),
        };
        *self.last_sync.lock().unwrap() = if v.is_null() { None } else { Some(v.clone()) };
        v
    }

    pub fn setup_create(&self, password: String, confirm: String) -> Result<Value> {
        let password = Zeroizing::new(password);
        let confirm = Zeroizing::new(confirm);
        let home = self.home()?;
        if home.exists() {
            return Err(coded("exists", "this device already has a vault"));
        }
        check_new(&password, &confirm)?;
        let created = Vault::create(&password, &home.device.device_id, now_ms())?;
        let mut vault = created.vault;
        home.write_new(&vault)?;
        home.keep_secret_key(vault.vault_id(), &created.secret_key)?;
        home.keep_session(&vault, None)?;
        let mut prefs = Prefs::load(&home);
        prefs.last_password_at = now_ms();
        prefs.biometric = false;
        prefs.biometric_offered = false;
        prefs.save(&home)?;
        let vid = vault.vault_id().to_owned();
        let words: Vec<String> = created
            .recovery
            .words()
            .iter()
            .map(|w| w.to_string())
            .collect();
        let secret = created.secret_key.display().to_string();
        *self.setup.lock().unwrap() = Some(PendingSetup {
            vault_id: vid.clone(),
            recovery: created.recovery,
            secret_key: created.secret_key,
        });
        self.after_unlock(&home, &mut vault);
        Ok(json!({
            "words": words,
            "secretKey": secret,
            "kitPath": self.kit_dir(&home).join(kit_name(&vid)),
            "offerBiometric": self.bio_available(&home),
        }))
    }

    fn kit_dir(&self, home: &Home) -> PathBuf {
        if home.store.is_test() {
            home.dir.clone()
        } else {
            dirs::download_dir().unwrap_or_else(|| home.dir.clone())
        }
    }

    pub fn setup_save_kit(&self, path: String) -> Result<Value> {
        let pending = self.setup.lock().unwrap();
        let p = pending
            .as_ref()
            .ok_or_else(|| coded("other", "setup is already finished"))?;
        let text = p.recovery.file(Some(&p.secret_key), &p.vault_id);
        write_private(Path::new(&path), text.as_bytes())?;
        Ok(json!({ "saved": path }))
    }

    pub fn setup_finish(&self) -> Result<Value> {
        *self.setup.lock().unwrap() = None;
        self.status()
    }

    pub fn unlock(&self, password: String) -> Result<Value> {
        let password = Zeroizing::new(password);
        let home = self.home()?;
        let doc = self.read_doc(&home)?;
        let sk = home.secret_key(doc.vault_id())?.ok_or_else(|| {
            coded(
                "no-secret-key",
                "this device has no secret key for this vault",
            )
        })?;
        let mut vault = Vault::unlock(doc, &password, &sk, &home.device.device_id)?;
        home.keep_session(&vault, None)?;
        let mut prefs = Prefs::load(&home);
        prefs.last_password_at = now_ms();
        if prefs.biometric && !platform::guards_biometric_items() {
            home.store
                .set(&bio_account(vault.vault_id()), vault.key().as_ref())?;
        }
        prefs.save(&home)?;
        platform::password_unlocked(vault.vault_id());
        self.after_unlock(&home, &mut vault);
        let offer = self.bio_available(&home) && !prefs.biometric && !prefs.biometric_offered;
        Ok(json!({ "offerBiometric": offer }))
    }

    pub fn unlock_biometric(&self, reason: String) -> Result<Value> {
        let home = self.home()?;
        let doc = self.read_doc(&home)?;
        let mut prefs = Prefs::load(&home);
        if !prefs.biometric || !self.bio_available(&home) {
            return Err(coded("biometric-off", "Touch ID unlock is off"));
        }
        if prefs.password_due(now_ms()) {
            return Err(coded(
                "password-due",
                format!(
                    "password verification is set to every {} days",
                    prefs.verify_days
                ),
            ));
        }
        if !platform::guards_biometric_items() && !biometric::authenticate(&reason)? {
            return Err(coded("biometric-cancelled", "Touch ID did not unlock"));
        }
        let vid = doc.vault_id().to_owned();
        let outdated = || coded("biometric-outdated", "Touch ID unlock is out of date");
        let raw = match home.store.get(&bio_account(&vid)) {
            Ok(raw) => raw.ok_or_else(outdated)?,
            Err(e) if platform::guards_biometric_items() && e.to_string().contains("cancel") => {
                return Err(coded("biometric-cancelled", "Touch ID did not unlock"));
            }
            Err(e) => return Err(e),
        };
        let vk: [u8; 32] = raw.as_slice().try_into().map_err(|_| outdated())?;
        let mut vault = match Vault::with_key(doc, Zeroizing::new(vk), &home.device.device_id) {
            Ok(v) => v,
            Err(_) => {
                home.store.delete(&bio_account(&vid))?;
                prefs.biometric = false;
                prefs.save(&home)?;
                return Err(outdated());
            }
        };
        home.keep_session(&vault, None)?;
        self.after_unlock(&home, &mut vault);
        Ok(json!({}))
    }

    pub fn enable_biometric(&self, reason: String) -> Result<Value> {
        let (home, vault) = self.open()?;
        if !self.bio_available(&home) {
            return Err(coded("biometric-unavailable", "Touch ID is not available"));
        }
        if !platform::guards_biometric_items() && !biometric::authenticate(&reason)? {
            return Err(coded("biometric-cancelled", "Touch ID was cancelled"));
        }
        match home
            .store
            .set(&bio_account(vault.vault_id()), vault.key().as_ref())
        {
            Ok(()) => {}
            Err(e) if platform::guards_biometric_items() && e.to_string().contains("cancel") => {
                return Err(coded("biometric-cancelled", "Touch ID was cancelled"));
            }
            Err(e) => return Err(e),
        }
        let mut prefs = Prefs::load(&home);
        prefs.biometric = true;
        prefs.biometric_offered = true;
        prefs.last_password_at = prefs.last_password_at.max(1);
        prefs.save(&home)?;
        self.status()
    }

    pub fn decline_biometric(&self) -> Result<Value> {
        let home = self.home()?;
        let mut prefs = Prefs::load(&home);
        prefs.biometric_offered = true;
        prefs.save(&home)?;
        self.status()
    }

    pub fn disable_biometric(&self) -> Result<Value> {
        let home = self.home()?;
        if home.exists() {
            let doc = home.read_doc()?;
            home.store.delete(&bio_account(doc.vault_id()))?;
        }
        let mut prefs = Prefs::load(&home);
        prefs.biometric = false;
        prefs.biometric_offered = true;
        prefs.save(&home)?;
        self.status()
    }

    pub fn set_verify_days(&self, days: u32) -> Result<Value> {
        if !VERIFY_CHOICES.contains(&days) {
            return Err(coded("invalid", "choose off, 14, 30 or 90 days"));
        }
        let home = self.home()?;
        let mut prefs = Prefs::load(&home);
        prefs.verify_days = days;
        prefs.save(&home)?;
        platform::verify_days(days);
        self.status()
    }

    pub fn lock(&self) -> Result<Value> {
        let home = self.home()?;
        if home.exists() {
            let doc = home.read_doc()?;
            home.end_session(doc.vault_id())?;
        }
        self.forget_cache();
        *self.recovery.lock().unwrap() = None;
        self.clear_clipboard_now();
        self.was_unlocked.store(false, Ordering::Relaxed);
        if let Some(f) = self.on_lock.get() {
            f("locked", json!({}));
        }
        self.emit("locked", json!({}));
        Ok(json!({}))
    }

    pub fn watch(&self) {
        let home = match self.home() {
            Ok(h) => h,
            Err(_) => return,
        };
        let Ok(doc) = self.read_doc(&home) else {
            return;
        };
        let unlocked = self.session_key(&home, &doc).is_ok();
        if self.was_unlocked.swap(unlocked, Ordering::Relaxed) && !unlocked {
            self.forget_cache();
            self.clear_clipboard_now();
            if let Some(f) = self.on_lock.get() {
                f("locked", json!({}));
            }
            self.emit("locked", json!({}));
        }
    }

    pub fn sync_tick(&self) {
        let n = self.peer_ticks.fetch_add(1, Ordering::Relaxed);
        if n.is_multiple_of(3)
            && let Ok(home) = self.home()
            && peers::list(&home.dir).iter().any(|p| p.serves)
            && peers::sync_all(&home, n.is_multiple_of(15)).is_ok()
            && let Ok((home, mut vault)) = self.open()
            && self.merge_peers(&home, &mut vault)
        {
            self.emit("changed", json!({ "from": "peer" }));
        }
        let Ok((home, mut vault)) = self.open() else {
            return;
        };
        if home.device.sync.is_none() {
            return;
        }
        let v = self.record_sync(home.sync_now(&mut vault));
        let changed = ["added", "updated", "deleted"]
            .iter()
            .any(|k| v[k].as_u64().unwrap_or(0) > 0);
        if changed {
            self.emit("changed", json!({ "from": "sync" }));
        }
    }

    pub fn set_auto_lock(&self, minutes: u64) -> Result<Value> {
        if !LOCK_CHOICES.contains(&minutes) {
            return Err(coded("invalid", "not an auto-lock choice"));
        }
        let mut home = self.home()?;
        home.device.auto_lock_minutes = minutes;
        home.save_device()?;
        if let Ok((home, vault)) = self.open() {
            home.keep_session(&vault, None)?;
            self.forget_cache();
        }
        self.status()
    }

    pub fn recovery_check(&self, words: String) -> Result<Value> {
        let words = Zeroizing::new(words);
        let home = self.home()?;
        let doc = self.read_doc(&home)?;
        let rk = parse_recovery(&words)?;
        let vault = Vault::recover(doc, &rk, &home.device.device_id)?;
        Ok(json!({ "ok": true, "secretKeyOnDevice": home.secret_key(vault.vault_id())?.is_some() }))
    }

    pub fn recovery_from_file(&self, path: String) -> Result<Value> {
        let text = Zeroizing::new(
            std::fs::read_to_string(&path).with_context(|| format!("reading {path}"))?,
        );
        let pieces = pieces_in(&text);
        if let Some(p) = pieces.first() {
            presto_core::shamir::Share::decode(p).map_err(|e| coded("pieces", e.to_string()))?;
            return Ok(json!({ "piece": p }));
        }
        let words = presto_core::keys::words_in(&text);
        RecoveryKey::parse(&words)?;
        Ok(json!({ "words": words.as_str() }))
    }

    pub fn recover_finish(
        &self,
        words: String,
        password: String,
        confirm: String,
    ) -> Result<Value> {
        let words = Zeroizing::new(words);
        let password = Zeroizing::new(password);
        let confirm = Zeroizing::new(confirm);
        check_new(&password, &confirm)?;
        let home = self.home()?;
        let doc = self.read_doc(&home)?;
        let rk = parse_recovery(&words)?;
        let mut vault = Vault::recover(doc, &rk, &home.device.device_id)?;
        let (sk, fresh) = match home.secret_key(vault.vault_id())? {
            Some(sk) => (sk, false),
            None => (SecretKey::generate(), true),
        };
        vault.change_password(&password, &sk, now_ms())?;
        Self::store(&home, &mut vault)?;
        home.keep_secret_key(vault.vault_id(), &sk)?;
        home.keep_session(&vault, None)?;
        let mut prefs = Prefs::load(&home);
        prefs.last_password_at = now_ms();
        prefs.save(&home)?;
        if prefs.biometric && !platform::guards_biometric_items() {
            home.store
                .set(&bio_account(vault.vault_id()), vault.key().as_ref())?;
        }
        platform::password_unlocked(vault.vault_id());
        self.after_unlock(&home, &mut vault);
        Ok(json!({ "newSecretKey": fresh.then(|| sk.display().to_string()) }))
    }

    pub fn change_password(
        &self,
        current: String,
        password: String,
        confirm: String,
    ) -> Result<Value> {
        let current = Zeroizing::new(current);
        let password = Zeroizing::new(password);
        let confirm = Zeroizing::new(confirm);
        let home = self.home()?;
        let doc = self.read_doc(&home)?;
        let sk = home
            .secret_key(doc.vault_id())?
            .ok_or_else(|| coded("no-secret-key", "this device has no secret key"))?;
        let mut vault = Vault::unlock(doc, &current, &sk, &home.device.device_id)?;
        check_new(&password, &confirm)?;
        vault.change_password(&password, &sk, now_ms())?;
        Self::store(&home, &mut vault)?;
        let mut prefs = Prefs::load(&home);
        prefs.last_password_at = now_ms();
        prefs.save(&home)?;
        Ok(json!({}))
    }

    pub fn secret_key_show(&self, password: String) -> Result<Value> {
        let password = Zeroizing::new(password);
        let home = self.home()?;
        let doc = self.read_doc(&home)?;
        let sk = home
            .secret_key(doc.vault_id())?
            .ok_or_else(|| coded("no-secret-key", "this device has no secret key"))?;
        Vault::unlock(doc, &password, &sk, &home.device.device_id)?;
        Ok(json!({ "secretKey": sk.display().as_str() }))
    }

    pub fn recovery_new_start(&self, password: String) -> Result<Value> {
        let password = Zeroizing::new(password);
        let home = self.home()?;
        let doc = self.read_doc(&home)?;
        let sk = home
            .secret_key(doc.vault_id())?
            .ok_or_else(|| coded("no-secret-key", "this device has no secret key"))?;
        let mut vault = Vault::unlock(doc, &password, &sk, &home.device.device_id)?;
        let fresh = vault.new_recovery(now_ms())?;
        let words: Vec<String> = fresh.words().iter().map(|w| w.to_string()).collect();
        let mut picks = [0usize; 3];
        let mut taken: Vec<usize> = Vec::new();
        while taken.len() < 3 {
            let r = u16::from_le_bytes(crypto::random::<2>()) as usize % words.len();
            if !taken.contains(&r) {
                taken.push(r);
            }
        }
        taken.sort_unstable();
        picks.copy_from_slice(&taken);
        let vid = vault.vault_id().to_owned();
        *self.recovery.lock().unwrap() = Some(PendingRecovery {
            vault,
            recovery: fresh,
            picks,
        });
        Ok(json!({
            "words": words,
            "picks": picks,
            "kitPath": self.kit_dir(&home).join(kit_name(&vid)),
        }))
    }

    pub fn recovery_new_save_kit(&self, path: String) -> Result<Value> {
        let home = self.home()?;
        let pending = self.recovery.lock().unwrap();
        let p = pending
            .as_ref()
            .ok_or_else(|| coded("other", "start again"))?;
        let sk = home.secret_key(p.vault.vault_id())?;
        let text = p.recovery.file(sk.as_ref(), p.vault.vault_id());
        write_private(Path::new(&path), text.as_bytes())?;
        Ok(json!({ "saved": path }))
    }

    pub fn recovery_new_confirm(&self, answers: Vec<String>) -> Result<Value> {
        let home = self.home()?;
        let mut pending = self.recovery.lock().unwrap();
        let p = pending
            .as_mut()
            .ok_or_else(|| coded("other", "start again"))?;
        let words = p.recovery.words();
        let ok = answers.len() == 3
            && p.picks
                .iter()
                .zip(answers.iter())
                .all(|(i, a)| a.trim().to_lowercase() == words[*i]);
        if !ok {
            return Err(coded(
                "words",
                "those words don't match your new recovery key",
            ));
        }
        Self::store(&home, &mut p.vault)?;
        *pending = None;
        Ok(json!({}))
    }

    pub fn emergency_kit(
        &self,
        words: String,
        people: u8,
        need: u8,
        folder: String,
    ) -> Result<Value> {
        let words = Zeroizing::new(words);
        let home = self.home()?;
        let doc = self.read_doc(&home)?;
        let rk = RecoveryKey::parse(&words)?;
        Vault::recover(doc.clone(), &rk, &home.device.device_id)?;
        let shares = presto_core::shamir::split_recovery(&rk, need, people)
            .map_err(|e| coded("invalid", e.to_string()))?;
        let dir = PathBuf::from(folder);
        std::fs::create_dir_all(&dir)?;
        let mut paths = Vec::new();
        for s in &shares {
            let text = format!(
                "Presto emergency piece {x} of {people}\n\n\
                 Someone trusts you with a piece of their Presto vault.\n\
                 {need} pieces together can open it, for example if they lose access or cannot.\n\
                 One piece alone reveals nothing. Keep it private and offline.\n\
                 To use it, the pieces are entered in Presto under Forgot password > Use emergency pieces.\n\n\
                 Vault: {vault}\n\
                 Piece: {piece}\n",
                x = s.x,
                vault = doc.vault_id(),
                piece = s.encode().as_str(),
            );
            let path = dir.join(format!("presto-emergency-piece-{}-of-{people}.txt", s.x));
            write_private(&path, text.as_bytes())?;
            paths.push(path);
        }
        let _ = activity::note(
            &home,
            "you",
            "-",
            &format!("{people} emergency pieces, {need} needed"),
            "emergency-kit",
            None,
        );
        Ok(json!({ "paths": paths, "folder": dir }))
    }

    pub fn default_folder(&self) -> Result<Value> {
        let home = self.home()?;
        Ok(json!({ "folder": self.kit_dir(&home) }))
    }

    pub fn recovery_new_cancel(&self) -> Result<Value> {
        *self.recovery.lock().unwrap() = None;
        Ok(json!({}))
    }

    pub fn reset(&self, confirm: String) -> Result<Value> {
        let typed = confirm.trim().to_lowercase();
        if typed != "reset" && typed != "초기화" {
            return Err(coded("confirm", "type the word to confirm"));
        }
        let mut home = self.home()?;
        if home.exists() {
            let doc = home.read_doc()?;
            let vid = doc.vault_id().to_owned();
            home.end_session(&vid)?;
            home.store.delete(&format!("secret-key:{vid}"))?;
            home.store.delete(&bio_account(&vid))?;
            home.forget_always(&vid)?;
            platform::vault_removed(&vid);
            peers::forget_all(&home)?;
            let path = home.vault_path();
            std::fs::remove_file(&path)?;
            let _ = std::fs::remove_file(path.with_extension("presto.lock"));
        }
        home.device.vault = None;
        home.device.sync = None;
        home.save_device()?;
        let mut prefs = Prefs::load(&home);
        prefs.biometric = false;
        prefs.biometric_offered = false;
        prefs.save(&home)?;
        self.forget_cache();
        *self.last_sync.lock().unwrap() = None;
        self.was_unlocked.store(false, Ordering::Relaxed);
        self.emit("changed", json!({ "from": "reset" }));
        self.status()
    }

    fn overview(&self, id: &str, item: &Item, default: Access) -> Value {
        json!({
            "id": id,
            "type": item.kind.name(),
            "title": item.title,
            "subtitle": subtitle(item),
            "sites": item.sites(),
            "favorite": item.favorite,
            "folder": item.folder,
            "tags": item.tags,
            "totp": item.totp.is_some(),
            "access": access_name(item.access_for(default)),
            "accessSet": item.access.is_some(),
            "passkeys": item.passkeys.len(),
            "hasPassword": item.password_field().is_some_and(|k| !item.fields[k].is_empty()),
            "createdAt": item.created_at,
            "updatedAt": item.updated_at,
            "trashedAt": item.trashed_at,
        })
    }

    pub fn items_list(&self) -> Result<Value> {
        let (home, mut vault) = self.open()?;
        if vault.purge_trash(now_ms(), TRASH_KEEP_MS)? > 0 {
            Self::store(&home, &mut vault)?;
        }
        let default = Prefs::load(&home).agent_default;
        let mut items = Vec::new();
        let mut unreadable = 0;
        for (id, item) in vault.items() {
            match item {
                Ok(item) => items.push(self.overview(&id, &item, default)),
                Err(_) => unreadable += 1,
            }
        }
        let trash: Vec<Value> = vault
            .trashed()
            .into_iter()
            .map(|(id, item)| self.overview(&id, &item, default))
            .collect();
        Ok(json!({ "items": items, "unreadable": unreadable, "trash": trash }))
    }

    pub fn item_open(&self, id: String) -> Result<Value> {
        let (home, vault) = self.open()?;
        let item = vault.get(&id)?;
        let mut v = self.overview(&id, &item, Prefs::load(&home).agent_default);
        let fields: Vec<Value> = item
            .fields
            .iter()
            .map(|(k, val)| {
                let secret = item.is_secret(k);
                let mut f = json!({ "label": k, "secret": secret, "empty": val.is_empty() });
                if !secret {
                    f["value"] = json!(val);
                } else {
                    f["strength"] = json!(if is_password_name(k) {
                        Some(strength(val))
                    } else {
                        None
                    });
                }
                f
            })
            .collect();
        v["fields"] = json!(fields);
        v["notes"] = json!(item.notes);
        v["history"] = json!(
            item.history
                .iter()
                .map(|h| json!({ "until": h.until }))
                .collect::<Vec<_>>()
        );
        v["passkeys"] = json!(
            item.passkeys
                .iter()
                .map(|p| json!({
                    "credentialId": p.credential_id,
                    "rpId": p.rp_id,
                    "userName": p.user_name,
                    "displayName": p.display_name,
                    "createdAt": p.created_at,
                }))
                .collect::<Vec<_>>()
        );
        v["passwordLabel"] = json!(item.password_field());
        v["usernameLabel"] = json!(item.user_field());
        Ok(v)
    }

    fn value_of(item: &Item, field: &str) -> Result<(String, Zeroizing<String>)> {
        if field == "notes" {
            return Ok(("notes".into(), Zeroizing::new(item.notes.clone())));
        }
        if field == "totp" {
            let seed = item
                .totp
                .as_deref()
                .ok_or_else(|| coded("invalid", "no one-time code"))?;
            let t = totp::Totp::parse(seed)?;
            return Ok((
                "one-time code".into(),
                Zeroizing::new(t.code_at(now_ms() / 1000)),
            ));
        }
        if let Some(n) = field.strip_prefix("history:") {
            let i: usize = n
                .parse()
                .map_err(|_| coded("invalid", "bad history entry"))?;
            let h = item
                .history
                .get(i)
                .ok_or_else(|| coded("invalid", "no such history entry"))?;
            return Ok(("previous password".into(), Zeroizing::new(h.value.clone())));
        }
        let label = match field {
            "password" => item.password_field(),
            "username" => item.user_field(),
            other => item.label(other),
        }
        .ok_or_else(|| coded("invalid", format!("{} has no {field}", item.title)))?
        .to_owned();
        let v = Zeroizing::new(item.fields[&label].clone());
        Ok((label, v))
    }

    pub fn item_reveal(&self, id: String, field: String) -> Result<Value> {
        let (home, vault) = self.open()?;
        let item = vault.get(&id)?;
        let (label, value) = Self::value_of(&item, &field)?;
        let _ = activity::note(&home, "you", &id, &item.title, "reveal", None);
        Ok(json!({ "label": label, "value": value.as_str() }))
    }

    pub fn item_copy(&self, id: String, field: String) -> Result<Value> {
        let (home, vault) = self.open()?;
        let item = vault.get(&id)?;
        let (label, value) = Self::value_of(&item, &field)?;
        let secret = field == "totp" || field.starts_with("history:") || item.is_secret(&label);
        self.copy_value(&home, value, secret)?;
        let action = if field == "totp" { "totp" } else { "copy" };
        let _ = activity::note(&home, "you", &id, &item.title, action, None);
        Ok(
            json!({ "label": label, "clearsIn": if secret { Some(CLIPBOARD_SECONDS) } else { None } }),
        )
    }

    pub fn copy_text(&self, value: String, secret: bool) -> Result<Value> {
        let home = self.home()?;
        self.copy_value(&home, Zeroizing::new(value), secret)?;
        Ok(json!({ "clearsIn": if secret { Some(CLIPBOARD_SECONDS) } else { None } }))
    }

    fn copy_value(&self, home: &Home, value: Zeroizing<String>, secret: bool) -> Result<()> {
        let generation = self.clip_gen.fetch_add(1, Ordering::SeqCst) + 1;
        if home.store.is_test() {
            *self.test_clipboard.lock().unwrap() = Some(value);
            return Ok(());
        }
        set_clipboard(&value, secret)?;
        if !secret {
            *self.clip_last.lock().unwrap() = None;
            return Ok(());
        }
        *self.clip_last.lock().unwrap() = Some(value.clone());
        std::thread::spawn({
            let value = value.clone();
            let shared = CLIP_STATE
                .get_or_init(|| Arc::new(AtomicU64::new(0)))
                .clone();
            shared.store(generation, Ordering::SeqCst);
            move || {
                std::thread::sleep(Duration::from_secs(CLIPBOARD_SECONDS));
                if shared.load(Ordering::SeqCst) == generation {
                    clear_if_same(&value);
                }
            }
        });
        Ok(())
    }

    fn clear_clipboard_now(&self) {
        if let Some(v) = self.clip_last.lock().unwrap().take() {
            if let Some(s) = CLIP_STATE.get() {
                s.fetch_add(1, Ordering::SeqCst);
            }
            clear_if_same(&v);
        }
    }

    pub fn test_clipboard(&self) -> Option<String> {
        self.test_clipboard
            .lock()
            .unwrap()
            .as_ref()
            .map(|v| v.to_string())
    }

    pub fn item_totp(&self, id: String) -> Result<Value> {
        let (_, vault) = self.open()?;
        let item = vault.get(&id)?;
        let seed = item
            .totp
            .as_deref()
            .ok_or_else(|| coded("invalid", "no one-time code"))?;
        let t = totp::Totp::parse(seed)?;
        let now = now_ms() / 1000;
        Ok(json!({ "code": t.code_at(now), "left": t.seconds_left(now), "period": t.period }))
    }

    pub fn item_draft(&self, id: String) -> Result<Value> {
        let (_, vault) = self.open()?;
        let item = vault.get(&id)?;
        let fields: Vec<Value> = item
            .fields
            .iter()
            .map(|(k, v)| json!({ "label": k, "value": v, "secret": item.is_secret(k) }))
            .collect();
        Ok(json!({
            "type": item.kind.name(),
            "title": item.title,
            "sites": item.sites(),
            "fields": fields,
            "totp": item.totp,
            "notes": item.notes,
            "favorite": item.favorite,
            "tags": item.tags,
            "folder": item.folder,
            "access": item.access.map(access_name),
        }))
    }

    pub fn item_new_draft(&self, kind: String) -> Result<Value> {
        let kind = ItemType::parse(&kind).ok_or_else(|| coded("invalid", "unknown item type"))?;
        let fields: Vec<Value> = kind
            .starting_fields()
            .iter()
            .map(|label| {
                let probe = Item::new(kind, "x");
                json!({ "label": label, "value": "", "secret": probe.is_secret(label) })
            })
            .collect();
        Ok(json!({
            "type": kind.name(),
            "title": "",
            "sites": [],
            "fields": fields,
            "totp": null,
            "notes": "",
            "favorite": false,
            "tags": [],
            "folder": null,
            "access": null,
        }))
    }

    fn apply_draft(item: &mut Item, d: Draft, now: u64) -> Result<()> {
        let title = d.title.trim();
        if title.is_empty() {
            return Err(coded("title", "item name is required"));
        }
        item.title = title.to_owned();
        let mut sites: Vec<String> = Vec::new();
        for s in d.sites.iter().map(|s| s.trim()).filter(|s| !s.is_empty()) {
            if !sites.iter().any(|x| x == s) {
                sites.push(s.to_owned());
            }
        }
        item.url = sites.first().cloned().unwrap_or_default();
        item.urls = sites.into_iter().skip(1).collect();
        let old_pw_label = item.password_field().map(str::to_owned);
        let old_pw = old_pw_label
            .as_ref()
            .and_then(|k| item.fields.get(k))
            .cloned();
        let mut fields = item.fields.clone();
        fields.clear();
        let mut secret = Vec::new();
        let mut new_pw: Option<(String, String)> = None;
        for f in d.fields {
            let label = f.label.trim().to_owned();
            if label.is_empty() {
                continue;
            }
            if is_password_name(&label) && new_pw.is_none() {
                new_pw = Some((label.clone(), f.value.clone()));
                fields.insert(label.clone(), old_pw.clone().unwrap_or_default());
            } else {
                fields.insert(label.clone(), f.value);
            }
            if f.secret {
                secret.push(label);
            }
        }
        item.fields = fields;
        item.secret = secret;
        if let Some((label, value)) = new_pw {
            if old_pw_label
                .as_deref()
                .is_some_and(|o| o.eq_ignore_ascii_case(&label))
            {
                item.set_password(value, now);
            } else {
                item.fields.insert(label, value);
            }
        }
        item.totp = match d.totp.as_deref().map(str::trim) {
            Some(t) if !t.is_empty() => {
                totp::Totp::parse(t).map_err(|e| coded("totp", e.to_string()))?;
                Some(t.to_owned())
            }
            _ => None,
        };
        item.notes = d.notes;
        item.favorite = d.favorite;
        let mut tags: Vec<String> = Vec::new();
        for t in d.tags.iter().map(|t| t.trim()).filter(|t| !t.is_empty()) {
            if !tags.iter().any(|x| x.eq_ignore_ascii_case(t)) {
                tags.push(t.to_owned());
            }
        }
        item.tags = tags;
        item.folder = d
            .folder
            .map(|f| f.trim().to_owned())
            .filter(|f| !f.is_empty());
        item.access = match d.access.as_deref() {
            None | Some("") | Some("default") => None,
            Some(a) => Some(Access::parse(a).ok_or_else(|| coded("invalid", "bad agent access"))?),
        };
        Ok(())
    }

    pub fn item_save(&self, id: Option<String>, draft: Draft) -> Result<Value> {
        let (home, mut vault) = self.open()?;
        let now = now_ms();
        let id = match id {
            Some(id) => {
                let mut item = vault.get(&id)?;
                Self::apply_draft(&mut item, draft, now)?;
                vault.update(&id, item, now)?;
                id
            }
            None => {
                let kind = ItemType::parse(&draft.kind)
                    .ok_or_else(|| coded("invalid", "unknown item type"))?;
                let mut item = Item::new(kind, "");
                Self::apply_draft(&mut item, draft, now)?;
                vault.add(item, now)?
            }
        };
        Self::store(&home, &mut vault)?;
        let title = vault.get(&id)?.title.clone();
        let _ = activity::note(&home, "you", &id, &title, "save", None);
        self.emit("changed", json!({ "from": "app" }));
        Ok(json!({ "id": id }))
    }

    pub fn item_delete(&self, id: String) -> Result<Value> {
        let (home, mut vault) = self.open()?;
        let title = vault.get(&id)?.title.clone();
        vault.trash(&id, now_ms())?;
        Self::store(&home, &mut vault)?;
        let _ = activity::note(&home, "you", &id, &title, "delete", None);
        self.emit("changed", json!({ "from": "app" }));
        Ok(json!({}))
    }

    pub fn item_passkey_delete(&self, id: String, credential_id: String) -> Result<Value> {
        let (home, mut vault) = self.open()?;
        let mut item = vault.get(&id)?;
        let before = item.passkeys.len();
        item.passkeys.retain(|p| p.credential_id != credential_id);
        if item.passkeys.len() == before {
            return Err(coded("invalid", "no such passkey"));
        }
        let title = item.title.clone();
        vault.update(&id, item, now_ms())?;
        Self::store(&home, &mut vault)?;
        let _ = activity::note(&home, "you", &id, &title, "delete", Some("passkey"));
        self.emit("changed", json!({ "from": "app" }));
        Ok(json!({}))
    }

    pub fn item_favorite(&self, id: String, on: bool) -> Result<Value> {
        let (home, mut vault) = self.open()?;
        let mut item = vault.get(&id)?;
        item.favorite = on;
        vault.update(&id, item, now_ms())?;
        Self::store(&home, &mut vault)?;
        self.emit("changed", json!({ "from": "app" }));
        Ok(json!({}))
    }

    pub fn items_delete(&self, ids: Vec<String>) -> Result<Value> {
        let (home, mut vault) = self.open()?;
        let now = now_ms();
        let mut gone = Vec::new();
        for id in &ids {
            let Ok(item) = vault.get(id) else { continue };
            vault.trash(id, now)?;
            gone.push((id.clone(), item.title.clone()));
        }
        Self::store(&home, &mut vault)?;
        for (id, title) in &gone {
            let _ = activity::note(&home, "you", id, title, "delete", None);
        }
        self.emit("changed", json!({ "from": "app" }));
        Ok(json!({ "deleted": gone.len() }))
    }

    pub fn items_restore(&self, ids: Vec<String>) -> Result<Value> {
        let (home, mut vault) = self.open()?;
        let now = now_ms();
        for id in &ids {
            if vault.get(id).is_ok() {
                vault.restore(id, now)?;
            }
        }
        Self::store(&home, &mut vault)?;
        self.emit("changed", json!({ "from": "app" }));
        Ok(json!({}))
    }

    pub fn items_purge(&self, ids: Vec<String>) -> Result<Value> {
        let (home, mut vault) = self.open()?;
        let now = now_ms();
        let mut n = 0;
        for id in &ids {
            if vault.get(id).is_ok_and(|i| i.trashed_at.is_some()) {
                vault.delete(id, now)?;
                n += 1;
            }
        }
        Self::store(&home, &mut vault)?;
        self.emit("changed", json!({ "from": "app" }));
        Ok(json!({ "deleted": n }))
    }

    pub fn items_favorite(&self, ids: Vec<String>, on: bool) -> Result<Value> {
        let (home, mut vault) = self.open()?;
        let now = now_ms();
        for id in &ids {
            let Ok(mut item) = vault.get(id) else {
                continue;
            };
            if item.favorite != on {
                item.favorite = on;
                vault.update(id, item, now)?;
            }
        }
        Self::store(&home, &mut vault)?;
        self.emit("changed", json!({ "from": "app" }));
        Ok(json!({}))
    }

    pub fn item_set_access(&self, id: String, access: Option<String>) -> Result<Value> {
        let (home, mut vault) = self.open()?;
        let mut item = vault.get(&id)?;
        item.access = match access.as_deref() {
            None | Some("") | Some("default") => None,
            Some(a) => Some(Access::parse(a).ok_or_else(|| coded("invalid", "bad agent access"))?),
        };
        let title = item.title.clone();
        vault.update(&id, item, now_ms())?;
        Self::store(&home, &mut vault)?;
        let _ = activity::note(&home, "you", &id, &title, "save", Some("agent access"));
        self.emit("changed", json!({ "from": "app" }));
        Ok(json!({}))
    }

    pub fn activity(&self, id: Option<String>) -> Result<Value> {
        let (home, _) = self.open()?;
        let mut all = activity::read(&home)?;
        if let Some(id) = id {
            all.retain(|e| e.item == id);
        }
        all.reverse();
        Ok(serde_json::to_value(&all)?)
    }

    pub fn generate(&self, options: GenOptions) -> Result<Value> {
        let o = options;
        let value = if o.mode == "passphrase" {
            generator::passphrase(&PassphraseRules {
                words: o.words,
                separator: o.separator,
                capitalize: o.capitalize,
                number: o.number,
            })?
        } else {
            generator::password(&PasswordRules {
                length: o.length,
                upper: o.upper,
                lower: o.lower,
                digits: o.digits,
                symbols: o.symbols,
                min_digits: o.min_digits,
                min_symbols: o.min_symbols,
                avoid_look_alikes: o.avoid_look_alikes,
                ..Default::default()
            })?
        };
        Ok(json!({ "value": value.as_str(), "strength": strength(&value) }))
    }

    pub fn strength(&self, value: String) -> Result<Value> {
        let value = Zeroizing::new(value);
        Ok(json!({ "strength": strength(&value) }))
    }

    fn plan_import(path: &str, now: u64, existing: &[Item]) -> Result<io::Imported> {
        let text = Zeroizing::new(
            std::fs::read_to_string(path).with_context(|| format!("reading {path}"))?,
        );
        Ok(io::plan_import(&text, now, existing)?)
    }

    pub fn import_preview(&self, path: String) -> Result<Value> {
        let (_, vault) = self.open()?;
        let existing: Vec<Item> = vault
            .items()
            .into_iter()
            .filter_map(|(_, i)| i.ok())
            .collect();
        let plan = Self::plan_import(&path, now_ms(), &existing)?;
        Ok(json!({
            "source": plan.source,
            "items": plan.items.iter().map(|i| json!({ "title": i.title, "type": i.kind.name(), "site": i.sites().first() })).collect::<Vec<_>>(),
            "skipped": plan.skipped,
        }))
    }

    pub fn import_candidates(&self) -> Result<Value> {
        const MAX_AGE: Duration = Duration::from_secs(60 * 24 * 60 * 60);
        const MAX_SIZE: u64 = 20 * 1024 * 1024;
        const MAX_FOUND: usize = 8;
        let (_, vault) = self.open()?;
        let Some(dir) = dirs::download_dir() else {
            return Ok(json!([]));
        };
        let Ok(entries) = std::fs::read_dir(&dir) else {
            return Ok(json!([]));
        };
        let cutoff = std::time::SystemTime::now()
            .checked_sub(MAX_AGE)
            .unwrap_or(std::time::UNIX_EPOCH);
        let mut files: Vec<(PathBuf, std::time::SystemTime)> = entries
            .filter_map(|e| e.ok())
            .filter_map(|e| {
                let path = e.path();
                let ext = path.extension()?.to_str()?.to_ascii_lowercase();
                if ext != "csv" && ext != "json" {
                    return None;
                }
                let meta = std::fs::metadata(&path).ok()?;
                let modified = meta.modified().ok()?;
                (meta.is_file() && meta.len() < MAX_SIZE && modified >= cutoff)
                    .then_some((path, modified))
            })
            .collect();
        files.sort_by_key(|a| std::cmp::Reverse(a.1));
        let existing: Vec<Item> = vault
            .items()
            .into_iter()
            .filter_map(|(_, i)| i.ok())
            .collect();
        let now = now_ms();
        let mut found = Vec::new();
        for (path, modified) in files {
            if found.len() >= MAX_FOUND {
                break;
            }
            let Some(text) = path.to_str() else { continue };
            let Ok(plan) = Self::plan_import(text, now, &existing) else {
                continue;
            };
            if plan.items.is_empty() {
                continue;
            }
            let modified = modified
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis() as i64)
                .unwrap_or(0);
            found.push(json!({
                "path": text,
                "name": path.file_name().map(|n| n.to_string_lossy()).unwrap_or_default(),
                "source": plan.source,
                "count": plan.items.len(),
                "modified": modified,
            }));
        }
        Ok(Value::Array(found))
    }

    pub fn trash_export(&self, path: String) -> Result<Value> {
        self.open()?;
        let file = PathBuf::from(&path);
        let ext = file
            .extension()
            .and_then(|e| e.to_str())
            .map(str::to_ascii_lowercase)
            .unwrap_or_default();
        let meta = std::fs::symlink_metadata(&file).with_context(|| format!("reading {path}"))?;
        if (ext != "csv" && ext != "json") || !meta.is_file() {
            return Err(coded(
                "not-export",
                "only CSV or JSON export files can be removed",
            ));
        }
        let parsed = Self::plan_import(&path, now_ms(), &[])
            .map_err(|_| coded("not-export", "this file is not a password export"))?;
        if parsed.items.is_empty() {
            return Err(coded("not-export", "this file is not a password export"));
        }
        drop(parsed);
        #[cfg(target_os = "macos")]
        return crate::system::trash(&file)
            .map(|_| json!({}))
            .map_err(|e| coded("other", e));
        #[cfg(not(target_os = "macos"))]
        Err(coded(
            "unsupported",
            "moving files to the trash is not supported here",
        ))
    }

    pub fn import_commit(&self, path: String) -> Result<Value> {
        let (home, mut vault) = self.open()?;
        let now = now_ms();
        let existing: Vec<Item> = vault
            .items()
            .into_iter()
            .filter_map(|(_, i)| i.ok())
            .collect();
        let plan = Self::plan_import(&path, now, &existing)?;
        let count = plan.items.len();
        for item in plan.items {
            vault.add(item, now)?;
        }
        if count > 0 {
            Self::store(&home, &mut vault)?;
            let _ = activity::note(
                &home,
                "you",
                "-",
                &format!("{count} items from {}", plan.source),
                "import",
                None,
            );
            self.emit("changed", json!({ "from": "app" }));
        }
        Ok(json!({ "imported": count, "source": plan.source, "skipped": plan.skipped }))
    }

    #[allow(clippy::too_many_arguments)]
    pub fn export(
        &self,
        path: String,
        format: String,
        passwords: bool,
        notes: bool,
        totp: bool,
        password: String,
    ) -> Result<Value> {
        let password = Zeroizing::new(password);
        let home = self.home()?;
        let doc = self.read_doc(&home)?;
        let sk = home
            .secret_key(doc.vault_id())?
            .ok_or_else(|| coded("no-secret-key", "this device has no secret key"))?;
        let vault = Vault::unlock(doc, &password, &sk, &home.device.device_id)?;
        let items: Vec<Item> = vault
            .items()
            .into_iter()
            .filter_map(|(_, i)| i.ok())
            .collect();
        let opts = io::ExportOptions {
            passwords,
            notes,
            totp,
        };
        let text = match format.as_str() {
            "csv" => io::export_csv(&items, opts),
            "json" => io::export_json(&items, opts),
            _ => return Err(coded("invalid", "format is csv or json")),
        };
        write_private(Path::new(&path), text.as_bytes())?;
        let _ = activity::note(
            &home,
            "you",
            "-",
            &format!("{} items to {}", items.len(), path),
            "export",
            None,
        );
        Ok(json!({ "exported": items.len(), "path": path }))
    }

    pub fn check(&self) -> Result<Value> {
        let (_, vault) = self.open()?;
        let items: Vec<(String, Item)> = vault
            .items()
            .into_iter()
            .filter_map(|(id, i)| i.ok().map(|i| (id, i)))
            .collect();
        let findings = check::check(&items, now_ms());
        let info = |id: &str| {
            items
                .iter()
                .find(|(i, _)| i == id)
                .map(|(_, it)| json!({ "id": id, "title": it.title, "type": it.kind.name(), "subtitle": subtitle(it) }))
                .unwrap_or_else(|| json!({ "id": id, "title": "", "type": "login" }))
        };
        let out: Vec<Value> = findings
            .iter()
            .map(|f| json!({ "problem": f.problem, "detail": f.detail, "items": f.items.iter().map(|i| info(i)).collect::<Vec<_>>() }))
            .collect();
        Ok(json!({ "checked": items.len(), "findings": out }))
    }

    pub fn check_breached(&self) -> Result<Value> {
        let (home, vault) = self.open()?;
        let items: Vec<(String, Item)> = vault
            .items()
            .into_iter()
            .filter_map(|(id, i)| i.ok().map(|i| (id, i)))
            .collect();
        let found = match std::env::var("PRESTO_PWNED_DIR") {
            Ok(dir) if home.store.is_test() => check::breached(&items, |p| {
                Ok(std::fs::read_to_string(Path::new(&dir).join(p)).unwrap_or_default())
            }),
            _ => check::breached(&items, pwned_range_online),
        }
        .map_err(|e| coded("offline", e))?;
        let out: Vec<Value> = found
            .iter()
            .map(|f| {
                json!({ "problem": f.problem, "detail": f.detail, "items": f.items.iter().filter_map(|id| items.iter().find(|(i, _)| i == id)).map(|(id, it)| json!({ "id": id, "title": it.title, "type": it.kind.name(), "subtitle": subtitle(it) })).collect::<Vec<_>>() })
            })
            .collect();
        Ok(json!({ "checked": items.len(), "findings": out, "at": now_ms() }))
    }

    pub fn share_key(&self) -> Result<Value> {
        let (_, vault) = self.open()?;
        let public = presto_core::share::identity(&vault)?.public();
        Ok(json!({
            "key": presto_core::share::encode_public(&public)?,
            "check": presto_core::share::fingerprint(&public)?,
        }))
    }

    pub fn share_inspect(&self, key: String) -> Result<Value> {
        let public = presto_core::share::decode_public(&key)
            .map_err(|e| coded("share-key", e.to_string()))?;
        Ok(json!({ "check": presto_core::share::fingerprint(&public)? }))
    }

    pub fn share_item(
        &self,
        id: String,
        key: String,
        from: String,
        password: String,
        path: String,
    ) -> Result<Value> {
        let password = Zeroizing::new(password);
        let home = self.home()?;
        let doc = self.read_doc(&home)?;
        let sk = home
            .secret_key(doc.vault_id())?
            .ok_or_else(|| coded("no-secret-key", "this device has no secret key"))?;
        let vault = Vault::unlock(doc, &password, &sk, &home.device.device_id)?;
        let item = vault.get(&id)?;
        let public = presto_core::share::decode_public(&key)
            .map_err(|e| coded("share-key", e.to_string()))?;
        let check = presto_core::share::fingerprint(&public)?;
        let me = presto_core::share::identity(&vault)?;
        let from = if from.trim().is_empty() {
            "Presto".to_owned()
        } else {
            from.trim().to_owned()
        };
        let text = presto_core::share::seal_item(&me, &from, &public, &item)?;
        write_private(Path::new(&path), text.as_bytes())?;
        let _ = activity::note(&home, "you", &id, &item.title, "share", Some(&check));
        Ok(json!({ "path": path, "check": check }))
    }

    fn open_share(&self, vault: &Vault, path: &str) -> Result<presto_core::share::Received> {
        let text = Zeroizing::new(
            std::fs::read_to_string(path).with_context(|| format!("reading {path}"))?,
        );
        let me = presto_core::share::identity(vault)?;
        presto_core::share::open_item(&me, &text).map_err(|e| coded("share-file", e.to_string()))
    }

    pub fn receive_preview(&self, path: String) -> Result<Value> {
        let (_, vault) = self.open()?;
        let got = self.open_share(&vault, &path)?;
        let sender = presto_core::share::decode_public(&got.from_key)?;
        Ok(json!({
            "from": got.from,
            "check": presto_core::share::fingerprint(&sender)?,
            "title": got.item.title,
            "type": got.item.kind.name(),
            "subtitle": subtitle(&got.item),
            "sites": got.item.sites(),
        }))
    }

    pub fn receive_commit(&self, path: String) -> Result<Value> {
        let (home, mut vault) = self.open()?;
        let got = self.open_share(&vault, &path)?;
        let mut item = got.item.clone();
        if !item.tags.iter().any(|t| t == "shared") {
            item.tags.push("shared".into());
        }
        let id = vault.add(item, now_ms())?;
        Self::store(&home, &mut vault)?;
        let _ = activity::note(
            &home,
            "you",
            &id,
            &got.item.title,
            "receive",
            Some(&got.from),
        );
        self.emit("changed", json!({ "from": "app" }));
        Ok(json!({ "id": id }))
    }

    pub fn sync_set(&self, folder: String) -> Result<Value> {
        let folder = PathBuf::from(folder);
        std::fs::create_dir_all(&folder)?;
        let folder = std::fs::canonicalize(&folder)?;
        let (mut home, _) = self.open()?;
        home.device.sync = Some(folder);
        home.save_device()?;
        self.sync_now()
    }

    pub fn sync_off(&self) -> Result<Value> {
        let mut home = self.home()?;
        home.device.sync = None;
        home.save_device()?;
        *self.last_sync.lock().unwrap() = None;
        self.status()
    }

    pub fn sync_now(&self) -> Result<Value> {
        let (home, mut vault) = self.open()?;
        let v = self.record_sync(home.sync_now(&mut vault));
        self.emit("changed", json!({ "from": "sync" }));
        Ok(v)
    }

    pub fn ui_set(&self, key: String, value: Value) -> Result<Value> {
        let home = self.home()?;
        let mut prefs = Prefs::load(&home);
        match key.as_str() {
            "sidebarHidden" => {
                prefs.sidebar_hidden = value
                    .as_bool()
                    .ok_or_else(|| coded("invalid", "on or off"))?
            }
            "sidebarWidth" => {
                let w = value
                    .as_u64()
                    .ok_or_else(|| coded("invalid", "a width in points"))?
                    as u32;
                prefs.sidebar_width = w.clamp(crate::prefs::SIDEBAR_MIN, crate::prefs::SIDEBAR_MAX);
            }
            _ => return Err(coded("invalid", "unknown setting")),
        }
        prefs.save(&home)?;
        Ok(json!({ "sidebarHidden": prefs.sidebar_hidden, "sidebarWidth": prefs.sidebar_width }))
    }

    pub fn set_agent_default(&self, access: String) -> Result<Value> {
        let a = Access::parse(&access).ok_or_else(|| coded("invalid", "bad agent access"))?;
        let home = self.home()?;
        let mut prefs = Prefs::load(&home);
        prefs.agent_default = a;
        prefs.save(&home)?;
        self.emit("changed", json!({ "from": "app" }));
        self.status()
    }

    fn store(home: &Home, vault: &mut Vault) -> Result<()> {
        home.save(vault)?;
        if home.device.always_while_locked {
            home.keep_always(vault)?;
        }
        Ok(())
    }

    pub fn set_always_while_locked(&self, on: bool, password: Option<String>) -> Result<Value> {
        let mut home = self.home()?;
        if on {
            let password = Zeroizing::new(password.unwrap_or_default());
            let doc = self.read_doc(&home)?;
            let sk = home
                .secret_key(doc.vault_id())?
                .ok_or_else(|| coded("no-secret-key", "this device has no secret key"))?;
            let vault = Vault::unlock(doc, &password, &sk, &home.device.device_id)?;
            home.device.always_while_locked = true;
            home.save_device()?;
            home.keep_always(&vault)?;
        } else {
            home.device.always_while_locked = false;
            home.save_device()?;
            if let Ok(doc) = home.read_doc() {
                home.forget_always(doc.vault_id())?;
            }
        }
        self.status()
    }

    pub fn agent_allowed(&self, item_id: &str) -> bool {
        let Ok((home, vault)) = self.open() else {
            return self
                .home()
                .ok()
                .and_then(|home| home.always_item(item_id).ok().flatten())
                .is_some();
        };
        let Ok(item) = vault.get(item_id) else {
            return false;
        };
        item.access_for(Prefs::load(&home).agent_default) != Access::Never
    }

    pub fn ask(&self, kind: &str, mut payload: Value, timeout: Duration) -> bool {
        let id = self.next_prompt.fetch_add(1, Ordering::Relaxed);
        let (tx, rx) = mpsc::channel();
        self.prompts.lock().unwrap().insert(id, tx);
        payload["prompt"] = json!(id);
        payload["timeout"] = json!(timeout.as_secs());
        self.emit(kind, payload);
        let answer = rx.recv_timeout(timeout).unwrap_or(false);
        self.prompts.lock().unwrap().remove(&id);
        self.emit("prompt-closed", json!({ "prompt": id }));
        answer
    }

    pub fn prompt_answer(&self, prompt: u64, allow: bool) -> Result<Value> {
        if let Some(tx) = self.prompts.lock().unwrap().remove(&prompt) {
            let _ = tx.send(allow);
        }
        Ok(json!({}))
    }
}

fn pwned_range_online(prefix: &str) -> std::result::Result<String, String> {
    let base = std::env::var("PRESTO_PWNED_URL")
        .unwrap_or_else(|_| "https://api.pwnedpasswords.com/range/".into());
    let mut res = ureq::get(format!("{base}{prefix}"))
        .header("Add-Padding", "true")
        .header("User-Agent", "Presto password manager")
        .call()
        .map_err(|e| format!("leak check failed: {e}"))?;
    res.body_mut()
        .read_to_string()
        .map_err(|e| format!("leak check failed: {e}"))
}

static CLIP_STATE: OnceLock<Arc<AtomicU64>> = OnceLock::new();

fn set_clipboard(value: &str, secret: bool) -> Result<()> {
    if let Some(p) = platform::get() {
        return p.clipboard_set(value, secret);
    }
    desktop_set_clipboard(value, secret)
}

#[cfg(mobile)]
fn desktop_set_clipboard(_value: &str, _secret: bool) -> Result<()> {
    Err(anyhow!("clipboard is not ready"))
}

#[cfg(desktop)]
fn desktop_set_clipboard(value: &str, secret: bool) -> Result<()> {
    let mut cb = arboard::Clipboard::new().map_err(|e| anyhow!("clipboard: {e}"))?;
    #[cfg(target_os = "macos")]
    {
        use arboard::SetExtApple;
        let set = cb.set();
        let set = if secret {
            set.exclude_from_history()
        } else {
            set
        };
        set.text(value).map_err(|e| anyhow!("clipboard: {e}"))?;
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = secret;
        cb.set_text(value).map_err(|e| anyhow!("clipboard: {e}"))?;
    }
    Ok(())
}

fn clear_if_same(value: &str) {
    if let Some(p) = platform::get() {
        p.clipboard_clear_if_unchanged();
        return;
    }
    desktop_clear_if_same(value);
}

#[cfg(mobile)]
fn desktop_clear_if_same(_value: &str) {}

#[cfg(desktop)]
fn desktop_clear_if_same(value: &str) {
    if let Ok(mut cb) = arboard::Clipboard::new()
        && let Ok(now) = cb.get_text()
    {
        let now = Zeroizing::new(now);
        if crypto::ct_eq(now.as_bytes(), value.as_bytes()) {
            let _ = cb.clear();
        }
    }
}
