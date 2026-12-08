use std::sync::{Arc, OnceLock};

use presto_core::{Item, ItemType, Vault};
use sha2::{Digest, Sha256};

use crate::*;

const PASSWORD: &str = "correct horse battery";

struct Fixture {
    bytes: Vec<u8>,
    secret_key: String,
    recovery: String,
    ids: Ids,
}

#[derive(Clone)]
struct Ids {
    naver: String,
    github: String,
    bank_app: String,
    card: String,
}

fn login(title: &str, url: &str, user: &str, pw: &str) -> Item {
    let mut i = Item::new(ItemType::Login, title);
    i.url = url.into();
    i.set("username", user);
    i.set("password", pw);
    i
}

fn fixture() -> &'static Fixture {
    static F: OnceLock<Fixture> = OnceLock::new();
    F.get_or_init(|| {
        let c = Vault::create(PASSWORD, "desk", 1).unwrap();
        let mut v = c.vault;
        let naver = v
            .add(
                login("Naver", "https://nid.naver.com", "me@naver", "pw-naver"),
                2,
            )
            .unwrap();
        let mut gh = login("GitHub", "https://github.com", "octo", "pw-gh");
        gh.totp = Some("GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ".into());
        let github = v.add(gh, 3).unwrap();
        let bank_app = v
            .add(
                login("My Bank", "androidapp://com.bank.app", "acct", "pw-bank"),
                4,
            )
            .unwrap();
        let mut card = Item::new(ItemType::Card, "Visa");
        card.set("card number", "4111111111111111");
        let card = v.add(card, 5).unwrap();
        Fixture {
            bytes: v.doc().to_json().into_bytes(),
            secret_key: c.secret_key.display().to_string(),
            recovery: c.recovery.phrase().to_owned(),
            ids: Ids {
                naver,
                github,
                bank_app,
                card,
            },
        }
    })
}

fn open() -> (Arc<Session>, Ids) {
    let f = fixture();
    let doc = VaultDocument::from_bytes(f.bytes.clone()).unwrap();
    let key = {
        static KEY: OnceLock<Vec<u8>> = OnceLock::new();
        KEY.get_or_init(|| {
            doc.unlock(PASSWORD.into(), f.secret_key.clone(), "phone".into())
                .unwrap()
                .vault_key()
                .unwrap()
        })
        .clone()
    };
    (
        doc.unlock_with_key(key, "phone".into()).unwrap(),
        f.ids.clone(),
    )
}

fn web(w: &str) -> Service {
    Service {
        web: Some(w.into()),
        app: None,
        verified_web: vec![],
    }
}

fn app(p: &str, verified: &[&str]) -> Service {
    Service {
        web: None,
        app: Some(p.into()),
        verified_web: verified.iter().map(|s| s.to_string()).collect(),
    }
}

#[test]
fn unlock_with_password_key_and_recovery() {
    let f = fixture();
    let doc = VaultDocument::from_bytes(f.bytes.clone()).unwrap();
    assert!(matches!(
        doc.unlock("wrong password".into(), f.secret_key.clone(), "p".into()),
        Err(PrestoError::WrongSecret)
    ));
    assert!(matches!(
        doc.unlock(PASSWORD.into(), "P1-nope".into(), "p".into()),
        Err(PrestoError::InvalidSecretKey)
    ));
    let s = doc
        .unlock(PASSWORD.into(), f.secret_key.clone(), "p".into())
        .unwrap();
    let key = s.vault_key().unwrap();
    assert_eq!(key.len(), 32);
    assert!(doc.unlock_with_key(key.clone(), "p".into()).is_ok());
    assert!(matches!(
        doc.unlock_with_key(vec![7; 32], "p".into()),
        Err(PrestoError::KeyOutOfDate)
    ));
    assert!(matches!(
        doc.unlock_with_key(vec![1; 5], "p".into()),
        Err(PrestoError::KeyOutOfDate)
    ));
    let r = doc.recover(f.recovery.clone(), "p".into()).unwrap();
    assert_eq!(r.items().unwrap().len(), 4);
    assert!(secret_key_is_valid(f.secret_key.clone()));
    assert!(!secret_key_is_valid("P1-AAAA".into()));
}

#[test]
fn lock_drops_the_vault() {
    let (s, _) = open();
    s.lock();
    assert!(s.is_locked());
    assert!(matches!(s.items(), Err(PrestoError::Locked)));
    assert!(matches!(s.vault_key(), Err(PrestoError::Locked)));
}

#[test]
fn summaries_have_no_secrets() {
    let (s, ids) = open();
    let items = s.items().unwrap();
    assert_eq!(items.len(), 4);
    let text = format!("{items:?}");
    for secret in ["pw-naver", "pw-gh", "4111111111111111", "GEZDGNBV"] {
        assert!(!text.contains(secret), "{secret} leaked");
    }
    let gh = items.iter().find(|i| i.id == ids.github).unwrap();
    assert!(gh.has_totp && gh.has_password);
    assert_eq!(gh.username.as_deref(), Some("octo"));
    let card = items.iter().find(|i| i.id == ids.card).unwrap();
    assert!(card.sensitive && card.username.is_none());
    assert_eq!(s.search("oct".into()).unwrap().len(), 1);
}

#[test]
fn logins_for_websites_apps_and_verified_domains() {
    let (s, ids) = open();
    let ids_of = |svc: Service| -> Vec<String> {
        s.logins_for(svc)
            .unwrap()
            .into_iter()
            .map(|i| i.id)
            .collect()
    };
    assert_eq!(ids_of(web("naver.com")), vec![ids.naver.clone()]);
    assert_eq!(
        ids_of(web("https://m.naver.com/login")),
        vec![ids.naver.clone()]
    );
    assert!(ids_of(web("naver.com.evil.test")).is_empty());
    assert!(ids_of(web("http://github.com")).is_empty());
    assert_eq!(ids_of(app("com.bank.app", &[])), vec![ids.bank_app.clone()]);
    assert!(ids_of(app("com.bank.app.fake", &[])).is_empty());
    assert!(ids_of(app("com.github.android", &[])).is_empty());
    assert_eq!(
        ids_of(app("com.github.android", &["github.com"])),
        vec![ids.github.clone()]
    );
    assert!(ids_of(app("com.github.android", &["http://github.com"])).is_empty());
    assert_eq!(s.codes_for(web("github.com")).unwrap().len(), 1);
}

#[test]
fn fill_checks_the_site_first() {
    let (s, ids) = open();
    let p = s.fill(ids.naver.clone(), web("nid.naver.com")).unwrap();
    assert_eq!(
        (p.username.as_str(), p.password.as_str()),
        ("me@naver", "pw-naver")
    );
    assert!(p.totp.is_none());
    assert!(matches!(
        s.fill(ids.naver.clone(), web("naver.com.evil.test")),
        Err(PrestoError::OtherSite { .. })
    ));
    assert!(matches!(
        s.fill(ids.github.clone(), web("http://github.com")),
        Err(PrestoError::Insecure)
    ));
    assert!(matches!(
        s.fill(ids.card.clone(), web("shop.com")),
        Err(PrestoError::OtherSite { .. })
    ));
    let p = s.fill_at(&ids.github, &web("github.com"), 59).unwrap();
    assert_eq!(p.totp.as_deref(), Some("287082"));
    assert_eq!(p.totp_seconds_left, 1);
    let code = s
        .one_time_code(ids.github.clone(), web("github.com"))
        .unwrap();
    assert_eq!(code.code.len(), 6);
    assert_eq!(code.period, 30);
}

#[test]
fn remember_site_lets_a_person_link_an_app() {
    let (s, ids) = open();
    let svc = app("com.navercorp.app", &[]);
    assert!(s.fill(ids.naver.clone(), svc.clone()).is_err());
    s.remember_site(ids.naver.clone(), svc.clone()).unwrap();
    assert_eq!(s.fill(ids.naver.clone(), svc).unwrap().password, "pw-naver");
    assert!(
        s.remember_site(ids.naver.clone(), app("not a package", &[]))
            .is_err()
    );
}

#[test]
fn identities_for_the_system_store() {
    let (s, ids) = open();
    let id = s.identities().unwrap();
    let services: Vec<&str> = id.passwords.iter().map(|p| p.service.as_str()).collect();
    assert!(services.contains(&"naver.com"));
    assert!(services.contains(&"github.com"));
    assert!(services.contains(&"androidapp://com.bank.app"));
    assert!(!id.passwords.iter().any(|p| p.item_id == ids.card));
    assert_eq!(id.one_time_codes.len(), 1);
    assert_eq!(id.one_time_codes[0].item_id, ids.github);
    assert!(id.passkeys.is_empty());
}

#[test]
fn passkeys_register_and_sign_in() {
    use p256::ecdsa::signature::Verifier;
    use p256::ecdsa::{DerSignature, VerifyingKey};
    use p256::pkcs8::DecodePublicKey;

    let (s, ids) = open();
    let web_caller = Caller::Web {
        origin: "https://github.com".into(),
    };
    assert!(matches!(
        s.passkey_create(PasskeyCreateRequest {
            rp_id: "github.com".into(),
            caller: Caller::Web {
                origin: "https://github.com.evil.test".into()
            },
            user_handle: b"u1".to_vec(),
            user_name: "octo".into(),
            display_name: "Octo".into(),
            exclude: vec![],
            item_id: None,
        }),
        Err(PrestoError::RelyingParty { .. })
    ));
    let reg = s
        .passkey_create(PasskeyCreateRequest {
            rp_id: "github.com".into(),
            caller: web_caller.clone(),
            user_handle: b"u1".to_vec(),
            user_name: "octo".into(),
            display_name: "Octo".into(),
            exclude: vec![],
            item_id: None,
        })
        .unwrap();
    assert_eq!(reg.item_id, ids.github);
    assert_eq!(reg.algorithm, -7);
    assert!(matches!(
        s.passkey_create(PasskeyCreateRequest {
            rp_id: "github.com".into(),
            caller: Caller::System,
            user_handle: b"u1".to_vec(),
            user_name: "octo".into(),
            display_name: "Octo".into(),
            exclude: vec![reg.credential_id.clone()],
            item_id: None,
        }),
        Err(PrestoError::Exists { .. })
    ));

    let listed = s
        .passkeys_for("github.com".into(), Caller::System, vec![])
        .unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].credential_id, reg.credential_id);
    assert!(
        s.passkeys_for("github.com".into(), Caller::System, vec![vec![1, 2]])
            .unwrap()
            .is_empty()
    );
    assert!(
        s.passkeys_for("com".into(), Caller::System, vec![])
            .is_err()
    );

    let hash = Sha256::digest(b"{\"type\":\"webauthn.get\"}").to_vec();
    let app_caller = Caller::App {
        package_name: "com.github.android".into(),
        verified_domains: vec!["github.com".into()],
    };
    let a = s
        .passkey_assert(PasskeyAssertRequest {
            rp_id: "github.com".into(),
            caller: app_caller,
            credential_id: reg.credential_id.clone(),
            client_data_hash: hash.clone(),
            user_verified: true,
        })
        .unwrap();
    assert_eq!(a.user_handle, b"u1");
    assert_eq!(a.authenticator_data[32] & 0x05, 0x05);
    let vk = VerifyingKey::from_public_key_der(&reg.public_key_spki).unwrap();
    let mut msg = a.authenticator_data.clone();
    msg.extend_from_slice(&hash);
    vk.verify(
        &msg,
        &DerSignature::try_from(a.signature.as_slice()).unwrap(),
    )
    .unwrap();

    assert!(matches!(
        s.passkey_assert(PasskeyAssertRequest {
            rp_id: "github.com".into(),
            caller: Caller::App {
                package_name: "com.evil".into(),
                verified_domains: vec!["evil.test".into()],
            },
            credential_id: reg.credential_id.clone(),
            client_data_hash: hash.clone(),
            user_verified: true,
        }),
        Err(PrestoError::RelyingParty { .. })
    ));

    let fresh = s
        .passkey_create(PasskeyCreateRequest {
            rp_id: "example.co.kr".into(),
            caller: Caller::System,
            user_handle: b"u2".to_vec(),
            user_name: "kim".into(),
            display_name: "".into(),
            exclude: vec![],
            item_id: None,
        })
        .unwrap();
    assert_ne!(fresh.item_id, ids.github);
    assert_eq!(fresh.title, "example.co.kr");
    assert_eq!(s.identities().unwrap().passkeys.len(), 2);
}

#[test]
fn save_on_phone_adds_then_updates() {
    let (s, ids) = open();
    let draft = |u: &str, p: &str| LoginDraft {
        service: web("https://accounts.coupang.com/login"),
        title: None,
        username: u.into(),
        password: p.into(),
    };
    let saved = s.save_login(draft("kim", "one")).unwrap();
    assert!(saved.created);
    assert_eq!(saved.title, "coupang.com");
    let again = s.save_login(draft("kim", "one")).unwrap();
    assert_eq!((again.created, again.changed), (false, false));
    let changed = s.save_login(draft("kim", "two")).unwrap();
    assert_eq!(changed.item_id, saved.item_id);
    assert!(changed.changed);
    let p = s.fill(saved.item_id.clone(), web("coupang.com")).unwrap();
    assert_eq!(p.password, "two");
    assert!(
        s.find_login(web("coupang.com"), "kim".into())
            .unwrap()
            .is_some()
    );
    assert!(
        s.find_login(web("coupang.com"), "lee".into())
            .unwrap()
            .is_none()
    );
    let in_app = s
        .save_login(LoginDraft {
            service: app("com.bank.app", &[]),
            title: Some("ignored for an update".into()),
            username: "acct".into(),
            password: "pw-bank-2".into(),
        })
        .unwrap();
    assert_eq!(in_app.item_id, ids.bank_app);
    assert!(
        s.save_login(LoginDraft {
            service: Service::default(),
            title: None,
            username: "x".into(),
            password: "y".into(),
        })
        .is_err()
    );
}

#[test]
fn add_and_update_items_keep_password_history() {
    let (s, _) = open();
    let input = |pw: &str| ItemInput {
        kind: "login".into(),
        title: "Hanbit".into(),
        sites: vec!["https://hanbit.co.kr".into()],
        fields: vec![
            FieldInput {
                label: "username".into(),
                value: "010".into(),
                secret: false,
            },
            FieldInput {
                label: "password".into(),
                value: pw.into(),
                secret: true,
            },
            FieldInput {
                label: "PIN".into(),
                value: "1234".into(),
                secret: true,
            },
        ],
        totp: None,
        notes: String::new(),
        favorite: true,
        tags: vec![],
        folder: None,
    };
    let id = s.add_item(input("first")).unwrap();
    s.update_item(id.clone(), input("second")).unwrap();
    assert_eq!(
        s.fill(id.clone(), web("hanbit.co.kr")).unwrap().password,
        "second"
    );
    let doc = VaultDocument::from_bytes(s.document_bytes().unwrap()).unwrap();
    let key = s.vault_key().unwrap();
    let v = Vault::with_key(
        doc.doc_for_tests(),
        zeroize::Zeroizing::new(key.try_into().unwrap()),
        "x",
    )
    .unwrap();
    let item = v.get(&id).unwrap();
    assert_eq!(item.history.len(), 1);
    assert_eq!(item.history[0].value, "first");
    assert!(s.items().unwrap()[0].favorite);
    let mut bad = input("x");
    bad.totp = Some("not base32 !!".into());
    assert!(s.add_item(bad).is_err());
    let mut bad = input("x");
    bad.kind = "spaceship".into();
    assert!(s.add_item(bad).is_err());
    s.delete_item(id.clone()).unwrap();
    assert!(s.fill(id, web("hanbit.co.kr")).is_err());
}

#[test]
fn sealed_save_while_locked() {
    let (s, _) = open();
    let key = s.sharing_key().unwrap();
    let draft = LoginDraft {
        service: web("https://www.daum.net"),
        title: Some("Daum".into()),
        username: "kim".into(),
        password: "sealed-pw".into(),
    };
    let text = sealed_login(key.clone(), draft.clone()).unwrap();
    assert!(!text.contains("sealed-pw"));
    let saved = s.accept_sealed(text.clone()).unwrap();
    assert!(saved.created);
    assert_eq!(saved.title, "Daum");
    let again = s.accept_sealed(text).unwrap();
    assert!(!again.changed);
    assert_eq!(
        s.fill(saved.item_id, web("daum.net")).unwrap().password,
        "sealed-pw"
    );

    let other = Vault::create("another password", "x", 1).unwrap().vault;
    let other_key =
        presto_core::share::encode_public(&presto_core::share::identity(&other).unwrap().public())
            .unwrap();
    let foreign = sealed_login(other_key, draft).unwrap();
    assert!(s.accept_sealed(foreign).is_err());
    assert!(
        sealed_login(
            "PP1-short".into(),
            LoginDraft {
                service: web("a.com"),
                title: None,
                username: "".into(),
                password: "p".into(),
            }
        )
        .is_err()
    );
}

#[test]
fn sync_through_a_shared_folder() {
    let root = std::env::temp_dir().join(format!("presto-ffi-sync-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let root_s = root.to_string_lossy().into_owned();
    let (phone, _) = open();
    let f = fixture();
    let desk = VaultDocument::from_bytes(f.bytes.clone())
        .unwrap()
        .unlock_with_key(phone.vault_key().unwrap(), "desk".into())
        .unwrap();

    let r = desk.sync_folder(root_s.clone()).unwrap();
    assert!(r.wrote);
    phone
        .save_login(LoginDraft {
            service: web("kakao.com"),
            title: None,
            username: "k".into(),
            password: "p".into(),
        })
        .unwrap();
    let r = phone.sync_folder(root_s.clone()).unwrap();
    assert_eq!(r.devices, 1);
    assert!(r.wrote);
    let files: Vec<String> = std::fs::read_dir(root.join(phone.sync_dir().unwrap()))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert!(files.contains(&phone.sync_file_name().unwrap()));
    assert!(files.contains(&"desk.presto".to_owned()));

    let r = desk.sync_folder(root_s.clone()).unwrap();
    assert_eq!(r.merged.added, 1);
    assert_eq!(desk.items().unwrap().len(), 5);

    let joined = VaultDocument::from_sync_folder(root_s.clone(), None).unwrap();
    assert_eq!(joined.vault_id(), phone.vault_id().unwrap());

    let merged = desk.merge_bytes(phone.document_bytes().unwrap()).unwrap();
    assert_eq!(merged, MergeSummary::default());

    let local = root.join("local").join("vault.presto");
    let local_s = local.to_string_lossy().into_owned();
    phone.save_to(local_s.clone()).unwrap();
    desk.save_login(LoginDraft {
        service: web("hanbit.co.kr"),
        title: None,
        username: "t".into(),
        password: "p".into(),
    })
    .unwrap();
    desk.save_to(local_s.clone()).unwrap();
    let m = phone.save_to(local_s.clone()).unwrap();
    assert_eq!(m.added, 1);
    assert_eq!(VaultDocument::open(local_s).unwrap().item_count(), 6);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn digital_asset_links() {
    let fp = "14:6D:E9:83:C5:73:06:50:D8:EE:B9:95:2F:34:FC:64:16:A0:83:42:E6:1D:BE:A8:8A:04:96:B2:3F:CF:44:E5";
    let json = format!(
        r#"[{{"relation":["delegate_permission/common.get_login_creds"],
             "target":{{"namespace":"android_app","package_name":"com.example.app",
                        "sha256_cert_fingerprints":["{fp}"]}}}},
            {{"relation":["delegate_permission/common.handle_all_urls"],
              "target":{{"namespace":"web","site":"https://example.com"}}}}]"#
    );
    let mine = fp.replace(':', "").to_lowercase();
    assert!(asset_links_allow(
        json.clone(),
        "com.example.app".into(),
        vec![mine.clone()]
    ));
    assert!(!asset_links_allow(
        json.clone(),
        "com.example.other".into(),
        vec![mine]
    ));
    assert!(!asset_links_allow(
        json.clone(),
        "com.example.app".into(),
        vec!["AB".repeat(32)]
    ));
    assert!(!asset_links_allow(json, "com.example.app".into(), vec![]));
    assert!(!asset_links_allow(
        "{".into(),
        "a.b".into(),
        vec![fp.into()]
    ));
    assert_eq!(
        asset_links_url("Example.com".into()).as_deref(),
        Some("https://example.com/.well-known/assetlinks.json")
    );
    assert_eq!(asset_links_url("http://example.com".into()), None);
    assert_eq!(asset_links_url("com".into()), None);
}

#[test]
fn relying_party_rules_for_each_caller() {
    assert!(passkey_rp_allowed("github.com".into(), Caller::System));
    assert!(!passkey_rp_allowed("co.kr".into(), Caller::System));
    assert!(!passkey_rp_allowed("github.com/x".into(), Caller::System));
    assert!(passkey_rp_allowed(
        "github.com".into(),
        Caller::App {
            package_name: "com.github.android".into(),
            verified_domains: vec!["gist.github.com".into()]
        }
    ));
    assert!(!passkey_rp_allowed(
        "github.io".into(),
        Caller::App {
            package_name: "a.b".into(),
            verified_domains: vec!["alice.github.io".into()]
        }
    ));
    assert!(!passkey_rp_allowed(
        "github.com".into(),
        Caller::Web {
            origin: "http://github.com".into()
        }
    ));
    assert_eq!(service_name(web("https://nid.naver.com/x")), "naver.com");
    assert_eq!(service_name(app("com.bank.app", &[])), "com.bank.app");
    assert_eq!(new_device_id().len(), 12);
    assert_eq!(
        service_keys(web("https://m.naver.com/x")),
        vec!["naver.com"]
    );
    assert_eq!(
        service_keys(app(
            "com.github.android",
            &["github.com", "http://evil.test"]
        )),
        vec!["androidapp://com.github.android", "github.com"]
    );
    assert!(service_keys(app("not a package", &[])).is_empty());
}
