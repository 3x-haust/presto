pub mod client;
pub mod install;
pub mod peer;
pub mod server;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub const SOCKET: &str = "bridge.sock";
pub const HOST_NAME: &str = "com.presto.bridge";
pub const CHROME_EXTENSION_ID: &str = "nkablbfokegehlppbngonjbphpfncpkp";
pub const FIREFOX_EXTENSION_ID: &str = "presto@presto.dev";

pub fn socket_path(home_dir: &std::path::Path) -> std::path::PathBuf {
    home_dir.join(SOCKET)
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AgentAsk {
    pub agent: String,
    pub item: String,
    pub title: String,
    pub why: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SavePrompt {
    pub url: String,
    pub title: String,
    pub username: String,
    pub update: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PasskeyPrompt {
    pub create: bool,
    pub rp_id: String,
    pub user_name: String,
    pub title: String,
}

pub trait Host: Send + Sync + 'static {
    fn approve_agent(&self, ask: &AgentAsk) -> bool;
    fn ask_save(&self, prompt: &SavePrompt) -> bool;
    fn ask_passkey(&self, _prompt: &PasskeyPrompt) -> bool {
        false
    }
    fn show_unlock(&self);
    fn changed(&self) {}
    fn app(&self, _action: &str, _args: &Value, _agent: Option<&str>) -> Result<Value, Fail> {
        Err(Fail::new("no-app", "the Presto app is not running"))
    }
}

#[derive(Debug)]
pub struct Fail {
    pub code: &'static str,
    pub error: String,
}

impl Fail {
    pub fn new(code: &'static str, error: impl Into<String>) -> Fail {
        Fail {
            code,
            error: error.into(),
        }
    }

    pub fn reply(&self, id: &Value) -> Value {
        json!({ "id": id, "ok": false, "code": self.code, "error": self.error })
    }
}

impl From<anyhow::Error> for Fail {
    fn from(e: anyhow::Error) -> Fail {
        let text = format!("{e:#}");
        let code = if text.contains("locked") {
            "locked"
        } else {
            "bad-request"
        };
        Fail::new(code, text)
    }
}

impl From<presto_core::Error> for Fail {
    fn from(e: presto_core::Error) -> Fail {
        match e {
            presto_core::Error::NoItem(_) => Fail::new("no-item", e.to_string()),
            other => Fail::new("bad-request", other.to_string()),
        }
    }
}

pub fn designation(item: &presto_core::Item, label: &str) -> Option<&'static str> {
    use presto_core::item::{is_otp_name, is_password_name, is_user_name};
    let l = label.trim().to_lowercase();
    if is_user_name(&l) || item.user_field() == Some(label) {
        return Some(if l.contains("mail") || l == "이메일" {
            "email"
        } else {
            "username"
        });
    }
    if is_password_name(&l)
        || (item.kind == presto_core::ItemType::Login && item.password_field() == Some(label))
    {
        return Some("password");
    }
    if is_otp_name(&l) {
        return Some("one-time-code");
    }
    Some(match l.as_str() {
        "name on card" | "cardholder" | "cardholder name" => "cc-name",
        "card number" | "number" if item.kind == presto_core::ItemType::Card => "cc-number",
        "expiry" | "expiration" | "expiry date" if item.kind == presto_core::ItemType::Card => {
            "cc-exp"
        }
        "cvc" | "cvv" | "security code" => "cc-csc",
        "name" | "full name" => "name",
        "email" => "email",
        "phone" | "phone number" | "mobile" => "tel",
        "address" | "street address" => "street-address",
        "postal code" | "zip" | "zip code" => "postal-code",
        "birth date" | "birthday" | "date of birth" => "bday",
        "resident registration number" | "주민등록번호" => "kr-rrn",
        _ => return None,
    })
}

pub fn fill_payload(item: &presto_core::Item, now_secs: u64) -> Value {
    let mut designations = serde_json::Map::new();
    for label in item.fields.keys() {
        if let Some(d) = designation(item, label) {
            designations.insert(label.clone(), json!(d));
        }
    }
    let totp = item
        .totp
        .as_deref()
        .and_then(|t| presto_core::totp::Totp::parse(t).ok())
        .map(|t| t.code_at(now_secs));
    json!({ "fields": item.fields, "designations": designations, "totp": totp })
}
