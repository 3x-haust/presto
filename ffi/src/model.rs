use crate::service::Service;

#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct ItemSummary {
    pub id: String,
    pub kind: String,
    pub title: String,
    pub username: Option<String>,
    pub sites: Vec<String>,
    pub has_password: bool,
    pub has_totp: bool,
    pub passkeys: u32,
    pub favorite: bool,
    pub sensitive: bool,
    pub updated_at: u64,
}

#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct FillPayload {
    pub item_id: String,
    pub title: String,
    pub username: String,
    pub password: String,
    pub totp: Option<String>,
    pub totp_seconds_left: u32,
}

#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct OneTimeCode {
    pub item_id: String,
    pub code: String,
    pub seconds_left: u32,
    pub period: u32,
}

#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct PasswordIdentity {
    pub item_id: String,
    pub title: String,
    pub user: String,
    pub service: String,
}

#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct PasskeyIdentity {
    pub item_id: String,
    pub title: String,
    pub rp_id: String,
    pub user_name: String,
    pub display_name: String,
    pub credential_id: Vec<u8>,
    pub user_handle: Vec<u8>,
}

#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct Identities {
    pub passwords: Vec<PasswordIdentity>,
    pub one_time_codes: Vec<PasswordIdentity>,
    pub passkeys: Vec<PasskeyIdentity>,
}

#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct PasskeyAssertRequest {
    pub rp_id: String,
    pub caller: crate::Caller,
    pub credential_id: Vec<u8>,
    pub client_data_hash: Vec<u8>,
    pub user_verified: bool,
}

#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct PasskeyAssertion {
    pub item_id: String,
    pub credential_id: Vec<u8>,
    pub authenticator_data: Vec<u8>,
    pub signature: Vec<u8>,
    pub user_handle: Vec<u8>,
    pub user_name: String,
}

#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct PasskeyCreateRequest {
    pub rp_id: String,
    pub caller: crate::Caller,
    pub user_handle: Vec<u8>,
    pub user_name: String,
    pub display_name: String,
    pub exclude: Vec<Vec<u8>>,
    pub item_id: Option<String>,
}

#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct PasskeyRegistration {
    pub item_id: String,
    pub title: String,
    pub credential_id: Vec<u8>,
    pub attestation_object: Vec<u8>,
    pub authenticator_data: Vec<u8>,
    pub public_key_spki: Vec<u8>,
    pub public_key_cose: Vec<u8>,
    pub algorithm: i32,
}

#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct LoginDraft {
    pub service: Service,
    pub title: Option<String>,
    pub username: String,
    pub password: String,
}

#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct Saved {
    pub item_id: String,
    pub title: String,
    pub created: bool,
    pub changed: bool,
}

#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct FieldInput {
    pub label: String,
    pub value: String,
    pub secret: bool,
}

#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct ItemInput {
    pub kind: String,
    pub title: String,
    pub sites: Vec<String>,
    pub fields: Vec<FieldInput>,
    pub totp: Option<String>,
    pub notes: String,
    pub favorite: bool,
    pub tags: Vec<String>,
    pub folder: Option<String>,
}

#[derive(uniffi::Record, Clone, Debug, Default, PartialEq)]
pub struct MergeSummary {
    pub added: u32,
    pub updated: u32,
    pub deleted: u32,
    pub rejected: Vec<String>,
    pub keyring: bool,
}

#[derive(uniffi::Record, Clone, Debug, Default, PartialEq)]
pub struct SyncSummary {
    pub devices: u32,
    pub merged: MergeSummary,
    pub unreadable: Vec<String>,
    pub wrote: bool,
}

impl From<presto_core::MergeReport> for MergeSummary {
    fn from(r: presto_core::MergeReport) -> Self {
        MergeSummary {
            added: r.added as u32,
            updated: r.updated as u32,
            deleted: r.deleted as u32,
            rejected: r.rejected,
            keyring: r.keyring,
        }
    }
}
