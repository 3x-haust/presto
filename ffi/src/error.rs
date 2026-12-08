use presto_core::Error as Core;

#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum PrestoError {
    #[error("wrong password or secret key")]
    WrongSecret,
    #[error("this recovery key does not match the vault")]
    WrongRecovery,
    #[error("the secret key is not valid")]
    InvalidSecretKey,
    #[error("this key no longer opens the vault")]
    KeyOutOfDate,
    #[error("the vault is locked")]
    Locked,
    #[error("could not decrypt: the data was changed or belongs elsewhere")]
    Decrypt,
    #[error("bad vault data: {detail}")]
    Format { detail: String },
    #[error("no item {id}")]
    NoItem { id: String },
    #[error("these are different vaults")]
    OtherVault,
    #[error("this item is not saved for {service}")]
    OtherSite { service: String },
    #[error("this login is saved for https and the page is not secure")]
    Insecure,
    #[error("this app or page may not use passkeys for {rp_id}")]
    RelyingParty { rp_id: String },
    #[error("\"{title}\" already has a passkey for this site")]
    Exists { title: String },
    #[error("{detail}")]
    Invalid { detail: String },
    #[error("file: {detail}")]
    Io { detail: String },
}

impl From<Core> for PrestoError {
    fn from(e: Core) -> Self {
        match e {
            Core::WrongSecret => PrestoError::WrongSecret,
            Core::WrongRecovery | Core::InvalidRecovery => PrestoError::WrongRecovery,
            Core::InvalidSecretKey => PrestoError::InvalidSecretKey,
            Core::Decrypt => PrestoError::Decrypt,
            Core::Format(d) | Core::Crypto(d) => PrestoError::Format { detail: d },
            Core::NoItem(id) => PrestoError::NoItem { id },
            Core::OtherVault => PrestoError::OtherVault,
            Core::Invalid(d) | Core::Import(d) => PrestoError::Invalid { detail: d },
        }
    }
}

impl From<std::io::Error> for PrestoError {
    fn from(e: std::io::Error) -> Self {
        PrestoError::Io {
            detail: e.to_string(),
        }
    }
}

pub type Result<T, E = PrestoError> = std::result::Result<T, E>;
