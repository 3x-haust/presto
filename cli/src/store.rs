use std::path::PathBuf;

use anyhow::{Context, Result};
use zeroize::Zeroizing;

const SERVICE: &str = "Presto";

pub enum Store {
    #[cfg(target_os = "macos")]
    Keychain,
    TestFiles(PathBuf),
}

impl Store {
    pub fn open(home: &std::path::Path) -> Result<Store> {
        if std::env::var("PRESTO_INSECURE_TEST_STORE").as_deref() == Ok("1") {
            let dir = home.join("test-secrets");
            std::fs::create_dir_all(&dir)?;
            return Ok(Store::TestFiles(dir));
        }
        #[cfg(target_os = "macos")]
        {
            Ok(Store::Keychain)
        }
        #[cfg(not(target_os = "macos"))]
        {
            anyhow::bail!("this platform's secure storage is not supported yet")
        }
    }

    pub fn is_test(&self) -> bool {
        matches!(self, Store::TestFiles(_))
    }

    pub fn get(&self, account: &str) -> Result<Option<Zeroizing<Vec<u8>>>> {
        match self {
            #[cfg(target_os = "macos")]
            Store::Keychain => {
                match security_framework::passwords::get_generic_password(SERVICE, account) {
                    Ok(v) => Ok(Some(Zeroizing::new(v))),
                    Err(e) if e.code() == -25300 => Ok(None),
                    Err(e) => Err(anyhow::anyhow!("keychain: {e}")),
                }
            }
            Store::TestFiles(dir) => {
                let p = dir.join(file_name(account));
                match std::fs::read(&p) {
                    Ok(v) => Ok(Some(Zeroizing::new(v))),
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
                    Err(e) => Err(e.into()),
                }
            }
        }
    }

    pub fn set(&self, account: &str, value: &[u8]) -> Result<()> {
        match self {
            #[cfg(target_os = "macos")]
            Store::Keychain => {
                security_framework::passwords::set_generic_password(SERVICE, account, value)
                    .context("keychain")
            }
            Store::TestFiles(dir) => {
                crate::home::write_private(&dir.join(file_name(account)), value)
            }
        }
    }

    pub fn delete(&self, account: &str) -> Result<()> {
        match self {
            #[cfg(target_os = "macos")]
            Store::Keychain => {
                match security_framework::passwords::delete_generic_password(SERVICE, account) {
                    Ok(()) => Ok(()),
                    Err(e) if e.code() == -25300 => Ok(()),
                    Err(e) => Err(anyhow::anyhow!("keychain: {e}")),
                }
            }
            Store::TestFiles(dir) => match std::fs::remove_file(dir.join(file_name(account))) {
                Ok(()) => Ok(()),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
                Err(e) => Err(e.into()),
            },
        }
    }
}

fn file_name(account: &str) -> String {
    account
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect()
}
