#![forbid(unsafe_code)]

pub mod check;
pub mod crypto;
pub mod error;
pub mod generator;
pub mod hybrid;
pub mod io;
pub mod item;
pub mod keys;
pub mod passkey;
pub mod shamir;
pub mod share;
pub mod site;
pub mod sync;
pub mod totp;
pub mod vault;

pub use error::{Error, Result};
pub use item::{Access, Item, ItemType};
pub use keys::{RecoveryKey, SecretKey};
pub use vault::{Doc, MergeReport, Vault};
