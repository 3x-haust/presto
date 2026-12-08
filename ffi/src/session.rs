use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use presto_core::item::PasswordChange;
use presto_core::site;
use presto_core::totp::Totp;
use presto_core::{Doc, Item, ItemType, RecoveryKey, SecretKey, Vault, passkey, share, sync};
use zeroize::{Zeroize, Zeroizing};

use crate::error::{PrestoError, Result};
use crate::model::*;
use crate::service::{self, Match, Service};
use crate::{now_ms, summary};

#[derive(uniffi::Object)]
pub struct VaultDocument {
    doc: Doc,
}

#[uniffi::export]
impl VaultDocument {
    #[uniffi::constructor]
    pub fn from_bytes(bytes: Vec<u8>) -> Result<Arc<Self>> {
        let text = std::str::from_utf8(&bytes).map_err(|_| PrestoError::Format {
            detail: "the vault file is not text".into(),
        })?;
        Ok(Arc::new(VaultDocument {
            doc: Doc::from_json(text)?,
        }))
    }

    #[uniffi::constructor]
    pub fn open(path: String) -> Result<Arc<Self>> {
        let text = std::fs::read_to_string(&path)?;
        Ok(Arc::new(VaultDocument {
            doc: Doc::from_json(&text)?,
        }))
    }

    #[uniffi::constructor]
    pub fn from_sync_folder(root: String, vault_id: Option<String>) -> Result<Arc<Self>> {
        let root = PathBuf::from(root);
        let id = match vault_id {
            Some(id) => id,
            None => match sync::vaults_in(&root).as_slice() {
                [one] => one.clone(),
                [] => {
                    return Err(PrestoError::Invalid {
                        detail: "no Presto vault in this folder".into(),
                    });
                }
                _ => {
                    return Err(PrestoError::Invalid {
                        detail: "this folder holds several vaults; pick one".into(),
                    });
                }
            },
        };
        Ok(Arc::new(VaultDocument {
            doc: sync::first_doc(&root, &id)?,
        }))
    }

    pub fn vault_id(&self) -> String {
        self.doc.vault_id().to_owned()
    }

    pub fn item_count(&self) -> u32 {
        self.doc.live_ids().count() as u32
    }

    pub fn unlock(
        &self,
        password: String,
        secret_key: String,
        device_id: String,
    ) -> Result<Arc<Session>> {
        let password = Zeroizing::new(password);
        let secret_key = Zeroizing::new(secret_key);
        let sk = SecretKey::parse(&secret_key)?;
        let v = Vault::unlock(self.doc.clone(), &password, &sk, &device_id)?;
        Ok(Session::new(v))
    }

    pub fn unlock_with_key(&self, key: Vec<u8>, device_id: String) -> Result<Arc<Session>> {
        let mut key = key;
        let arr: Option<[u8; 32]> = key.as_slice().try_into().ok();
        key.zeroize();
        let Some(arr) = arr else {
            return Err(PrestoError::KeyOutOfDate);
        };
        let vk = Zeroizing::new(arr);
        match Vault::with_key(self.doc.clone(), vk, &device_id) {
            Ok(v) => Ok(Session::new(v)),
            Err(presto_core::Error::Decrypt) => Err(PrestoError::KeyOutOfDate),
            Err(e) => Err(e.into()),
        }
    }

    pub fn recover(&self, words: String, device_id: String) -> Result<Arc<Session>> {
        let words = Zeroizing::new(words);
        let rk = RecoveryKey::parse(&words)?;
        Ok(Session::new(Vault::recover(
            self.doc.clone(),
            &rk,
            &device_id,
        )?))
    }
}

#[derive(uniffi::Object)]
pub struct Session {
    vault: Mutex<Option<Vault>>,
}

impl Session {
    fn new(v: Vault) -> Arc<Session> {
        Arc::new(Session {
            vault: Mutex::new(Some(v)),
        })
    }

    fn with<R>(&self, f: impl FnOnce(&Vault) -> Result<R>) -> Result<R> {
        let guard = self.vault.lock().unwrap_or_else(|p| p.into_inner());
        match guard.as_ref() {
            Some(v) => f(v),
            None => Err(PrestoError::Locked),
        }
    }

    fn with_mut<R>(&self, f: impl FnOnce(&mut Vault) -> Result<R>) -> Result<R> {
        let mut guard = self.vault.lock().unwrap_or_else(|p| p.into_inner());
        match guard.as_mut() {
            Some(v) => f(v),
            None => Err(PrestoError::Locked),
        }
    }
}

fn live(v: &Vault) -> impl Iterator<Item = (String, Item)> {
    v.items()
        .into_iter()
        .filter_map(|(id, it)| it.ok().map(|i| (id, i)))
}

fn is_login_like(item: &Item) -> bool {
    item.kind == ItemType::Login || site::is_login(item)
}

fn field(item: &Item, label: Option<&str>) -> String {
    label
        .and_then(|k| item.fields.get(k))
        .cloned()
        .unwrap_or_default()
}

fn user_of(item: &Item) -> String {
    field(item, item.user_field())
}

fn check_match(item: &Item, service: &Service) -> Result<()> {
    match service::matches(item, service) {
        Match::Yes => Ok(()),
        Match::Insecure => Err(PrestoError::Insecure),
        Match::No => Err(PrestoError::OtherSite {
            service: service::describe(service),
        }),
    }
}

fn code_at(item: &Item, now_secs: u64) -> Option<(String, u32, u32)> {
    let t = Totp::parse(item.totp.as_deref()?).ok()?;
    Some((
        t.code_at(now_secs),
        t.seconds_left(now_secs) as u32,
        t.period as u32,
    ))
}

fn search_hit(item: &Item, q: &str) -> bool {
    let q = q.trim().to_lowercase();
    q.is_empty()
        || item.title.to_lowercase().contains(&q)
        || item.sites().iter().any(|s| s.to_lowercase().contains(&q))
        || item.tags.iter().any(|t| t.to_lowercase().contains(&q))
        || (item.kind == ItemType::Login && user_of(item).to_lowercase().contains(&q))
}

fn sort_summaries(list: &mut [ItemSummary]) {
    list.sort_by(|a, b| {
        b.favorite
            .cmp(&a.favorite)
            .then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase()))
            .then_with(|| a.id.cmp(&b.id))
    });
}

pub(crate) fn draft_item(d: &LoginDraft) -> Result<Item> {
    let site = service::site_to_remember(&d.service).ok_or_else(|| PrestoError::Invalid {
        detail: "a login needs a site or an app".into(),
    })?;
    if d.password.is_empty() {
        return Err(PrestoError::Invalid {
            detail: "there is no password to save".into(),
        });
    }
    let title = d
        .title
        .clone()
        .map(|t| t.trim().to_owned())
        .filter(|t| !t.is_empty())
        .unwrap_or_else(|| {
            let name = service::describe(&d.service);
            if name.is_empty() { site.clone() } else { name }
        });
    let mut item = Item::new(ItemType::Login, title);
    item.url = site;
    if !d.username.is_empty() {
        item.set("username", d.username.as_str());
    }
    item.set("password", d.password.as_str());
    Ok(item)
}

fn service_of(item: &Item) -> Service {
    let first = item.url.trim();
    if service::is_app_site(first) {
        Service {
            web: None,
            app: Some(first[service::APP_SCHEME.len()..].to_owned()),
            verified_web: Vec::new(),
        }
    } else {
        Service {
            web: Some(first.to_owned()),
            app: None,
            verified_web: Vec::new(),
        }
    }
}

fn find_login_in(v: &Vault, service: &Service, username: &str) -> Option<(String, Item)> {
    live(v).find(|(_, item)| {
        item.kind == ItemType::Login
            && service::matches(item, service) == Match::Yes
            && user_of(item) == username
    })
}

fn save_draft(v: &mut Vault, new: Item, service: &Service, now: u64) -> Result<Saved> {
    let username = user_of(&new);
    let password = Zeroizing::new(field(&new, new.password_field()));
    match find_login_in(v, service, &username) {
        Some((id, mut item)) => {
            let same = field(&item, item.password_field()) == *password;
            let title = item.title.clone();
            if !same {
                item.set_password(password.as_str(), now);
                v.update(&id, item, now)?;
            }
            Ok(Saved {
                item_id: id,
                title,
                created: false,
                changed: !same,
            })
        }
        None => {
            let title = new.title.clone();
            let id = v.add(new, now)?;
            Ok(Saved {
                item_id: id,
                title,
                created: true,
                changed: true,
            })
        }
    }
}

fn apply_input(item: &mut Item, input: &ItemInput, now: u64) -> Result<()> {
    let title = input.title.trim();
    if title.is_empty() {
        return Err(PrestoError::Invalid {
            detail: "item name is required".into(),
        });
    }
    if let Some(t) = input.totp.as_deref().filter(|t| !t.trim().is_empty()) {
        Totp::parse(t)?;
    }
    item.title = title.to_owned();
    let mut sites: Vec<String> = Vec::new();
    for s in &input.sites {
        let s = s.trim();
        if !s.is_empty() && !sites.iter().any(|x| x == s) {
            sites.push(s.to_owned());
        }
    }
    item.url = sites.first().cloned().unwrap_or_default();
    item.urls = sites.into_iter().skip(1).collect();
    let old_pw = item
        .password_field()
        .and_then(|k| item.fields.get(k))
        .cloned()
        .map(Zeroizing::new);
    let mut fields = indexmap_new();
    let mut secret = Vec::new();
    let mut new_pw: Option<(String, Zeroizing<String>)> = None;
    for f in &input.fields {
        let label = f.label.trim();
        if label.is_empty() {
            continue;
        }
        if new_pw.is_none() && presto_core::item::is_password_name(label) {
            new_pw = Some((label.to_owned(), Zeroizing::new(f.value.clone())));
        }
        fields.insert(label.to_owned(), f.value.clone());
        if f.secret && !item_secret_by_default(label) {
            secret.push(label.to_owned());
        }
    }
    for v in item.fields.values_mut() {
        v.zeroize();
    }
    item.fields = fields;
    item.secret = secret;
    if let (Some(old), Some((_, new))) = (old_pw, new_pw)
        && !old.is_empty()
        && *old != *new
    {
        item.history.insert(
            0,
            PasswordChange {
                value: old.to_string(),
                until: now,
            },
        );
        item.history.truncate(10);
    }
    item.totp = input
        .totp
        .as_deref()
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(str::to_owned);
    item.notes = input.notes.clone();
    item.favorite = input.favorite;
    item.tags = input.tags.clone();
    item.folder = input
        .folder
        .as_deref()
        .map(str::trim)
        .filter(|f| !f.is_empty())
        .map(str::to_owned);
    Ok(())
}

fn indexmap_new() -> indexmap::IndexMap<String, String> {
    indexmap::IndexMap::new()
}

fn item_secret_by_default(label: &str) -> bool {
    Item::new(ItemType::Note, "x").is_secret(label)
}

fn private_write(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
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
        let mut f = opts.open(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
    }
    std::fs::rename(&tmp, path)
}

fn rp_check(rp_id: &str, caller: &crate::Caller) -> Result<String> {
    let rp = rp_id.trim().to_lowercase();
    if !service::rp_allowed(&rp, caller) {
        return Err(PrestoError::RelyingParty { rp_id: rp });
    }
    Ok(rp)
}

#[uniffi::export]
impl Session {
    pub fn vault_id(&self) -> Result<String> {
        self.with(|v| Ok(v.vault_id().to_owned()))
    }

    pub fn vault_key(&self) -> Result<Vec<u8>> {
        self.with(|v| Ok(v.key().to_vec()))
    }

    pub fn lock(&self) {
        let mut guard = self.vault.lock().unwrap_or_else(|p| p.into_inner());
        *guard = None;
    }

    pub fn is_locked(&self) -> bool {
        self.vault
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .is_none()
    }

    pub fn items(&self) -> Result<Vec<ItemSummary>> {
        self.search(String::new())
    }

    pub fn search(&self, query: String) -> Result<Vec<ItemSummary>> {
        self.with(|v| {
            let mut out: Vec<ItemSummary> = live(v)
                .filter(|(_, i)| search_hit(i, &query))
                .map(|(id, i)| summary(&id, &i))
                .collect();
            sort_summaries(&mut out);
            Ok(out)
        })
    }

    pub fn logins_for(&self, service: Service) -> Result<Vec<ItemSummary>> {
        self.with(|v| {
            let mut out: Vec<ItemSummary> = live(v)
                .filter(|(_, i)| is_login_like(i) && service::matches(i, &service) == Match::Yes)
                .map(|(id, i)| summary(&id, &i))
                .collect();
            sort_summaries(&mut out);
            Ok(out)
        })
    }

    pub fn codes_for(&self, service: Service) -> Result<Vec<ItemSummary>> {
        Ok(self
            .logins_for(service)?
            .into_iter()
            .filter(|s| s.has_totp)
            .collect())
    }

    pub fn fill(&self, item_id: String, service: Service) -> Result<FillPayload> {
        self.fill_at(&item_id, &service, now_ms() / 1000)
    }

    pub fn one_time_code(&self, item_id: String, service: Service) -> Result<OneTimeCode> {
        self.with(|v| {
            let item = v.get(&item_id)?;
            check_match(&item, &service)?;
            let (code, left, period) =
                code_at(&item, now_ms() / 1000).ok_or_else(|| PrestoError::Invalid {
                    detail: "this item has no 2FA code".into(),
                })?;
            Ok(OneTimeCode {
                item_id: item_id.clone(),
                code,
                seconds_left: left,
                period,
            })
        })
    }

    pub fn remember_site(&self, item_id: String, service: Service) -> Result<()> {
        let site = service::site_to_remember(&service).ok_or_else(|| PrestoError::Invalid {
            detail: "nothing to remember for this service".into(),
        })?;
        self.with_mut(|v| {
            let mut item = v.get(&item_id)?;
            if service::matches(&item, &service) == Match::Yes {
                return Ok(());
            }
            if item.url.trim().is_empty() {
                item.url = site;
            } else {
                item.urls.push(site);
            }
            v.update(&item_id, item, now_ms())?;
            Ok(())
        })
    }

    pub fn identities(&self) -> Result<Identities> {
        self.with(|v| {
            let mut out = Identities {
                passwords: Vec::new(),
                one_time_codes: Vec::new(),
                passkeys: Vec::new(),
            };
            for (id, item) in live(v) {
                if !is_login_like(&item) {
                    continue;
                }
                let user = user_of(&item);
                let has_pw = !field(&item, item.password_field()).is_empty();
                let mut services: Vec<String> = Vec::new();
                for s in item.sites() {
                    let svc = if service::is_app_site(s) {
                        Some(s.trim().to_lowercase())
                    } else {
                        service::domain_of(s)
                    };
                    if let Some(svc) = svc
                        && !services.contains(&svc)
                    {
                        services.push(svc);
                    }
                }
                for svc in &services {
                    let ident = PasswordIdentity {
                        item_id: id.clone(),
                        title: item.title.clone(),
                        user: user.clone(),
                        service: svc.clone(),
                    };
                    if item.totp.is_some() {
                        out.one_time_codes.push(ident.clone());
                    }
                    if has_pw {
                        out.passwords.push(ident);
                    }
                }
                for p in &item.passkeys {
                    out.passkeys.push(PasskeyIdentity {
                        item_id: id.clone(),
                        title: item.title.clone(),
                        rp_id: p.rp_id.clone(),
                        user_name: p.user_name.clone(),
                        display_name: p.display_name.clone(),
                        credential_id: presto_core::crypto::unb64(&p.credential_id)
                            .unwrap_or_default(),
                        user_handle: presto_core::crypto::unb64(&p.user_handle).unwrap_or_default(),
                    });
                }
            }
            Ok(out)
        })
    }

    pub fn passkeys_for(
        &self,
        rp_id: String,
        caller: crate::Caller,
        allow: Vec<Vec<u8>>,
    ) -> Result<Vec<PasskeyIdentity>> {
        let rp = rp_check(&rp_id, &caller)?;
        let allow: Vec<String> = allow.iter().map(|a| crate::b64(a)).collect();
        Ok(self
            .identities()?
            .passkeys
            .into_iter()
            .filter(|p| p.rp_id == rp)
            .filter(|p| allow.is_empty() || allow.contains(&crate::b64(&p.credential_id)))
            .collect())
    }

    pub fn passkey_assert(&self, request: PasskeyAssertRequest) -> Result<PasskeyAssertion> {
        let rp = rp_check(&request.rp_id, &request.caller)?;
        let want = crate::b64(&request.credential_id);
        self.with(|v| {
            for (id, item) in live(v) {
                if let Some(p) = item
                    .passkeys
                    .iter()
                    .find(|p| p.credential_id == want && p.rp_id == rp)
                {
                    let a = passkey::assert(p, &request.client_data_hash, request.user_verified)?;
                    return Ok(PasskeyAssertion {
                        item_id: id,
                        credential_id: a.credential_id,
                        authenticator_data: a.authenticator_data,
                        signature: a.signature,
                        user_handle: a.user_handle,
                        user_name: p.user_name.clone(),
                    });
                }
            }
            Err(PrestoError::NoItem { id: want.clone() })
        })
    }

    pub fn passkey_create(&self, request: PasskeyCreateRequest) -> Result<PasskeyRegistration> {
        let rp = rp_check(&request.rp_id, &request.caller)?;
        let exclude: Vec<String> = request.exclude.iter().map(|e| crate::b64(e)).collect();
        let rp_url = format!("https://{rp}/");
        self.with_mut(|v| {
            let mut target: Option<(String, Item)> = None;
            for (id, item) in live(v) {
                if item
                    .passkeys
                    .iter()
                    .any(|p| p.rp_id == rp && exclude.contains(&p.credential_id))
                {
                    return Err(PrestoError::Exists {
                        title: item.title.clone(),
                    });
                }
                let chosen = request.item_id.as_deref() == Some(id.as_str());
                let fits = request.item_id.is_none()
                    && item.kind == ItemType::Login
                    && site::fills_on(&item, &rp_url) == site::Fill::Ok
                    && !item.sites().is_empty()
                    && {
                        let u = user_of(&item);
                        u.is_empty() || u == request.user_name
                    };
                if target.is_none() && (chosen || fits) {
                    target = Some((id, item));
                }
            }
            if let Some(want) = request.item_id.as_deref()
                && target.is_none()
            {
                return Err(PrestoError::NoItem {
                    id: want.to_owned(),
                });
            }
            let now = now_ms();
            let reg = passkey::create(
                &rp,
                &request.user_handle,
                &request.user_name,
                &request.display_name,
                now,
            )?;
            let (id, title) = match target {
                Some((id, mut item)) => {
                    if item.user_field().is_none() && !request.user_name.is_empty() {
                        item.set("username", request.user_name.as_str());
                    }
                    if service::matches(
                        &item,
                        &Service {
                            web: Some(rp_url.clone()),
                            app: None,
                            verified_web: Vec::new(),
                        },
                    ) != Match::Yes
                    {
                        item.urls.push(format!("https://{rp}"));
                    }
                    item.passkeys.push(reg.passkey.clone());
                    let title = item.title.clone();
                    v.update(&id, item, now)?;
                    (id, title)
                }
                None => {
                    let title = site::registrable(&rp_url).unwrap_or_else(|| rp.clone());
                    let mut item = Item::new(ItemType::Login, title.clone());
                    item.url = format!("https://{rp}");
                    if !request.user_name.is_empty() {
                        item.set("username", request.user_name.as_str());
                    }
                    item.passkeys.push(reg.passkey.clone());
                    (v.add(item, now)?, title)
                }
            };
            Ok(PasskeyRegistration {
                item_id: id,
                title,
                credential_id: reg.credential_id.clone(),
                attestation_object: reg.attestation_object.clone(),
                authenticator_data: reg.authenticator_data.clone(),
                public_key_spki: reg.public_key_spki.clone(),
                public_key_cose: reg.public_key_cose.clone(),
                algorithm: -7,
            })
        })
    }

    pub fn find_login(&self, service: Service, username: String) -> Result<Option<ItemSummary>> {
        self.with(|v| Ok(find_login_in(v, &service, &username).map(|(id, i)| summary(&id, &i))))
    }

    pub fn save_login(&self, draft: LoginDraft) -> Result<Saved> {
        let item = draft_item(&draft)?;
        self.with_mut(|v| save_draft(v, item, &draft.service, now_ms()))
    }

    pub fn add_item(&self, input: ItemInput) -> Result<String> {
        let kind = ItemType::parse(&input.kind).ok_or_else(|| PrestoError::Invalid {
            detail: format!("unknown item type {}", input.kind),
        })?;
        let now = now_ms();
        let mut item = Item::new(kind, input.title.clone());
        apply_input(&mut item, &input, now)?;
        self.with_mut(|v| Ok(v.add(item, now)?))
    }

    pub fn update_item(&self, item_id: String, input: ItemInput) -> Result<()> {
        let now = now_ms();
        self.with_mut(|v| {
            let mut item = v.get(&item_id)?;
            if let Some(kind) = ItemType::parse(&input.kind) {
                item.kind = kind;
            }
            apply_input(&mut item, &input, now)?;
            v.update(&item_id, item, now)?;
            Ok(())
        })
    }

    pub fn delete_item(&self, item_id: String) -> Result<()> {
        self.with_mut(|v| Ok(v.delete(&item_id, now_ms())?))
    }

    pub fn sharing_key(&self) -> Result<String> {
        self.with(|v| Ok(share::encode_public(&share::identity(v)?.public())?))
    }

    pub fn accept_sealed(&self, text: String) -> Result<Saved> {
        self.with_mut(|v| {
            let me = share::identity(v)?;
            let got = share::open_item(&me, &text)?;
            if got.from != crate::SEALED_FROM || got.item.kind != ItemType::Login {
                return Err(PrestoError::Invalid {
                    detail: "this is not a login saved by Presto autofill".into(),
                });
            }
            let item = got.item.clone();
            let service = service_of(&item);
            save_draft(v, item, &service, now_ms())
        })
    }

    pub fn merge_bytes(&self, bytes: Vec<u8>) -> Result<MergeSummary> {
        let other = VaultDocument::from_bytes(bytes)?;
        self.with_mut(|v| Ok(v.merge(&other.doc)?.into()))
    }

    pub fn document_bytes(&self) -> Result<Vec<u8>> {
        self.with(|v| Ok(v.doc().to_json().into_bytes()))
    }

    pub fn device_id(&self) -> Result<String> {
        self.with(|v| Ok(v.device().to_owned()))
    }

    pub fn sync_file_name(&self) -> Result<String> {
        self.with(|v| Ok(format!("{}.presto", v.device())))
    }

    pub fn sync_dir(&self) -> Result<String> {
        self.with(|v| Ok(format!("{}/{}", sync::DIR, v.vault_id())))
    }

    pub fn save_to(&self, path: String) -> Result<MergeSummary> {
        let path = PathBuf::from(path);
        let lock_path = path.with_extension("presto.lock");
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let lock = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&lock_path)?;
        lock.lock()?;
        self.with_mut(|v| {
            let report = match std::fs::read_to_string(&path) {
                Ok(text) => v.merge(&Doc::from_json(&text)?)?,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Default::default(),
                Err(e) => return Err(e.into()),
            };
            private_write(&path, v.doc().to_json().as_bytes())?;
            Ok(report.into())
        })
    }

    pub fn sync_folder(&self, root: String) -> Result<SyncSummary> {
        let root = PathBuf::from(root);
        self.with_mut(|v| {
            let report = sync::pull(v, &root);
            let wrote = sync::push(v, &root, private_write)?;
            Ok(SyncSummary {
                devices: report.devices as u32,
                merged: report.merged.into(),
                unreadable: report.unreadable,
                wrote,
            })
        })
    }
}

impl Session {
    pub(crate) fn fill_at(
        &self,
        item_id: &str,
        service: &Service,
        now_secs: u64,
    ) -> Result<FillPayload> {
        self.with(|v| {
            let item = v.get(item_id)?;
            check_match(&item, service)?;
            let code = code_at(&item, now_secs);
            Ok(FillPayload {
                item_id: item_id.to_owned(),
                title: item.title.clone(),
                username: user_of(&item),
                password: field(&item, item.password_field()),
                totp: code.as_ref().map(|c| c.0.clone()),
                totp_seconds_left: code.map(|c| c.1).unwrap_or(0),
            })
        })
    }
}

#[cfg(test)]
impl VaultDocument {
    pub(crate) fn doc_for_tests(&self) -> Doc {
        self.doc.clone()
    }
}
