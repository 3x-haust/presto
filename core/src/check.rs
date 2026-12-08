use std::collections::BTreeMap;

use serde::Serialize;
use sha1::{Digest, Sha1};

use crate::item::{Item, ItemType};
use crate::site;

const DAY_MS: u64 = 86_400_000;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Problem {
    Weak,
    Reused,
    Old,
    Duplicate,
    Expiring,
    Expired,
    NoSite,
    Breached,
}

#[derive(Clone, Debug, Serialize)]
pub struct Finding {
    pub problem: Problem,
    pub items: Vec<String>,
    pub detail: String,
}

fn password_of(item: &Item) -> Option<&str> {
    item.password_field()
        .and_then(|k| item.fields.get(k))
        .map(|v| v.as_str())
        .filter(|v| !v.is_empty())
}

fn changed_at(item: &Item) -> u64 {
    item.history
        .first()
        .map(|h| h.until)
        .unwrap_or(item.created_at)
        .max(item.created_at)
}

pub fn check(items: &[(String, Item)], now_ms: u64) -> Vec<Finding> {
    let mut out = Vec::new();
    let mut by_password: BTreeMap<Vec<u8>, Vec<String>> = BTreeMap::new();
    let mut by_login: BTreeMap<(String, String), Vec<String>> = BTreeMap::new();
    for (id, item) in items {
        if let Some(pw) = password_of(item) {
            let user_inputs: Vec<&str> = item
                .title
                .split_whitespace()
                .chain(
                    item.user_field()
                        .and_then(|k| item.fields.get(k))
                        .map(|v| v.as_str()),
                )
                .collect();
            let score = zxcvbn::zxcvbn(pw, &user_inputs).score();
            if (score as u8) < 3 {
                out.push(Finding {
                    problem: Problem::Weak,
                    items: vec![id.clone()],
                    detail: format!("strength {}/4", score as u8),
                });
            }
            by_password
                .entry(Sha1::digest(pw.as_bytes()).to_vec())
                .or_default()
                .push(id.clone());
            let changed = changed_at(item);
            if changed > 0 && now_ms.saturating_sub(changed) > 365 * DAY_MS {
                out.push(Finding {
                    problem: Problem::Old,
                    items: vec![id.clone()],
                    detail: format!(
                        "not changed for {} days",
                        now_ms.saturating_sub(changed) / DAY_MS
                    ),
                });
            }
        }
        if item.kind == ItemType::Login && site::is_login(item) && item.sites().is_empty() {
            out.push(Finding {
                problem: Problem::NoSite,
                items: vec![id.clone()],
                detail: "login has no website, so it is never filled".into(),
            });
        }
        if item.kind == ItemType::Login {
            let user = item
                .user_field()
                .and_then(|k| item.fields.get(k))
                .cloned()
                .unwrap_or_default()
                .to_lowercase();
            for key in item.sites().into_iter().filter_map(site::registrable) {
                let ids = by_login.entry((key, user.clone())).or_default();
                if !ids.contains(id) {
                    ids.push(id.clone());
                }
            }
        }
        for (label, value) in &item.fields {
            let l = label.to_lowercase();
            if (l.contains("expir") || l.contains("valid until") || l.contains("만료"))
                && let Some(end) = parse_expiry(value)
            {
                let today = now_ms / DAY_MS;
                if end < today {
                    out.push(Finding {
                        problem: Problem::Expired,
                        items: vec![id.clone()],
                        detail: format!("{label} has passed"),
                    });
                } else if end - today <= 90 {
                    out.push(Finding {
                        problem: Problem::Expiring,
                        items: vec![id.clone()],
                        detail: format!("{label} in {} days", end - today),
                    });
                }
            }
        }
    }
    for ids in by_password.into_values().filter(|ids| ids.len() > 1) {
        out.push(Finding {
            problem: Problem::Reused,
            detail: format!("same password on {} items", ids.len()),
            items: ids,
        });
    }
    for ((site, _), ids) in by_login.into_iter().filter(|(_, ids)| ids.len() > 1) {
        out.push(Finding {
            problem: Problem::Duplicate,
            detail: format!("{} logins for the same account on {site}", ids.len()),
            items: ids,
        });
    }
    out
}

fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn last_day(y: i64, m: i64) -> i64 {
    days_from_civil(
        if m == 12 { y + 1 } else { y },
        if m == 12 { 1 } else { m + 1 },
        1,
    ) - days_from_civil(y, m, 1)
}

pub fn parse_expiry(text: &str) -> Option<u64> {
    let nums: Vec<i64> = text
        .split(|c: char| !c.is_ascii_digit())
        .filter(|p| !p.is_empty())
        .filter_map(|p| p.parse().ok())
        .collect();
    let (y, m, d) = match nums.as_slice() {
        [y, m, d] if *y > 1900 => (*y, *m, Some(*d)),
        [m, y] if *y > 1900 => (*y, *m, None),
        [m, y] if *y < 100 && *m <= 12 => (2000 + *y, *m, None),
        [y, m] if *y > 1900 => (*y, *m, None),
        _ => return None,
    };
    if !(1..=12).contains(&m) {
        return None;
    }
    let d = d.unwrap_or_else(|| last_day(y, m));
    if !(1..=31).contains(&d) {
        return None;
    }
    u64::try_from(days_from_civil(y, m, d)).ok()
}

pub fn breached(
    items: &[(String, Item)],
    mut fetch_range: impl FnMut(&str) -> std::result::Result<String, String>,
) -> std::result::Result<Vec<Finding>, String> {
    let mut by_prefix: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    for (id, item) in items {
        if let Some(pw) = password_of(item) {
            let (prefix, suffix) = pwned_range(pw);
            by_prefix
                .entry(prefix)
                .or_default()
                .push((id.clone(), suffix));
        }
    }
    let mut out = Vec::new();
    for (prefix, entries) in by_prefix {
        let body = fetch_range(&prefix)?;
        for (id, suffix) in entries {
            let n = pwned_count(&suffix, &body);
            if n > 0 {
                out.push(Finding {
                    problem: Problem::Breached,
                    items: vec![id],
                    detail: format!("this password appeared in {n} known data leaks; change it"),
                });
            }
        }
    }
    Ok(out)
}

pub fn pwned_range(password: &str) -> (String, String) {
    let hex: String = Sha1::digest(password.as_bytes())
        .iter()
        .map(|b| format!("{b:02X}"))
        .collect();
    (hex[..5].to_owned(), hex[5..].to_owned())
}

pub fn pwned_count(suffix: &str, range_body: &str) -> u64 {
    range_body
        .lines()
        .filter_map(|l| l.trim().split_once(':'))
        .find(|(s, _)| s.eq_ignore_ascii_case(suffix))
        .and_then(|(_, n)| n.trim().parse().ok())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn login(title: &str, site: &str, user: &str, pw: &str) -> (String, Item) {
        let mut i = Item::new(ItemType::Login, title);
        i.url = site.into();
        i.set("username", user);
        i.set("password", pw);
        i.created_at = 0;
        (title.to_owned(), i)
    }

    #[test]
    fn finds_weak_reused_and_duplicates() {
        let items = vec![
            login("a", "https://a.com", "me", "password1"),
            login("b", "https://b.com", "me", "Tq7#vR2!mZ9@kL4$"),
            login("c", "https://c.com", "me", "Tq7#vR2!mZ9@kL4$"),
            login("d", "https://www.a.com", "ME", "Xx9!aaQQ77##zzPP"),
        ];
        let f = check(&items, 0);
        assert!(
            f.iter()
                .any(|x| x.problem == Problem::Weak && x.items == ["a"])
        );
        assert!(
            f.iter()
                .any(|x| x.problem == Problem::Reused && x.items == ["b", "c"])
        );
        assert!(
            f.iter()
                .any(|x| x.problem == Problem::Duplicate && x.items == ["a", "d"])
        );
        assert!(!f.iter().any(|x| x.detail.contains("Tq7")));
    }

    #[test]
    fn expiry_dates() {
        assert_eq!(parse_expiry("1970-01-02"), Some(1));
        assert_eq!(parse_expiry("02/30"), parse_expiry("2030-02-28"));
        assert_eq!(parse_expiry("1970-02"), Some(58));
        assert_eq!(parse_expiry("2030.05"), parse_expiry("2030-05-31"));
        assert_eq!(parse_expiry("hello"), None);
        let mut p = Item::new(ItemType::Passport, "passport");
        p.set("expiry", "1970-03-01");
        let f = check(&[("p".into(), p)], 0);
        assert!(f.iter().any(|x| x.problem == Problem::Expiring));
    }

    #[test]
    fn pwned_lookup_uses_only_a_prefix() {
        let (prefix, suffix) = pwned_range("password");
        assert_eq!(prefix, "5BAA6");
        assert_eq!(
            pwned_count(
                &suffix,
                "1E4C9B93F3F0682250B6CF8331B7EE68FD8:9545824\r\nABC:1"
            ),
            9_545_824
        );
    }
}
