use presto_core::Item;
use presto_core::site::{self, Fill};
use serde::Deserialize;

pub const APP_SCHEME: &str = "androidapp://";

#[derive(uniffi::Record, Clone, Debug, Default, PartialEq)]
pub struct Service {
    pub web: Option<String>,
    pub app: Option<String>,
    pub verified_web: Vec<String>,
}

#[derive(uniffi::Enum, Clone, Debug, PartialEq)]
pub enum Caller {
    System,
    Web {
        origin: String,
    },
    App {
        package_name: String,
        verified_domains: Vec<String>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Match {
    Yes,
    Insecure,
    No,
}

pub fn web_url(web: &str) -> Option<String> {
    let t = web.trim();
    if t.is_empty() {
        return None;
    }
    let url = if t.contains("://") {
        t.to_owned()
    } else {
        format!("https://{t}")
    };
    site::page(&url).map(|_| url)
}

pub fn app_site(package: &str) -> String {
    format!("{APP_SCHEME}{}", package.trim().to_lowercase())
}

fn has_web_site(item: &Item) -> bool {
    item.sites()
        .iter()
        .any(|s| !is_app_site(s) && site::registrable(s).is_some())
}

pub fn is_app_site(s: &str) -> bool {
    s.trim().to_lowercase().starts_with(APP_SCHEME)
}

fn web_match(item: &Item, url: &str) -> Match {
    if !has_web_site(item) {
        return Match::No;
    }
    match site::fills_on(item, url) {
        Fill::Ok => Match::Yes,
        Fill::Insecure => Match::Insecure,
        Fill::NoSite | Fill::OtherSite => Match::No,
    }
}

pub fn matches(item: &Item, service: &Service) -> Match {
    if let Some(web) = service.web.as_deref() {
        return match web_url(web) {
            Some(url) => web_match(item, &url),
            None => Match::No,
        };
    }
    let Some(app) = service.app.as_deref().filter(|a| !a.trim().is_empty()) else {
        return Match::No;
    };
    let want = app_site(app);
    if item.sites().iter().any(|s| s.trim().to_lowercase() == want) {
        return Match::Yes;
    }
    for d in &service.verified_web {
        if let Some(url) = web_url(d)
            && url.starts_with("https://")
            && web_match(item, &url) == Match::Yes
        {
            return Match::Yes;
        }
    }
    Match::No
}

pub fn keys(service: &Service) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut push = |k: Option<String>| {
        if let Some(k) = k
            && !out.contains(&k)
        {
            out.push(k);
        }
    };
    if let Some(w) = service.web.as_deref() {
        push(domain_of(w));
        return out;
    }
    if let Some(app) = service.app.as_deref().filter(|a| valid_package(a)) {
        push(Some(app_site(app)));
        for d in &service.verified_web {
            if web_url(d).is_some_and(|u| u.starts_with("https://")) {
                push(domain_of(d));
            }
        }
    }
    out
}

pub fn describe(service: &Service) -> String {
    if let Some(w) = service.web.as_deref() {
        return web_url(w)
            .and_then(|u| site::registrable(&u))
            .unwrap_or_else(|| w.to_owned());
    }
    service.app.clone().unwrap_or_default()
}

pub fn site_to_remember(service: &Service) -> Option<String> {
    if let Some(w) = service.web.as_deref() {
        let url = web_url(w)?;
        let u = url::Url::parse(&url).ok()?;
        let host = u.host_str()?.to_lowercase();
        return Some(format!("{}://{host}", u.scheme()));
    }
    service
        .app
        .as_deref()
        .filter(|a| valid_package(a))
        .map(app_site)
}

pub fn valid_package(p: &str) -> bool {
    let p = p.trim();
    !p.is_empty()
        && p.contains('.')
        && p.split('.').all(|part| {
            !part.is_empty()
                && part.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                && !part.starts_with(|c: char| c.is_ascii_digit())
        })
}

pub fn domain_of(s: &str) -> Option<String> {
    if is_app_site(s) {
        return None;
    }
    let url = web_url(s)?;
    let host = url::Url::parse(&url).ok()?.host_str()?.to_lowercase();
    if host.parse::<std::net::IpAddr>().is_ok() || host == "localhost" {
        return Some(host);
    }
    Some(psl::domain_str(&host).unwrap_or(&host).to_owned())
}

fn is_registrable(rp: &str) -> bool {
    rp == "localhost" || (psl::domain_str(rp).is_some() && psl::suffix_str(rp) != Some(rp))
}

pub fn rp_allowed(rp_id: &str, caller: &Caller) -> bool {
    let rp = rp_id.trim().to_lowercase();
    if rp.is_empty() || rp.contains('/') || rp.contains(':') {
        return false;
    }
    match caller {
        Caller::System => is_registrable(&rp),
        Caller::Web { origin } => presto_core::passkey::rp_id_ok(&rp, origin),
        Caller::App {
            verified_domains, ..
        } => {
            is_registrable(&rp)
                && verified_domains.iter().any(|d| {
                    let d = d.trim().trim_end_matches('.').to_lowercase();
                    d == rp || d.ends_with(&format!(".{rp}"))
                })
        }
    }
}

#[derive(Deserialize)]
struct Statement {
    #[serde(default)]
    relation: Vec<String>,
    target: Target,
}

#[derive(Deserialize)]
struct Target {
    namespace: String,
    #[serde(default)]
    package_name: Option<String>,
    #[serde(default)]
    sha256_cert_fingerprints: Vec<String>,
}

const LOGIN_RELATIONS: [&str; 2] = [
    "delegate_permission/common.get_login_creds",
    "delegate_permission/common.handle_all_urls",
];

fn clean_fingerprint(f: &str) -> String {
    f.chars()
        .filter(|c| c.is_ascii_hexdigit())
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

pub fn asset_links_allow(json: &str, package: &str, certs: &[String]) -> bool {
    let Ok(list) = serde_json::from_str::<Vec<Statement>>(json) else {
        return false;
    };
    let mine: Vec<String> = certs
        .iter()
        .map(|c| clean_fingerprint(c))
        .filter(|c| c.len() == 64)
        .collect();
    if mine.is_empty() {
        return false;
    }
    list.iter().any(|s| {
        s.target.namespace == "android_app"
            && s.target.package_name.as_deref() == Some(package)
            && s.relation
                .iter()
                .any(|r| LOGIN_RELATIONS.contains(&r.as_str()))
            && s.target
                .sha256_cert_fingerprints
                .iter()
                .any(|f| mine.contains(&clean_fingerprint(f)))
    })
}

pub fn asset_links_url(domain: &str) -> Option<String> {
    let url = web_url(domain)?;
    let u = url::Url::parse(&url).ok()?;
    if u.scheme() != "https" {
        return None;
    }
    let host = u.host_str()?.to_lowercase();
    psl::domain_str(&host)?;
    Some(format!("https://{host}/.well-known/assetlinks.json"))
}
