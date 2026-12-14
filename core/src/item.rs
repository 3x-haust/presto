use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use zeroize::Zeroize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemType {
    Login,
    Card,
    Identity,
    Note,
    BankAccount,
    NationalId,
    Passport,
    DriverLicense,
    HealthInsurance,
    Wifi,
    ApiCredential,
    SshKey,
    SoftwareLicense,
}

impl ItemType {
    pub const ALL: [ItemType; 13] = [
        ItemType::Login,
        ItemType::Card,
        ItemType::Identity,
        ItemType::Note,
        ItemType::BankAccount,
        ItemType::NationalId,
        ItemType::Passport,
        ItemType::DriverLicense,
        ItemType::HealthInsurance,
        ItemType::Wifi,
        ItemType::ApiCredential,
        ItemType::SshKey,
        ItemType::SoftwareLicense,
    ];

    pub fn name(self) -> &'static str {
        match self {
            ItemType::Login => "login",
            ItemType::Card => "card",
            ItemType::Identity => "identity",
            ItemType::Note => "note",
            ItemType::BankAccount => "bank_account",
            ItemType::NationalId => "national_id",
            ItemType::Passport => "passport",
            ItemType::DriverLicense => "driver_license",
            ItemType::HealthInsurance => "health_insurance",
            ItemType::Wifi => "wifi",
            ItemType::ApiCredential => "api_credential",
            ItemType::SshKey => "ssh_key",
            ItemType::SoftwareLicense => "software_license",
        }
    }

    pub fn parse(text: &str) -> Option<ItemType> {
        let t = text.trim().to_ascii_lowercase().replace(['-', ' '], "_");
        let alias = match t.as_str() {
            "password" | "logins" => "login",
            "credit_card" | "creditcard" => "card",
            "secure_note" | "notes" => "note",
            "bank" => "bank_account",
            "id" | "id_card" | "resident_registration" | "rrn" | "social_security" => "national_id",
            "driver" | "drivers_license" => "driver_license",
            "health" | "medical" => "health_insurance",
            "wireless_router" | "wi_fi" => "wifi",
            "api" | "api_key" => "api_credential",
            "ssh" => "ssh_key",
            "license" => "software_license",
            other => other,
        };
        ItemType::ALL.into_iter().find(|k| k.name() == alias)
    }

    pub fn starting_fields(self) -> &'static [&'static str] {
        match self {
            ItemType::Login => &["username", "password"],
            ItemType::Card => &["name on card", "card number", "expiry", "cvc"],
            ItemType::Identity => &["name", "birth date", "email", "phone", "address"],
            ItemType::Note => &[],
            ItemType::BankAccount => &["bank", "account holder", "account number"],
            ItemType::NationalId => &["name", "resident registration number", "issued on"],
            ItemType::Passport => &[
                "name",
                "passport number",
                "nationality",
                "birth date",
                "issued on",
                "expiry",
            ],
            ItemType::DriverLicense => &["name", "license number", "class", "expiry"],
            ItemType::HealthInsurance => &["name", "member number", "insurer"],
            ItemType::Wifi => &["network name", "password", "security"],
            ItemType::ApiCredential => &["key id", "secret", "host"],
            ItemType::SshKey => &["private key", "public key", "passphrase"],
            ItemType::SoftwareLicense => &["licensed to", "license key", "version"],
        }
    }

    pub fn sensitive(self) -> bool {
        matches!(
            self,
            ItemType::Card
                | ItemType::BankAccount
                | ItemType::NationalId
                | ItemType::Passport
                | ItemType::DriverLicense
                | ItemType::HealthInsurance
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Access {
    Always,
    Unlocked,
    Never,
}

impl Access {
    pub fn parse(text: &str) -> Option<Access> {
        match text
            .trim()
            .to_ascii_lowercase()
            .replace(['-', '_', ' '], "")
            .as_str()
        {
            "always" | "alwaysallow" => Some(Access::Always),
            "unlocked" | "whileunlocked" => Some(Access::Unlocked),
            "never" => Some(Access::Never),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    #[serde(rename = "type")]
    pub kind: ItemType,
    pub title: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub url: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub urls: Vec<String>,
    #[serde(default)]
    pub fields: IndexMap<String, String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub secret: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub totp: Option<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub notes: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub favorite: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folder: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub access: Option<Access>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub history: Vec<PasswordChange>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub passkeys: Vec<crate::passkey::Passkey>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trashed_at: Option<u64>,
    pub created_at: u64,
    pub updated_at: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PasswordChange {
    pub value: String,
    pub until: u64,
}

impl Drop for Item {
    fn drop(&mut self) {
        for v in self.fields.values_mut() {
            v.zeroize();
        }
        if let Some(t) = self.totp.as_mut() {
            t.zeroize();
        }
        for h in self.history.iter_mut() {
            h.value.zeroize();
        }
        for p in self.passkeys.iter_mut() {
            p.key.zeroize();
        }
        self.notes.zeroize();
    }
}

const HISTORY_KEPT: usize = 10;

impl Item {
    pub fn new(kind: ItemType, title: impl Into<String>) -> Item {
        Item {
            kind,
            title: title.into(),
            url: String::new(),
            urls: Vec::new(),
            fields: IndexMap::new(),
            secret: Vec::new(),
            totp: None,
            notes: String::new(),
            favorite: false,
            tags: Vec::new(),
            folder: None,
            access: None,
            history: Vec::new(),
            passkeys: Vec::new(),
            trashed_at: None,
            created_at: 0,
            updated_at: 0,
        }
    }

    pub fn sites(&self) -> Vec<&str> {
        let mut out: Vec<&str> = Vec::new();
        for u in std::iter::once(&self.url).chain(self.urls.iter()) {
            if !u.is_empty() && !out.contains(&u.as_str()) {
                out.push(u);
            }
        }
        out
    }

    pub fn label(&self, name: &str) -> Option<&str> {
        let want = name.trim().to_lowercase();
        self.fields
            .keys()
            .find(|k| k.trim().to_lowercase() == want)
            .map(|k| k.as_str())
    }

    pub fn get(&self, name: &str) -> Option<&str> {
        self.label(name)
            .and_then(|k| self.fields.get(k))
            .map(|v| v.as_str())
    }

    pub fn set(&mut self, name: &str, value: impl Into<String>) {
        let value = value.into();
        let key = self
            .label(name)
            .map(str::to_owned)
            .unwrap_or_else(|| name.trim().to_owned());
        self.fields.insert(key, value);
    }

    pub fn remove(&mut self, name: &str) -> bool {
        if let Some(k) = self.label(name).map(str::to_owned) {
            self.fields.shift_remove(&k);
            self.secret.retain(|s| s.to_lowercase() != k.to_lowercase());
            true
        } else {
            false
        }
    }

    pub fn is_secret(&self, label: &str) -> bool {
        let l = label.trim().to_lowercase();
        if self.secret.iter().any(|s| s.trim().to_lowercase() == l) {
            return true;
        }
        is_password_name(&l) || secret_by_name(&l)
    }

    pub fn password_field(&self) -> Option<&str> {
        self.fields
            .keys()
            .find(|k| is_password_name(k))
            .or_else(|| self.fields.keys().find(|k| self.is_secret(k)))
            .map(|k| k.as_str())
    }

    pub fn user_field(&self) -> Option<&str> {
        self.fields
            .keys()
            .find(|k| is_user_name(k))
            .map(|k| k.as_str())
    }

    pub fn access_for(&self, default: Access) -> Access {
        match self.access {
            Some(a) => a,
            None if self.kind.sensitive() => Access::Never,
            None => default,
        }
    }

    pub fn set_password(&mut self, value: impl Into<String>, now: u64) {
        let value = value.into();
        let label = self
            .password_field()
            .map(str::to_owned)
            .unwrap_or_else(|| "password".to_owned());
        if let Some(old) = self.fields.get(&label)
            && !old.is_empty()
            && *old != value
        {
            self.history.insert(
                0,
                PasswordChange {
                    value: old.clone(),
                    until: now,
                },
            );
            self.history.truncate(HISTORY_KEPT);
        }
        self.fields.insert(label, value);
    }
}

pub fn is_user_name(label: &str) -> bool {
    matches!(
        label.trim().to_lowercase().as_str(),
        "username" | "user name" | "login" | "email" | "e-mail" | "id" | "아이디" | "이메일"
    )
}

pub fn is_password_name(label: &str) -> bool {
    matches!(
        label.trim().to_lowercase().as_str(),
        "password" | "pass word" | "pwd" | "비밀번호"
    )
}

pub fn is_otp_name(label: &str) -> bool {
    matches!(
        label.trim().to_lowercase().as_str(),
        "one-time code"
            | "one time code"
            | "one-time password"
            | "otp"
            | "totp"
            | "2fa"
            | "2fa code"
            | "verification code"
            | "인증 코드"
            | "인증코드"
            | "일회용 코드"
            | "일회용 비밀번호"
    )
}

fn secret_by_name(label: &str) -> bool {
    const WORDS: [&str; 16] = [
        "password",
        "passphrase",
        "secret",
        "pin",
        "cvc",
        "cvv",
        "card number",
        "account number",
        "resident registration number",
        "passport number",
        "license number",
        "license key",
        "private key",
        "member number",
        "token",
        "주민등록번호",
    ];
    WORDS.iter().any(|w| label.contains(w))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn body_shape_matches_the_shared_protocol() {
        let mut item = Item::new(ItemType::Login, "Coupang");
        item.url = "https://wing.coupang.com".into();
        item.set("username", "seller");
        item.set("password", "p@ss 비번");
        item.created_at = 1;
        item.updated_at = 1;
        assert_eq!(
            serde_json::to_string(&item).unwrap(),
            r#"{"type":"login","title":"Coupang","url":"https://wing.coupang.com","fields":{"username":"seller","password":"p@ss 비번"},"createdAt":1,"updatedAt":1}"#
        );
    }

    #[test]
    fn fields_are_matched_ignoring_case() {
        let mut item = Item::new(ItemType::Login, "x");
        item.set("Password", "a");
        item.set("password", "b");
        assert_eq!(item.fields.len(), 1);
        assert_eq!(item.get("PASSWORD"), Some("b"));
    }

    #[test]
    fn sensitive_kinds_default_to_never_for_agents() {
        let id = Item::new(ItemType::NationalId, "주민등록증");
        assert_eq!(id.access_for(Access::Always), Access::Never);
        let login = Item::new(ItemType::Login, "x");
        assert_eq!(login.access_for(Access::Unlocked), Access::Unlocked);
        assert!(id.is_secret("resident registration number"));
    }

    #[test]
    fn password_history_keeps_the_old_value() {
        let mut item = Item::new(ItemType::Login, "x");
        item.set_password("one", 1);
        item.set_password("two", 2);
        item.set_password("two", 3);
        assert_eq!(item.get("password"), Some("two"));
        assert_eq!(item.history.len(), 1);
        assert_eq!(item.history[0].value, "one");
    }
}
