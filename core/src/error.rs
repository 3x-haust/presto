#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("wrong password or secret key")]
    WrongSecret,
    #[error("this recovery key does not match the vault")]
    WrongRecovery,
    #[error("recovery key is invalid")]
    InvalidRecovery,
    #[error("secret key is invalid")]
    InvalidSecretKey,
    #[error("could not decrypt: the data was changed or belongs elsewhere")]
    Decrypt,
    #[error("bad vault data: {0}")]
    Format(String),
    #[error("crypto: {0}")]
    Crypto(String),
    #[error("no item {0}")]
    NoItem(String),
    #[error("these vaults are different vaults")]
    OtherVault,
    #[error("{0}")]
    Invalid(String),
    #[error("import: {0}")]
    Import(String),
}

pub type Result<T, E = Error> = std::result::Result<T, E>;

impl From<serde_json::Error> for Error {
    fn from(e: serde_json::Error) -> Self {
        Error::Format(e.to_string())
    }
}
