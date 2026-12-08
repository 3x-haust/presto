uniffi::setup_scaffolding!();

mod error;
mod model;
mod service;
mod session;

pub use error::PrestoError;
pub use model::*;
pub use service::{Caller, Service};
pub use session::{Session, VaultDocument, accept_sealed_into, identities_of, sharing_key_of};

use error::Result;
use presto_core::{Item, ItemType, crypto, hybrid, share};
use zeroize::Zeroizing;

pub(crate) fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

#[uniffi::export]
pub fn new_device_id() -> String {
    presto_core::vault::new_device_id()
}

#[uniffi::export]
pub fn secret_key_is_valid(text: String) -> bool {
    let text = Zeroizing::new(text);
    presto_core::SecretKey::parse(&text).is_ok()
}

#[uniffi::export]
pub fn service_name(service: Service) -> String {
    service::describe(&service)
}

#[uniffi::export]
pub fn service_keys(service: Service) -> Vec<String> {
    service::keys(&service)
}

#[uniffi::export]
pub fn asset_links_url(domain: String) -> Option<String> {
    service::asset_links_url(&domain)
}

#[uniffi::export]
pub fn asset_links_allow(json: String, package_name: String, cert_sha256: Vec<String>) -> bool {
    service::asset_links_allow(&json, &package_name, &cert_sha256)
}

#[uniffi::export]
pub fn passkey_rp_allowed(rp_id: String, caller: Caller) -> bool {
    service::rp_allowed(&rp_id, &caller)
}

#[uniffi::export]
pub fn sealed_login(sharing_key: String, draft: LoginDraft) -> Result<String> {
    let public = share::decode_public(&sharing_key)?;
    let item = session::draft_item(&draft)?;
    let sender = hybrid::Identity::generate();
    Ok(share::seal_item(&sender, SEALED_FROM, &public, &item)?)
}

pub(crate) const SEALED_FROM: &str = "Presto autofill";

pub(crate) fn summary(id: &str, item: &Item) -> ItemSummary {
    let username = if item.kind == ItemType::Login {
        item.user_field()
            .and_then(|k| item.fields.get(k))
            .filter(|v| !v.is_empty())
            .cloned()
    } else {
        None
    };
    ItemSummary {
        id: id.to_owned(),
        kind: item.kind.name().to_owned(),
        title: item.title.clone(),
        username,
        sites: item.sites().into_iter().map(str::to_owned).collect(),
        has_password: item
            .password_field()
            .and_then(|k| item.fields.get(k))
            .is_some_and(|v| !v.is_empty()),
        has_totp: item.totp.is_some(),
        passkeys: item.passkeys.len() as u32,
        favorite: item.favorite,
        sensitive: item.kind.sensitive(),
        updated_at: item.updated_at,
    }
}

pub(crate) fn b64(bytes: &[u8]) -> String {
    crypto::b64(bytes)
}

#[cfg(test)]
mod tests;
