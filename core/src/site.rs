use serde::Serialize;

use crate::item::{Item, is_password_name};

const SAME_OWNER: &[&[&str]] = &[
    &["apple.com", "icloud.com"],
    &["google.com", "youtube.com", "gmail.com"],
    &["microsoft.com", "live.com", "outlook.com"],
    &["amazon.com", "aws.amazon.com"],
    &["naver.com", "nid.naver.com"],
    &["kakao.com", "kakaocorp.com"],
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Fill {
    Ok,
    NoSite,
    OtherSite,
    Insecure,
}

pub struct Page {
    host: String,
    https: bool,
}

pub fn page(url: &str) -> Option<Page> {
    let u = url::Url::parse(url.trim()).ok()?;
    let host = u.host_str()?.trim_end_matches('.').to_lowercase();
    match u.scheme() {
        "https" => Some(Page { host, https: true }),
        "http" => Some(Page { host, https: false }),
        _ => None,
    }
}

fn saved(url: &str) -> Option<Page> {
    let t = url.trim();
    if t.is_empty() {
        return None;
    }
    let with_scheme = if t.contains("://") {
        t.to_owned()
    } else {
        format!("https://{t}")
    };
    let p = page(&with_scheme)?;
    if p.host.contains('.') || p.host == "localhost" {
        Some(p)
    } else {
        None
    }
}

fn is_local(host: &str) -> bool {
    host == "localhost"
        || host.ends_with(".localhost")
        || host
            .parse::<std::net::IpAddr>()
            .is_ok_and(|ip| ip.is_loopback())
}

fn site_of(host: &str) -> String {
    if host.parse::<std::net::IpAddr>().is_ok() || host.starts_with('[') || is_local(host) {
        return host.to_owned();
    }
    psl::domain_str(host).unwrap_or(host).to_owned()
}

fn owner(site: &str) -> &str {
    for group in SAME_OWNER {
        if group.contains(&site) {
            return group[0];
        }
    }
    site
}

pub fn registrable(url: &str) -> Option<String> {
    saved(url).map(|p| owner(&site_of(&p.host)).to_owned())
}

pub fn same_site(saved_url: &str, page_url: &str) -> bool {
    match (saved(saved_url), page(page_url)) {
        (Some(s), Some(p)) => owner(&site_of(&s.host)) == owner(&site_of(&p.host)),
        _ => false,
    }
}

pub fn is_login(item: &Item) -> bool {
    item.fields
        .keys()
        .any(|k| is_password_name(k) || k.to_lowercase().contains("password"))
}

pub fn fills_on(item: &Item, page_url: &str) -> Fill {
    let sites: Vec<&str> = item
        .sites()
        .into_iter()
        .filter(|s| saved(s).is_some())
        .collect();
    if sites.is_empty() {
        return if is_login(item) {
            Fill::NoSite
        } else {
            Fill::Ok
        };
    }
    let Some(p) = page(page_url) else {
        return Fill::OtherSite;
    };
    let hit = sites.iter().copied().find(|s| same_site(s, page_url));
    match hit {
        None => Fill::OtherSite,
        Some(s) => {
            let saved_https = saved(s).is_some_and(|x| x.https) && !s.trim().starts_with("http://");
            if !p.https && saved_https && !is_local(&p.host) {
                Fill::Insecure
            } else {
                Fill::Ok
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item::ItemType;

    fn login(url: &str) -> Item {
        let mut i = Item::new(ItemType::Login, "x");
        i.url = url.into();
        i.set("password", "p");
        i
    }

    #[test]
    fn same_registrable_domain_fills() {
        assert_eq!(
            fills_on(
                &login("https://wing.coupang.com"),
                "https://www.coupang.com/login"
            ),
            Fill::Ok
        );
        assert_eq!(
            fills_on(&login("naver.com"), "https://nid.naver.com/nidlogin.login"),
            Fill::Ok
        );
        assert_eq!(
            fills_on(
                &login("https://shop.example.co.kr"),
                "https://example.co.kr"
            ),
            Fill::Ok
        );
    }

    #[test]
    fn look_alike_and_tenant_hosts_are_refused() {
        assert_eq!(
            fills_on(
                &login("https://coupang.com"),
                "https://coupang.com.evil.test"
            ),
            Fill::OtherSite
        );
        assert_eq!(
            fills_on(&login("https://coupang.com"), "https://notcoupang.com"),
            Fill::OtherSite
        );
        assert_eq!(
            fills_on(
                &login("https://alice.github.io"),
                "https://mallory.github.io"
            ),
            Fill::OtherSite
        );
        assert_eq!(
            fills_on(&login("https://a.co.kr"), "https://b.co.kr"),
            Fill::OtherSite
        );
        assert_eq!(
            fills_on(&login("https://coupang.com"), "javascript:alert(1)"),
            Fill::OtherSite
        );
    }

    #[test]
    fn https_login_is_not_filled_over_http() {
        assert_eq!(
            fills_on(&login("https://bank.com"), "http://bank.com"),
            Fill::Insecure
        );
        assert_eq!(
            fills_on(
                &login("http://router.lan.example"),
                "http://router.lan.example"
            ),
            Fill::Ok
        );
        assert_eq!(
            fills_on(&login("localhost:3000"), "http://localhost:3000"),
            Fill::Ok
        );
    }

    #[test]
    fn owners_with_several_domains() {
        assert_eq!(
            fills_on(
                &login("https://appleid.apple.com"),
                "https://www.icloud.com"
            ),
            Fill::Ok
        );
    }

    #[test]
    fn logins_without_a_site_need_one() {
        assert_eq!(fills_on(&login(""), "https://a.com"), Fill::NoSite);
        let mut card = Item::new(ItemType::Card, "c");
        card.set("card number", "4111");
        assert_eq!(fills_on(&card, "https://shop.com"), Fill::Ok);
    }
}
