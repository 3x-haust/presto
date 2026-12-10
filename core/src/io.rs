use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use crate::error::{Error, Result};
use crate::item::{Item, ItemType};
use crate::site;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Skip {
    pub row: usize,
    pub title: String,
    pub reason: String,
}

pub struct Imported {
    pub source: &'static str,
    pub items: Vec<Item>,
    pub skipped: Vec<Skip>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Col {
    Title,
    Url,
    User,
    Password,
    Totp,
    Notes,
    Folder,
    Favorite,
    Tags,
    Kind,
    Fields,
    Secret,
    Urls,
    Ignore,
    Extra,
}

fn key(h: &str) -> String {
    h.trim()
        .trim_start_matches('\u{feff}')
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect()
}

fn col(h: &str) -> Col {
    match key(h).as_str() {
        "name" | "title" | "account" | "itemname" => Col::Title,
        "url" | "loginuri" | "website" | "uri" | "loginurl" | "hostname" | "origin" | "site" => {
            Col::Url
        }
        "urls" => Col::Urls,
        "username" | "loginusername" | "user" | "login" | "email" | "loginname" | "username1" => {
            Col::User
        }
        "password" | "loginpassword" => Col::Password,
        "otpauth" | "totp" | "logintotp" | "otp" | "onetimepassword" | "otpsecret" | "otpurl"
        | "2fa" => Col::Totp,
        "notes" | "note" | "extra" | "comments" | "comment" => Col::Notes,
        "folder" | "grouping" | "group" | "vault" | "category" => Col::Folder,
        "favorite" | "fav" | "favourite" => Col::Favorite,
        "tags" => Col::Tags,
        "type" => Col::Kind,
        "fields" => Col::Fields,
        "secret" => Col::Secret,
        "createtime"
        | "modifytime"
        | "guid"
        | "timecreated"
        | "timelastused"
        | "timepasswordchanged"
        | "httprealm"
        | "formactionorigin"
        | "reprompt"
        | "archived"
        | "lastused"
        | "id" => Col::Ignore,
        _ => Col::Extra,
    }
}

fn source_of(headers: &[String]) -> &'static str {
    let k: Vec<String> = headers.iter().map(|h| key(h)).collect();
    let has = |x: &str| k.iter().any(|h| h == x);
    if has("fields") && has("secret") && has("type") {
        "Presto"
    } else if has("loginuri") {
        "Bitwarden"
    } else if has("httprealm") || has("formactionorigin") {
        "Firefox"
    } else if has("grouping") && has("extra") {
        "LastPass"
    } else if has("username2") || has("otpsecret") {
        "Dashlane"
    } else if has("createtime") && has("vault") {
        "Proton Pass"
    } else if has("cardholdername") || has("fullname") {
        "NordPass"
    } else if has("otpauth") && has("archived") {
        "1Password"
    } else if has("otpauth") {
        "Apple Passwords"
    } else if k.len() == 5 && has("name") && has("note") {
        "Chrome"
    } else {
        "CSV"
    }
}

fn truthy(v: &str) -> bool {
    matches!(
        v.trim().to_lowercase().as_str(),
        "1" | "true" | "yes" | "y" | "on"
    )
}

fn host_title(url: &str) -> String {
    url::Url::parse(
        if url.contains("://") {
            url.to_owned()
        } else {
            format!("https://{url}")
        }
        .as_str(),
    )
    .ok()
    .and_then(|u| {
        u.host_str()
            .map(|h| h.trim_start_matches("www.").to_owned())
    })
    .unwrap_or_default()
}

pub fn import_csv(text: &str, now: u64) -> Result<Imported> {
    let mut reader = csv::ReaderBuilder::new()
        .flexible(true)
        .from_reader(text.as_bytes());
    let headers: Vec<String> = reader
        .headers()
        .map_err(|e| Error::Import(format!("could not read the header row: {e}")))?
        .iter()
        .map(str::to_owned)
        .collect();
    let cols: Vec<Col> = headers.iter().map(|h| col(h)).collect();
    if !cols.contains(&Col::Password) && !cols.contains(&Col::Title) && !cols.contains(&Col::Url) {
        return Err(Error::Import(
            "this file has no name, url or password column".into(),
        ));
    }
    let source = source_of(&headers);
    let mut items = Vec::new();
    let mut skipped = Vec::new();
    for (n, record) in reader.records().enumerate() {
        let row = n + 2;
        let record = match record {
            Ok(r) => r,
            Err(e) => {
                skipped.push(Skip {
                    row,
                    title: String::new(),
                    reason: format!("unreadable row: {e}"),
                });
                continue;
            }
        };
        let mut item = Item::new(ItemType::Login, "");
        let mut kind_text = String::new();
        let mut user = String::new();
        let mut password: Zeroizing<String> = Zeroizing::new(String::new());
        let mut extras: Vec<(String, String)> = Vec::new();
        let mut fields_json = None;
        for (i, raw) in record.iter().enumerate() {
            let c = cols.get(i).copied().unwrap_or(Col::Ignore);
            let value = if matches!(c, Col::Password | Col::Notes)
                || (source == "Presto" && matches!(c, Col::User | Col::Title | Col::Folder))
            {
                raw.to_owned()
            } else {
                raw.trim().to_owned()
            };
            if value.is_empty() {
                continue;
            }
            match c {
                Col::Title => item.title = value,
                Col::Url if item.url.is_empty() => item.url = value,
                Col::Urls if source == "Presto" => {
                    item.urls
                        .extend(value.split_whitespace().map(str::to_owned));
                }
                Col::Url | Col::Urls => item.urls.extend(
                    value
                        .split([',', '\n', ' '])
                        .map(str::trim)
                        .filter(|u| !u.is_empty())
                        .map(str::to_owned),
                ),
                Col::User if user.is_empty() => user = value,
                Col::User => extras.push((headers[i].trim().to_owned(), value)),
                Col::Password => *password = value,
                Col::Totp => item.totp = Some(value),
                Col::Notes => item.notes = value,
                Col::Folder => item.folder = Some(value),
                Col::Favorite => item.favorite = truthy(&value),
                Col::Tags => {
                    item.tags = value
                        .split([',', ';'])
                        .map(str::trim)
                        .filter(|t| !t.is_empty())
                        .map(str::to_owned)
                        .collect()
                }
                Col::Kind => kind_text = value,
                Col::Fields => fields_json = Some(value),
                Col::Secret => {
                    item.secret = value
                        .split(',')
                        .map(str::trim)
                        .filter(|t| !t.is_empty())
                        .map(str::to_owned)
                        .collect()
                }
                Col::Ignore => {}
                Col::Extra => extras.push((headers[i].trim().to_owned(), value)),
            }
        }
        item.kind = match kind_text.to_lowercase().as_str() {
            "" | "login" | "1" => ItemType::Login,
            "2" | "securenote" | "secure note" => ItemType::Note,
            "3" => ItemType::Card,
            "4" => ItemType::Identity,
            other => ItemType::parse(other).unwrap_or(ItemType::Login),
        };
        if source == "LastPass" && item.url.trim() == "http://sn" {
            item.url.clear();
            item.kind = ItemType::Note;
        }
        if let Some(json) = fields_json {
            match serde_json::from_str::<indexmap::IndexMap<String, String>>(&json) {
                Ok(map) => {
                    for (k, v) in map {
                        item.set(&k, v);
                    }
                }
                Err(_) => {
                    item.notes = [item.notes.as_str(), json.as_str()]
                        .iter()
                        .filter(|s| !s.is_empty())
                        .copied()
                        .collect::<Vec<_>>()
                        .join("\n")
                }
            }
        }
        if !user.is_empty() {
            item.set("username", user);
        }
        if !password.is_empty() {
            item.set("password", password.as_str());
        }
        for (k, v) in extras {
            if item.label(&k).is_none() {
                item.set(&k, v);
            }
        }
        if item.title.trim().is_empty() {
            item.title = host_title(&item.url);
        }
        if item.title.is_empty() {
            skipped.push(Skip {
                row,
                title: String::new(),
                reason: "row has no name or website".into(),
            });
            continue;
        }
        if source != "Presto"
            && item.fields.is_empty()
            && item.notes.trim().is_empty()
            && item.totp.is_none()
        {
            skipped.push(Skip {
                row,
                title: item.title.clone(),
                reason: "row has nothing to save".into(),
            });
            continue;
        }
        if source != "Presto"
            && kind_text.is_empty()
            && item.kind == ItemType::Login
            && item.fields.is_empty()
            && item.totp.is_none()
        {
            item.kind = ItemType::Note;
        }
        item.created_at = now;
        item.updated_at = now;
        items.push(item);
    }
    Ok(Imported {
        source,
        items,
        skipped,
    })
}

const JSON_EXPORT_VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
struct JsonExport {
    presto: u32,
    items: Vec<Item>,
}

pub fn import_json(text: &str) -> Result<Imported> {
    let parsed: JsonExport = serde_json::from_str(text)
        .map_err(|e| Error::Import(format!("not a Presto JSON export: {e}")))?;
    if parsed.presto != JSON_EXPORT_VERSION {
        return Err(Error::Import(format!(
            "unsupported Presto JSON export version {}",
            parsed.presto
        )));
    }
    let mut skipped = Vec::new();
    let mut items = Vec::new();
    for (n, item) in parsed.items.into_iter().enumerate() {
        if item.title.trim().is_empty() {
            skipped.push(Skip {
                row: n + 1,
                title: String::new(),
                reason: "item has no name".into(),
            });
        } else {
            items.push(item);
        }
    }
    Ok(Imported {
        source: "Presto",
        items,
        skipped,
    })
}

#[derive(PartialEq, Eq, Hash)]
enum Fingerprint {
    Site(String, String),
    OtherAddress(String, String, String),
    Card(String, String),
    Named(ItemType, String, String),
}

fn fingerprint(item: &Item) -> Vec<Fingerprint> {
    let user = item
        .user_field()
        .and_then(|k| item.fields.get(k))
        .map(|v| v.to_lowercase())
        .unwrap_or_default();
    match item.kind {
        ItemType::Login => {
            let sites = item.sites();
            let domains: Vec<_> = sites
                .iter()
                .filter_map(|s| site::registrable(s))
                .map(|d| Fingerprint::Site(d, user.clone()))
                .collect();
            if !domains.is_empty() {
                return domains;
            }
            let title = item.title.to_lowercase();
            let addresses: Vec<_> = sites
                .into_iter()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(|s| Fingerprint::OtherAddress(s.to_owned(), title.clone(), user.clone()))
                .collect();
            if addresses.is_empty() {
                vec![Fingerprint::Named(item.kind, title, user)]
            } else {
                addresses
            }
        }
        ItemType::Card => {
            let digits: String = item
                .get("card number")
                .unwrap_or("")
                .chars()
                .filter(char::is_ascii_digit)
                .collect();
            let last4 = &digits[digits.len().saturating_sub(4)..];
            vec![Fingerprint::Card(
                item.title.to_lowercase(),
                last4.to_owned(),
            )]
        }
        _ => vec![Fingerprint::Named(
            item.kind,
            item.title.to_lowercase(),
            user,
        )],
    }
}

/// Parse an export and report skipped records in their original file order.
pub fn plan_import(text: &str, now: u64, existing: &[Item]) -> Result<Imported> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let (parsed, first_row) = if text.trim_start().starts_with('{') {
        (import_json(text)?, 1)
    } else {
        (import_csv(text, now)?, 2)
    };
    let invalid: std::collections::HashSet<_> = parsed.skipped.iter().map(|s| s.row).collect();
    let valid_rows = (first_row..).filter(|row| !invalid.contains(row));
    let mut plan = filter_duplicates(existing, parsed, valid_rows);
    plan.skipped.sort_by_key(|skip| skip.row);
    Ok(plan)
}

pub fn without_duplicates(existing: &[Item], incoming: Imported) -> Imported {
    filter_duplicates(existing, incoming, 1..)
}

fn filter_duplicates(
    existing: &[Item],
    incoming: Imported,
    rows: impl Iterator<Item = usize>,
) -> Imported {
    let mut seen: std::collections::HashSet<_> = existing.iter().flat_map(fingerprint).collect();
    let mut items = Vec::new();
    let mut skipped = incoming.skipped;
    for (row, item) in rows.zip(incoming.items) {
        let prints = fingerprint(&item);
        if prints.iter().any(|p| seen.contains(p)) {
            skipped.push(Skip {
                row,
                title: item.title.clone(),
                reason: "already in the vault".into(),
            });
            continue;
        }
        seen.extend(prints);
        items.push(item);
    }
    Imported {
        source: incoming.source,
        items,
        skipped,
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ExportOptions {
    pub passwords: bool,
    pub notes: bool,
    pub totp: bool,
}

impl Default for ExportOptions {
    fn default() -> Self {
        ExportOptions {
            passwords: true,
            notes: true,
            totp: true,
        }
    }
}

fn redact(item: &Item, opts: ExportOptions) -> Item {
    let mut out = item.clone();
    if !opts.passwords {
        let secret: Vec<String> = out
            .fields
            .keys()
            .filter(|k| out.is_secret(k))
            .cloned()
            .collect();
        for k in secret {
            out.fields.shift_remove(&k);
        }
        out.history.clear();
        out.passkeys.clear();
    }
    if !opts.notes {
        out.notes.clear();
    }
    if !opts.totp {
        out.totp = None;
    }
    out
}

pub fn export_json(items: &[Item], opts: ExportOptions) -> Zeroizing<String> {
    let doc = JsonExport {
        presto: JSON_EXPORT_VERSION,
        items: items.iter().map(|i| redact(i, opts)).collect(),
    };
    Zeroizing::new(serde_json::to_string_pretty(&doc).expect("items serialize"))
}

pub fn export_csv(items: &[Item], opts: ExportOptions) -> Zeroizing<String> {
    let mut w = csv::Writer::from_writer(Vec::new());
    w.write_record([
        "type", "title", "url", "urls", "username", "password", "totp", "notes", "favorite",
        "tags", "folder", "fields", "secret",
    ])
    .expect("writing to memory");
    for item in items {
        let item = redact(item, opts);
        let user_label = if item.kind == ItemType::Login {
            item.label("username")
                .or_else(|| item.user_field())
                .map(str::to_owned)
        } else {
            None
        };
        let pw_label = if item.kind == ItemType::Login {
            item.label("password")
                .or_else(|| item.password_field())
                .map(str::to_owned)
        } else {
            None
        };
        let rest: indexmap::IndexMap<&String, &String> = item
            .fields
            .iter()
            .filter(|(k, value)| {
                value.is_empty()
                    || (Some(k.as_str()) != user_label.as_deref()
                        && Some(k.as_str()) != pw_label.as_deref())
            })
            .collect();
        let get = |l: &Option<String>| {
            l.as_ref()
                .and_then(|k| item.fields.get(k))
                .cloned()
                .unwrap_or_default()
        };
        let record = Zeroizing::new(vec![
            item.kind.name().to_owned(),
            item.title.clone(),
            item.url.clone(),
            item.urls.join(" "),
            get(&user_label),
            get(&pw_label),
            item.totp.clone().unwrap_or_default(),
            item.notes.clone(),
            if item.favorite {
                "1".into()
            } else {
                String::new()
            },
            item.tags.join(","),
            item.folder.clone().unwrap_or_default(),
            if rest.is_empty() {
                String::new()
            } else {
                serde_json::to_string(&rest).expect("fields serialize")
            },
            item.secret.join(","),
        ]);
        w.write_record(record.iter()).expect("writing to memory");
    }
    Zeroizing::new(
        String::from_utf8(w.into_inner().expect("flush to memory")).expect("csv is utf-8"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_import_requires_a_supported_export_version() {
        assert!(import_json(r#"{"presto":1,"items":[]}"#).is_ok());
        for version in [0, 2, u32::MAX] {
            let json = serde_json::json!({ "presto": version, "items": [] });
            assert!(matches!(
                import_json(&json.to_string()),
                Err(Error::Import(_))
            ));
        }
    }

    #[test]
    fn native_csv_preserves_display_names_and_commas_inside_urls() {
        let mut item = Item::new(ItemType::Login, "  My account  ");
        item.folder = Some(" Archive ".into());
        item.url = "https://example.com".into();
        item.urls = vec![
            "https://example.com/search?ids=1,2".into(),
            "https://example.org/a,b".into(),
        ];
        let original = [item];
        let csv = export_csv(&original, ExportOptions::default());
        let parsed = import_csv(&csv, 0).unwrap();
        assert_eq!(parsed.items, original);
    }

    #[test]
    fn totp_only_and_explicit_login_records_keep_their_type() {
        let otp =
            "Title,URL,Username,Password,OTPAuth,Notes\nSite,https://example.com,,,EXAMPLE,\n";
        let login = "type,name,login_uri,login_username,login_password,notes\nlogin,Example,https://example.com,,,setup pending\n";
        for csv in [otp, login] {
            let parsed = import_csv(csv, 0).unwrap();
            assert_eq!(parsed.items[0].kind, ItemType::Login);
        }
    }

    #[test]
    fn native_csv_keeps_distinct_aliases_and_empty_login_fields() {
        let mut login = Item::new(ItemType::Login, "Multiple identifiers");
        login.set("email", "mail@example.com");
        login.set("username", "local alias");
        login.set("pwd", "different value");
        login.set("password", "current value");
        let mut empty = Item::new(ItemType::Login, "New login");
        empty.set("username", "");
        empty.set("password", "");
        let items = [login, empty];
        let parsed = import_csv(&export_csv(&items, ExportOptions::default()), 0).unwrap();
        assert_eq!(parsed.items, items);
    }

    #[test]
    fn chrome_csv() {
        let csv = "name,url,username,password,note\nCoupang,https://wing.coupang.com,seller, p@ss ,hi\n,https://www.naver.com/,me,x,\n";
        let got = import_csv(csv, 5).unwrap();
        assert_eq!(got.source, "Chrome");
        assert_eq!(got.items.len(), 2);
        assert_eq!(got.items[0].get("password"), Some(" p@ss "));
        assert_eq!(got.items[0].notes, "hi");
        assert_eq!(got.items[1].title, "naver.com");
    }

    #[test]
    fn bitwarden_csv_with_notes_and_totp() {
        let csv = "folder,favorite,type,name,notes,fields,reprompt,login_uri,login_username,login_password,login_totp\n\
                   Work,1,login,GitHub,,,0,https://github.com,me,pw,otpauth://totp/x?secret=GEZDGNBV\n\
                   ,,note,Wifi notes,router is in the closet,,0,,,,\n";
        let got = import_csv(csv, 1).unwrap();
        assert_eq!(got.source, "Bitwarden");
        assert_eq!(got.items[0].folder.as_deref(), Some("Work"));
        assert!(got.items[0].favorite);
        assert!(got.items[0].totp.is_some());
        assert_eq!(got.items[1].kind, ItemType::Note);
    }

    #[test]
    fn lastpass_secure_notes_and_firefox_titles() {
        let lp = "url,username,password,totp,extra,name,grouping,fav\nhttp://sn,,,,secret text,My note,,0\n";
        let got = import_csv(lp, 1).unwrap();
        assert_eq!(got.source, "LastPass");
        assert_eq!(got.items[0].kind, ItemType::Note);
        let ff = "url,username,password,httpRealm,formActionOrigin,guid,timeCreated,timeLastUsed,timePasswordChanged\nhttps://www.example.com,a,b,,,{x},1,2,3\n";
        let got = import_csv(ff, 1).unwrap();
        assert_eq!(got.source, "Firefox");
        assert_eq!(got.items[0].title, "example.com");
        assert_eq!(got.items[0].fields.len(), 2);
    }

    #[test]
    fn duplicate_keys_keep_titles_users_and_sites_distinct() {
        let csv = "name,url,username,password\nalpha|beta,,gamma,x\nalpha,,beta|gamma,y\nexample.com,,me,x\nWork,https://example.com,me,y\n";
        let plan = without_duplicates(&[], import_csv(csv, 1).unwrap());
        assert_eq!(plan.items.len(), 4);
        let replay = without_duplicates(&plan.items, import_csv(csv, 2).unwrap());
        assert_eq!(replay.skipped.len(), 4);
    }

    #[test]
    fn repeated_import_recognizes_an_offline_service_address() {
        let csv = "name,url,username,password\nRouter,intranet,me,x\nRouter,otherbox,me,y\n";
        let plan = without_duplicates(&[], import_csv(csv, 1).unwrap());
        assert_eq!(plan.items.len(), 2);
        let replay = without_duplicates(&plan.items, import_csv(csv, 2).unwrap());
        assert_eq!(replay.skipped.len(), 2);
    }

    #[test]
    fn duplicates_are_skipped_never_overwritten() {
        let mut have = Item::new(ItemType::Login, "GitHub");
        have.url = "https://github.com".into();
        have.set("username", "me");
        have.set("password", "keep");
        let csv = "name,url,username,password\nGitHub,https://www.github.com,ME,new\nOther,https://other.com,me,x\n";
        let got = without_duplicates(&[have], import_csv(csv, 1).unwrap());
        assert_eq!(got.items.len(), 1);
        assert_eq!(got.items[0].title, "Other");
        assert_eq!(got.skipped[0].reason, "already in the vault");
    }

    #[test]
    fn presto_csv_and_json_round_trip() {
        let mut a = Item::new(ItemType::Login, "A");
        a.url = "https://a.com".into();
        a.set("username", "u");
        a.set("password", "p");
        a.set("pin", "1234");
        a.totp = Some("GEZDGNBV".into());
        a.tags = vec!["work".into()];
        let mut id = Item::new(ItemType::NationalId, "주민등록증");
        id.set("resident registration number", "900101-1234567");
        let items = vec![a, id];
        let csv = export_csv(&items, ExportOptions::default());
        let back = import_csv(&csv, 0).unwrap();
        assert_eq!(back.source, "Presto");
        assert_eq!(back.items.len(), 2);
        assert_eq!(back.items[0].get("pin"), Some("1234"));
        assert_eq!(back.items[0].tags, vec!["work".to_owned()]);
        assert_eq!(back.items[1].kind, ItemType::NationalId);
        assert_eq!(
            back.items[1].get("resident registration number"),
            Some("900101-1234567")
        );

        let json = export_json(
            &items,
            ExportOptions {
                passwords: false,
                ..Default::default()
            },
        );
        let back = import_json(&json).unwrap();
        assert_eq!(back.items[0].get("password"), None);
        assert_eq!(back.items[0].get("pin"), None);
        assert_eq!(back.items[0].get("username"), Some("u"));
        assert!(!json.contains("900101"));
    }

    #[test]
    fn csv_keeps_native_item_type_and_metadata_without_credentials() {
        let mut login = Item::new(ItemType::Login, "Local service");
        login.url = "http://sn".into();
        login.notes = "set up later".into();
        let mut note = Item::new(ItemType::Note, "Empty note");
        note.favorite = true;
        let items = [login, note];
        let parsed = import_csv(&export_csv(&items, ExportOptions::default()), 0).unwrap();
        assert!(parsed.skipped.is_empty());
        assert_eq!(parsed.items, items);
    }
}
