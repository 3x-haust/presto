use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use presto_bridge::client::Client;
use presto_bridge::{AgentAsk, Host, SavePrompt};
use presto_core::{Item, ItemType, Vault};
use presto_local::Home;
use serde_json::{Value, json};

#[derive(Default)]
struct Mock {
    approve: AtomicBool,
    save: AtomicBool,
    asked: Mutex<Vec<AgentAsk>>,
}

impl Host for Mock {
    fn approve_agent(&self, ask: &AgentAsk) -> bool {
        self.asked.lock().unwrap().push(ask.clone());
        self.approve.load(Ordering::SeqCst)
    }
    fn ask_save(&self, _p: &SavePrompt) -> bool {
        self.save.load(Ordering::SeqCst)
    }
    fn show_unlock(&self) {}
    fn ask_passkey(&self, _p: &presto_bridge::PasskeyPrompt) -> bool {
        self.save.load(Ordering::SeqCst)
    }
}

struct Ext {
    w: UnixStream,
    r: BufReader<UnixStream>,
    n: u64,
}

impl Ext {
    fn connect(dir: &std::path::Path) -> Ext {
        let s = UnixStream::connect(presto_bridge::socket_path(dir)).unwrap();
        let mut e = Ext {
            w: s.try_clone().unwrap(),
            r: BufReader::new(s),
            n: 0,
        };
        let hello = e.call(json!({"op": "hello", "client": "extension", "browser": "test"}));
        assert_eq!(hello["ok"], true, "{hello}");
        e
    }
    fn send(&mut self, v: Value) {
        let mut l = v.to_string();
        l.push('\n');
        self.w.write_all(l.as_bytes()).unwrap();
    }
    fn read(&mut self) -> Value {
        let mut l = String::new();
        self.r.read_line(&mut l).unwrap();
        serde_json::from_str(&l).unwrap()
    }
    fn call(&mut self, mut v: Value) -> Value {
        self.n += 1;
        v["id"] = json!(self.n);
        self.send(v);
        loop {
            let m = self.read();
            if m["id"] == json!(self.n) {
                return m;
            }
        }
    }
}

fn spawn_tab(dir: std::path::PathBuf, url: &'static str) -> std::thread::JoinHandle<Option<Value>> {
    std::thread::spawn(move || {
        let mut ext = Ext::connect(&dir);
        let mut filled = None;
        loop {
            let m = ext.read();
            match m["event"].as_str() {
                Some("active-tab") => {
                    ext.send(json!({"op": "active-tab", "request": m["request"], "url": url}))
                }
                Some("fill") => {
                    let ok = m["url"] == url;
                    ext.send(json!({"op": "filled", "request": m["request"], "ok": ok}));
                    filled = Some(m);
                    break;
                }
                Some("quit") | None => break,
                _ => {}
            }
        }
        filled
    })
}

#[test]
fn app_extension_and_agent() {
    let dir = std::env::temp_dir().join(format!("presto-bridge-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    unsafe {
        std::env::set_var("PRESTO_HOME", &dir);
        std::env::set_var("PRESTO_INSECURE_TEST_STORE", "1");
    }
    let home = Home::open(None).unwrap();
    let created = Vault::create("correct horse", &home.device.device_id, 1).unwrap();
    let mut vault = created.vault;
    let mut login = Item::new(ItemType::Login, "Coupang");
    login.url = "https://wing.coupang.com".into();
    login.set("username", "seller");
    login.set("password", "s3cret-pass");
    let login_id = vault.add(login, 2).unwrap();
    let mut id_card = Item::new(ItemType::NationalId, "주민등록증");
    id_card.set("resident registration number", "900101-1234567");
    vault.add(id_card, 3).unwrap();
    home.write_new(&vault).unwrap();
    home.keep_secret_key(vault.vault_id(), &created.secret_key)
        .unwrap();
    home.keep_session(&vault, None).unwrap();

    let host = Arc::new(Mock::default());
    host.approve.store(true, Ordering::SeqCst);
    host.save.store(true, Ordering::SeqCst);
    let _server = presto_bridge::server::start(&dir, host.clone(), vec![]).unwrap();

    let mut ext = Ext::connect(&dir);
    let m = ext.call(json!({"op": "match", "url": "https://www.coupang.com/login"}));
    assert_eq!(m["items"][0]["title"], "Coupang");
    assert!(!m.to_string().contains("s3cret"));
    let f = ext.call(json!({"op": "fill", "item": login_id, "url": "https://wing.coupang.com/"}));
    assert_eq!(f["fields"]["password"], "s3cret-pass");
    assert_eq!(f["designations"]["password"], "password");
    let bad =
        ext.call(json!({"op": "fill", "item": login_id, "url": "https://coupang.com.evil.test/"}));
    assert_eq!(bad["code"], "other-site");
    let saved = ext.call(json!({"op": "save", "url": "https://naver.com/login", "username": "me", "password": "pw1"}));
    assert!(saved["saved"].is_string(), "{saved}");
    let again = ext.call(json!({"op": "save", "url": "https://naver.com/login", "username": "me", "password": "pw1"}));
    assert_eq!(again["unchanged"], true);
    let made = ext.call(json!({"op": "passkey-create", "origin": "https://github.com", "rpId": "github.com", "userHandle": "dXNlci0x", "userName": "octo", "displayName": "Octo"}));
    assert_eq!(made["ok"], true, "{made}");
    let cred = made["credentialId"].as_str().unwrap().to_owned();
    let again = ext.call(json!({"op": "passkey-create", "origin": "https://github.com", "rpId": "github.com", "userHandle": "dXNlci0x", "userName": "octo", "exclude": [cred]}));
    assert_eq!(again["code"], "exists");
    let evil = ext.call(json!({"op": "passkey-list", "origin": "https://github.com.evil.test", "rpId": "github.com"}));
    assert_eq!(evil["code"], "other-site");
    let list = ext.call(
        json!({"op": "passkey-list", "origin": "https://gist.github.com", "rpId": "github.com"}),
    );
    assert_eq!(list["passkeys"][0]["credentialId"], cred.as_str());
    assert!(!list.to_string().contains("\"key\""));
    let cdh = {
        use sha2::Digest;
        presto_core::crypto::b64(&sha2::Sha256::digest(b"client data"))
    };
    let got = ext.call(json!({"op": "passkey-get", "origin": "https://github.com", "rpId": "github.com", "credentialId": cred, "clientDataHash": cdh}));
    assert_eq!(got["userHandle"], "dXNlci0x");
    {
        use p256::ecdsa::signature::Verifier;
        use p256::pkcs8::DecodePublicKey;
        let b = |k: &str, v: &Value| presto_core::crypto::unb64(v[k].as_str().unwrap()).unwrap();
        let vk = p256::ecdsa::VerifyingKey::from_public_key_der(&b("publicKey", &made)).unwrap();
        let mut signed = b("authenticatorData", &got);
        signed.extend_from_slice(&presto_core::crypto::unb64(&cdh).unwrap());
        let sig = p256::ecdsa::DerSignature::try_from(b("signature", &got).as_slice()).unwrap();
        vk.verify(&signed, &sig).unwrap();
    }
    let cli_only = ext.call(json!({"op": "agent-fill", "item": "Coupang"}));
    assert_eq!(cli_only["code"], "denied");
    drop(ext);

    let tab = spawn_tab(dir.clone(), "https://wing.coupang.com/vendor/login");
    std::thread::sleep(std::time::Duration::from_millis(100));
    let mut cli = Client::connect(&dir, Some("Claude")).unwrap();
    let reply = cli
        .call(json!({"op": "agent-fill", "item": "coupang", "why": "check orders"}))
        .unwrap();
    assert_eq!(reply["filled"], true);
    assert!(
        !reply.to_string().contains("s3cret"),
        "values never reach the agent"
    );
    let filled = tab.join().unwrap().expect("the tab was filled");
    assert_eq!(filled["fields"]["password"], "s3cret-pass");
    let asked = host.asked.lock().unwrap().clone();
    assert_eq!(asked[0].agent, "Claude");
    assert_eq!(asked[0].why.as_deref(), Some("check orders"));
    let log = presto_local::activity::read(&home).unwrap();
    assert!(log.iter().any(|e| e.by == "Claude"
        && e.action == "fill"
        && e.why.as_deref() == Some("check orders")));

    let tab = spawn_tab(dir.clone(), "https://evil.test/");
    std::thread::sleep(std::time::Duration::from_millis(100));
    let err = cli
        .call(json!({"op": "agent-fill", "item": "coupang"}))
        .unwrap_err()
        .to_string();
    assert!(err.contains("other-site"), "{err}");
    drop(tab);

    let err = cli
        .call(json!({"op": "agent-fill", "item": "주민등록증"}))
        .unwrap_err()
        .to_string();
    assert!(err.contains("never"), "{err}");
    host.approve.store(false, Ordering::SeqCst);
    let err = cli
        .call(json!({"op": "agent-fill", "item": "coupang"}))
        .unwrap_err()
        .to_string();
    assert!(err.contains("denied"), "{err}");

    let other = dir.join("strict");
    std::fs::create_dir_all(&other).unwrap();
    let _strict =
        presto_bridge::server::start(&other, host.clone(), vec!["/bin/ls".into()]).unwrap();
    let s = UnixStream::connect(presto_bridge::socket_path(&other)).unwrap();
    let mut w = s.try_clone().unwrap();
    w.write_all(b"{\"id\":1,\"op\":\"hello\",\"client\":\"extension\"}\n")
        .unwrap();
    let mut line = String::new();
    BufReader::new(s).read_line(&mut line).unwrap();
    assert!(line.contains("denied"), "{line}");

    let _ = std::fs::remove_dir_all(&dir);
}
