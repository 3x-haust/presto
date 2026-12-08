use anyhow::Result;
use presto_core::crypto;
use serde::{Deserialize, Serialize};

use crate::home::{Home, now_ms, write_private};

const KEPT: usize = 500;
const LOG_KEY: &str = "activity-key";

#[derive(Clone, Serialize, Deserialize)]
pub struct Entry {
    pub at: u64,
    pub item: String,
    pub title: String,
    pub action: String,
    pub by: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
}

fn key(home: &Home) -> Result<[u8; 32]> {
    if let Some(raw) = home.store.get(LOG_KEY)?
        && let Ok(k) = <[u8; 32]>::try_from(raw.as_slice())
    {
        return Ok(k);
    }
    let k = crypto::random::<32>();
    home.store.set(LOG_KEY, &k)?;
    Ok(k)
}

fn path(home: &Home) -> std::path::PathBuf {
    home.dir.join("activity.log")
}

pub fn read(home: &Home) -> Result<Vec<Entry>> {
    let Ok(text) = std::fs::read_to_string(path(home)) else {
        return Ok(Vec::new());
    };
    let k = key(home)?;
    let mut out = Vec::new();
    for line in text.lines().filter(|l| !l.is_empty()) {
        if let Ok(plain) = crypto::open(&k, line, "presto-activity")
            && let Ok(e) = serde_json::from_slice::<Entry>(&plain)
        {
            out.push(e);
        }
    }
    Ok(out)
}

pub fn note(
    home: &Home,
    by: &str,
    item: &str,
    title: &str,
    action: &str,
    why: Option<&str>,
) -> Result<()> {
    let mut all = read(home)?;
    all.push(Entry {
        at: now_ms(),
        item: item.to_owned(),
        title: title.to_owned(),
        action: action.to_owned(),
        by: by.to_owned(),
        why: why.map(str::to_owned),
    });
    let start = all.len().saturating_sub(KEPT);
    let k = key(home)?;
    let mut text = String::new();
    for e in &all[start..] {
        text.push_str(&crypto::seal(
            &k,
            &serde_json::to_vec(e)?,
            "presto-activity",
        ));
        text.push('\n');
    }
    write_private(&path(home), text.as_bytes())
}
