use anyhow::Result;
use presto_core::Access;
use presto_local::{Home, write_private};
use serde::{Deserialize, Serialize};

const FILE: &str = "desktop.json";
const DAY_MS: u64 = 86_400_000;
pub const SIDEBAR_DEFAULT: u32 = 232;
pub const SIDEBAR_MIN: u32 = 180;
pub const SIDEBAR_MAX: u32 = 360;

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Prefs {
    pub biometric: bool,
    pub biometric_offered: bool,
    pub verify_days: u32,
    pub last_password_at: u64,
    pub agent_default: Access,
    pub sidebar_hidden: bool,
    pub sidebar_width: u32,
}

impl Default for Prefs {
    fn default() -> Self {
        Prefs {
            biometric: false,
            biometric_offered: false,
            verify_days: 30,
            last_password_at: 0,
            agent_default: Access::Unlocked,
            sidebar_hidden: false,
            sidebar_width: SIDEBAR_DEFAULT,
        }
    }
}

impl Prefs {
    pub fn load(home: &Home) -> Prefs {
        std::fs::read_to_string(home.dir.join(FILE))
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, home: &Home) -> Result<()> {
        write_private(
            &home.dir.join(FILE),
            serde_json::to_string_pretty(self)?.as_bytes(),
        )
    }

    pub fn password_due(&self, now: u64) -> bool {
        self.verify_days > 0
            && now.saturating_sub(self.last_password_at) > self.verify_days as u64 * DAY_MS
    }
}
