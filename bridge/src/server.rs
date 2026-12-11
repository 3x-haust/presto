use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{Context, Result};
use presto_core::site::{self, Fill};
use presto_core::{Access, Item, ItemType, Vault, crypto, generator, passkey};
use presto_local::{Home, activity, now_ms};
use serde_json::{Value, json};

use crate::{AgentAsk, Fail, Host, PasskeyPrompt, SavePrompt, fill_payload};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Unknown,
    Extension,
    Cli,
}

struct Conn {
    kind: Kind,
    trusted: bool,
    agent: Option<String>,
    writer: Arc<Mutex<UnixStream>>,
}

struct Inner {
    host: Arc<dyn Host>,
    trusted: Vec<PathBuf>,
    conns: Mutex<HashMap<u64, Conn>>,
    pending: Mutex<HashMap<u64, Sender<(u64, Value)>>>,
    next: AtomicU64,
}

#[derive(Clone)]
pub struct Server {
    inner: Arc<Inner>,
    path: PathBuf,
}

pub fn start(home_dir: &Path, host: Arc<dyn Host>, trusted: Vec<PathBuf>) -> Result<Server> {
    let path = crate::socket_path(home_dir);
    if path.exists() {
        if UnixStream::connect(&path).is_ok() {
            anyhow::bail!("Presto is already running");
        }
        std::fs::remove_file(&path)?;
    }
    let listener =
        UnixListener::bind(&path).with_context(|| format!("listening on {}", path.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600))?;
    }
    let trusted = trusted
        .into_iter()
        .filter_map(|p| std::fs::canonicalize(p).ok())
        .collect();
    let server = Server {
        inner: Arc::new(Inner {
            host,
            trusted,
            conns: Mutex::new(HashMap::new()),
            pending: Mutex::new(HashMap::new()),
            next: AtomicU64::new(1),
        }),
        path,
    };
    let s = server.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let s = s.clone();
            std::thread::spawn(move || s.serve(stream));
        }
    });
    Ok(server)
}

fn send(writer: &Arc<Mutex<UnixStream>>, v: &Value) -> bool {
    let mut line = serde_json::to_string(v).unwrap_or_default();
    line.push('\n');
    let mut w = writer.lock().unwrap_or_else(|e| e.into_inner());
    w.write_all(line.as_bytes()).is_ok()
}

fn ok(id: &Value, mut body: Value) -> Value {
    body["id"] = id.clone();
    body["ok"] = json!(true);
    body
}

fn now_secs() -> u64 {
    now_ms() / 1000
}

impl Server {
    pub fn socket(&self) -> &Path {
        &self.path
    }

    pub fn broadcast(&self, event: Value) -> usize {
        let conns = self.inner.conns.lock().unwrap_or_else(|e| e.into_inner());
        conns
            .values()
            .filter(|c| c.kind == Kind::Extension)
            .filter(|c| send(&c.writer, &event))
            .count()
    }

    fn serve(&self, stream: UnixStream) {
        let conn_id = self.inner.next.fetch_add(1, Ordering::Relaxed);
        let peer = crate::peer::exe_of(&stream);
        let trusted = (self.inner.trusted.is_empty()
            || peer
                .as_ref()
                .is_some_and(|p| self.inner.trusted.contains(p)))
            && crate::peer::signature_ok(&stream);
        let Ok(write_half) = stream.try_clone() else {
            return;
        };
        let writer = Arc::new(Mutex::new(write_half));
        self.inner
            .conns
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(
                conn_id,
                Conn {
                    kind: Kind::Unknown,
                    trusted,
                    agent: None,
                    writer: writer.clone(),
                },
            );
        let reader = BufReader::new(stream);
        for line in reader.lines() {
            let Ok(line) = line else { break };
            if line.trim().is_empty() {
                continue;
            }
            let msg: Value = match serde_json::from_str(&line) {
                Ok(v) => v,
                Err(_) => {
                    send(
                        &writer,
                        &json!({"id": null, "ok": false, "code": "bad-request", "error": "not JSON"}),
                    );
                    continue;
                }
            };
            if let Some(req) = msg.get("request").and_then(Value::as_u64) {
                let waiting = self
                    .inner
                    .pending
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .get(&req)
                    .cloned();
                if let Some(tx) = waiting {
                    let _ = tx.send((conn_id, msg));
                }
                continue;
            }
            let id = msg.get("id").cloned().unwrap_or(Value::Null);
            let reply = match self.handle(conn_id, &msg) {
                Ok(body) => ok(&id, body),
                Err(f) => f.reply(&id),
            };
            if !send(&writer, &reply) {
                break;
            }
        }
        self.inner
            .conns
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&conn_id);
    }

    fn conn<T>(&self, conn_id: u64, f: impl FnOnce(&mut Conn) -> T) -> Option<T> {
        self.inner
            .conns
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get_mut(&conn_id)
            .map(f)
    }

    fn handle(&self, conn_id: u64, msg: &Value) -> Result<Value, Fail> {
        let op = msg.get("op").and_then(Value::as_str).unwrap_or("");
        let s = |k: &str| msg.get(k).and_then(Value::as_str).map(str::to_owned);
        let (kind, trusted, agent) = self
            .conn(conn_id, |c| (c.kind, c.trusted, c.agent.clone()))
            .ok_or_else(|| Fail::new("bad-request", "gone"))?;
        if op != "hello" && kind == Kind::Unknown {
            return Err(Fail::new("bad-request", "say hello first"));
        }
        match op {
            "hello" => {
                let client = match s("client").as_deref() {
                    Some("extension") => Kind::Extension,
                    Some("cli") => Kind::Cli,
                    _ => return Err(Fail::new("bad-request", "client is extension or cli")),
                };
                if client == Kind::Extension && !trusted {
                    return Err(Fail::new(
                        "denied",
                        "only the Presto browser bridge may connect as the extension",
                    ));
                }
                let agent = s("agent").filter(|a| !a.trim().is_empty());
                self.conn(conn_id, |c| {
                    c.kind = client;
                    c.agent = agent;
                });
                Ok(json!({ "app": env!("CARGO_PKG_VERSION"), "locked": self.vault().is_err() }))
            }
            "status" => {
                let home = Home::open(None).map_err(Fail::from)?;
                let doc = home.read_doc().ok();
                Ok(json!({
                    "locked": self.vault().is_err(),
                    "vaultId": doc.as_ref().map(|d| d.vault_id().to_owned()),
                    "items": doc.as_ref().map(|d| d.live_ids().count()),
                }))
            }
            "show-unlock" => {
                self.inner.host.show_unlock();
                Ok(json!({}))
            }
            "app" => {
                self.need(kind, Kind::Cli)?;
                let action =
                    s("action").ok_or_else(|| Fail::new("bad-request", "action is missing"))?;
                let args = msg.get("args").cloned().unwrap_or(Value::Null);
                self.inner.host.app(&action, &args, agent.as_deref())
            }
            "lock" => {
                let home = Home::open(None).map_err(Fail::from)?;
                if let Ok(doc) = home.read_doc() {
                    home.end_session(doc.vault_id()).map_err(Fail::from)?;
                }
                self.broadcast(json!({"event": "locked"}));
                self.inner.host.changed();
                Ok(json!({}))
            }
            "match" | "search" => {
                self.need(kind, Kind::Extension)?;
                let vault = self.vault()?;
                let url = s("url").unwrap_or_default();
                let query = s("query").unwrap_or_default().to_lowercase();
                let mut items = Vec::new();
                for (id, item) in vault.items() {
                    let Ok(item) = item else { continue };
                    let hit = if op == "match" {
                        !item.sites().is_empty() && site::fills_on(&item, &url) == Fill::Ok
                    } else {
                        query.is_empty()
                            || item.title.to_lowercase().contains(&query)
                            || item
                                .sites()
                                .iter()
                                .any(|x| x.to_lowercase().contains(&query))
                    };
                    if hit {
                        items.push(summary(&id, &item));
                    }
                }
                Ok(json!({ "items": items }))
            }
            "fill" => {
                self.need(kind, Kind::Extension)?;
                let vault = self.vault()?;
                let id = s("item").ok_or_else(|| Fail::new("bad-request", "item is missing"))?;
                let url = s("url").unwrap_or_default();
                let item = vault.get(&id)?;
                check_site(&item, &url)?;
                let home = Home::open(None).map_err(Fail::from)?;
                let _ = activity::note(&home, "you", &id, &item.title, "fill", None);
                Ok(fill_payload(&item, now_secs()))
            }
            "generate" => {
                self.need(kind, Kind::Extension)?;
                let p = generator::password(&Default::default())?;
                Ok(json!({ "password": p.as_str() }))
            }
            "save" => {
                self.need(kind, Kind::Extension)?;
                self.save(msg)
            }
            "passkey-list" => {
                self.need(kind, Kind::Extension)?;
                self.passkey_list(msg)
            }
            "passkey-create" => {
                self.need(kind, Kind::Extension)?;
                self.passkey_create(msg)
            }
            "passkey-get" => {
                self.need(kind, Kind::Extension)?;
                self.passkey_get(msg)
            }
            "agent-fill" => {
                self.need(kind, Kind::Cli)?;
                self.agent_fill(msg, agent.unwrap_or_else(|| "An agent".into()))
            }
            _ => Err(Fail::new("bad-request", format!("unknown op {op}"))),
        }
    }

    fn need(&self, kind: Kind, want: Kind) -> Result<(), Fail> {
        if kind == want {
            Ok(())
        } else {
            Err(Fail::new("denied", "this client may not do that"))
        }
    }

    fn vault(&self) -> Result<Vault, Fail> {
        let home = Home::open(None).map_err(Fail::from)?;
        home.unlocked()
            .map_err(|e| Fail::new("locked", format!("{e:#}")))
    }

    fn save(&self, msg: &Value) -> Result<Value, Fail> {
        let s = |k: &str| msg.get(k).and_then(Value::as_str).unwrap_or("").to_owned();
        let url = s("url");
        let username = s("username");
        let password = zeroize::Zeroizing::new(s("password"));
        if password.is_empty() {
            return Err(Fail::new("bad-request", "no password to save"));
        }
        site::page(&url).ok_or_else(|| Fail::new("bad-request", "not a web page"))?;
        let mut vault = self.vault()?;
        let mut existing = None;
        for (id, item) in vault.items() {
            let Ok(item) = item else { continue };
            if item.kind != ItemType::Login || site::fills_on(&item, &url) != Fill::Ok {
                continue;
            }
            let user = item
                .user_field()
                .and_then(|k| item.fields.get(k))
                .cloned()
                .unwrap_or_default();
            if user == username {
                existing = Some((id, item));
                break;
            }
        }
        if let Some((id, item)) = &existing
            && item
                .password_field()
                .and_then(|k| item.fields.get(k))
                .is_some_and(|p| *p == *password)
        {
            return Ok(json!({ "saved": id, "unchanged": true }));
        }
        let title = {
            let t = s("title");
            if t.is_empty() {
                site::registrable(&url).unwrap_or_else(|| url.clone())
            } else {
                t
            }
        };
        let prompt = SavePrompt {
            url: url.clone(),
            title: existing
                .as_ref()
                .map(|(_, i)| i.title.clone())
                .unwrap_or_else(|| title.clone()),
            username: username.clone(),
            update: existing.as_ref().map(|(id, _)| id.clone()),
        };
        if !self.inner.host.ask_save(&prompt) {
            return Ok(json!({ "declined": true }));
        }
        let home = Home::open(None).map_err(Fail::from)?;
        let now = now_ms();
        let id = match existing {
            Some((id, mut item)) => {
                item.set_password(password.as_str(), now);
                vault.update(&id, item, now)?;
                id
            }
            None => {
                let mut item = Item::new(ItemType::Login, title);
                let scheme = if url.starts_with("http://") {
                    "http"
                } else {
                    "https"
                };
                item.url = format!("{scheme}://{}", url::host_of(&url));
                if !username.is_empty() {
                    item.set("username", username);
                }
                item.set("password", password.as_str());
                vault.add(item, now)?
            }
        };
        home.save(&mut vault).map_err(Fail::from)?;
        let title = vault.get(&id).map(|i| i.title.clone()).unwrap_or_default();
        let _ = activity::note(&home, "you", &id, &title, "save", None);
        self.inner.host.changed();
        Ok(json!({ "saved": id }))
    }

    fn rp(&self, msg: &Value) -> Result<String, Fail> {
        let rp = msg
            .get("rpId")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_lowercase();
        let origin = msg.get("origin").and_then(Value::as_str).unwrap_or("");
        if !passkey::rp_id_ok(&rp, origin) {
            return Err(Fail::new(
                "other-site",
                "this page may not use passkeys for that site",
            ));
        }
        Ok(rp)
    }

    fn passkey_list(&self, msg: &Value) -> Result<Value, Fail> {
        let rp = self.rp(msg)?;
        let allow = b64_list(msg, "allow");
        let vault = self.vault()?;
        let mut out = Vec::new();
        for (id, item) in vault.items() {
            let Ok(item) = item else { continue };
            for p in item.passkeys.iter().filter(|p| p.rp_id == rp) {
                if allow.is_empty() || allow.contains(&p.credential_id) {
                    out.push(json!({
                        "item": id,
                        "title": item.title,
                        "credentialId": p.credential_id,
                        "userName": p.user_name,
                        "displayName": p.display_name,
                    }));
                }
            }
        }
        Ok(json!({ "passkeys": out }))
    }

    fn passkey_create(&self, msg: &Value) -> Result<Value, Fail> {
        let rp = self.rp(msg)?;
        let s = |k: &str| msg.get(k).and_then(Value::as_str).unwrap_or("").to_owned();
        let user_handle = crypto::unb64(&s("userHandle"))
            .map_err(|_| Fail::new("bad-request", "userHandle is not base64url"))?;
        let user_name = s("userName");
        let exclude = b64_list(msg, "exclude");
        let mut vault = self.vault()?;
        let mut target = None;
        for (id, item) in vault.items() {
            let Ok(item) = item else { continue };
            if item
                .passkeys
                .iter()
                .any(|p| exclude.contains(&p.credential_id))
            {
                return Err(Fail::new(
                    "exists",
                    format!("\"{}\" already has a passkey for this site", item.title),
                ));
            }
            let site_ok = site::fills_on(&item, &format!("https://{rp}/")) == Fill::Ok;
            let user = item
                .user_field()
                .and_then(|k| item.fields.get(k))
                .cloned()
                .unwrap_or_default();
            if target.is_none()
                && item.kind == ItemType::Login
                && site_ok
                && (user.is_empty() || user == user_name)
            {
                target = Some((id, item));
            }
        }
        let title = target
            .as_ref()
            .map(|(_, i)| i.title.clone())
            .unwrap_or_else(|| {
                site::registrable(&format!("https://{rp}/")).unwrap_or_else(|| rp.clone())
            });
        let prompt = PasskeyPrompt {
            create: true,
            rp_id: rp.clone(),
            user_name: user_name.clone(),
            title: title.clone(),
        };
        if !self.inner.host.ask_passkey(&prompt) {
            return Err(Fail::new("denied", "the person did not allow it"));
        }
        let now = now_ms();
        let reg = passkey::create(&rp, &user_handle, &user_name, &s("displayName"), now)?;
        let id = match target {
            Some((id, mut item)) => {
                if item.user_field().is_none() && !user_name.is_empty() {
                    item.set("username", user_name.as_str());
                }
                item.passkeys.push(reg.passkey.clone());
                vault.update(&id, item, now)?;
                id
            }
            None => {
                let mut item = Item::new(ItemType::Login, title);
                item.url = format!("https://{rp}");
                if !user_name.is_empty() {
                    item.set("username", user_name.as_str());
                }
                item.passkeys.push(reg.passkey.clone());
                vault.add(item, now)?
            }
        };
        let home = Home::open(None).map_err(Fail::from)?;
        home.save(&mut vault).map_err(Fail::from)?;
        let title = vault.get(&id).map(|i| i.title.clone()).unwrap_or_default();
        let _ = activity::note(&home, "you", &id, &title, "passkey-create", None);
        self.inner.host.changed();
        Ok(json!({
            "item": id,
            "credentialId": crypto::b64(&reg.credential_id),
            "attestationObject": crypto::b64(&reg.attestation_object),
            "authenticatorData": crypto::b64(&reg.authenticator_data),
            "publicKey": crypto::b64(&reg.public_key_spki),
            "publicKeyAlgorithm": -7,
            "transports": ["internal", "hybrid"],
        }))
    }

    fn passkey_get(&self, msg: &Value) -> Result<Value, Fail> {
        let rp = self.rp(msg)?;
        let cred = msg
            .get("credentialId")
            .and_then(Value::as_str)
            .ok_or_else(|| Fail::new("bad-request", "credentialId is missing"))?;
        let hash = crypto::unb64(
            msg.get("clientDataHash")
                .and_then(Value::as_str)
                .unwrap_or(""),
        )
        .map_err(|_| Fail::new("bad-request", "clientDataHash is not base64url"))?;
        let vault = self.vault()?;
        let mut found = None;
        for (id, item) in vault.items() {
            let Ok(item) = item else { continue };
            if let Some(p) = item
                .passkeys
                .iter()
                .find(|p| p.credential_id == cred && p.rp_id == rp)
            {
                found = Some((id, item.title.clone(), p.clone()));
                break;
            }
        }
        let (id, title, pk) =
            found.ok_or_else(|| Fail::new("not-found", "no such passkey for this site"))?;
        let prompt = PasskeyPrompt {
            create: false,
            rp_id: rp,
            user_name: pk.user_name.clone(),
            title: title.clone(),
        };
        if !self.inner.host.ask_passkey(&prompt) {
            return Err(Fail::new("denied", "the person did not allow it"));
        }
        let a = passkey::assert(&pk, &hash, true)?;
        if let Ok(home) = Home::open(None) {
            let _ = activity::note(&home, "you", &id, &title, "passkey-use", None);
        }
        Ok(json!({
            "credentialId": crypto::b64(&a.credential_id),
            "authenticatorData": crypto::b64(&a.authenticator_data),
            "signature": crypto::b64(&a.signature),
            "userHandle": crypto::b64(&a.user_handle),
        }))
    }

    fn agent_fill(&self, msg: &Value, agent: String) -> Result<Value, Fail> {
        let query = msg
            .get("item")
            .and_then(Value::as_str)
            .ok_or_else(|| Fail::new("bad-request", "item is missing"))?;
        let why = msg.get("why").and_then(Value::as_str).map(str::to_owned);
        let (id, item) = match self.vault() {
            Ok(vault) => {
                let id = vault.find(query)?;
                let item = vault.get(&id)?;
                (id, item)
            }
            Err(f) => {
                let home = Home::open(None).map_err(Fail::from)?;
                match home.always_item(query).map_err(Fail::from)? {
                    Some(hit) => hit,
                    None => {
                        self.inner.host.show_unlock();
                        return Err(f);
                    }
                }
            }
        };
        if item.access_for(Access::Unlocked) == Access::Never {
            return Err(Fail::new(
                "never",
                format!("agents may not use \"{}\"", item.title),
            ));
        }
        let ask = AgentAsk {
            agent: agent.clone(),
            item: id.clone(),
            title: item.title.clone(),
            why: why.clone(),
        };
        if !self.inner.host.approve_agent(&ask) {
            return Err(Fail::new("denied", "the person did not allow it"));
        }
        let req = self.inner.next.fetch_add(1, Ordering::Relaxed);
        let (tx, rx) = channel();
        self.inner
            .pending
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(req, tx);
        let result = (|| {
            let listening = self.broadcast(json!({ "event": "active-tab", "request": req }));
            let mut target = None;
            let deadline = std::time::Instant::now() + Duration::from_secs(4);
            let mut last = Fill::OtherSite;
            let mut answers = 0;
            while target.is_none() && answers < listening {
                let left = deadline.saturating_duration_since(std::time::Instant::now());
                let Ok((conn, m)) = rx.recv_timeout(left) else {
                    break;
                };
                if m.get("op").and_then(Value::as_str) != Some("active-tab") {
                    continue;
                }
                answers += 1;
                let url = m
                    .get("url")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_owned();
                last = site::fills_on(&item, &url);
                if last == Fill::Ok {
                    target = Some((conn, url));
                }
            }
            let Some((conn, url)) = target else {
                return Err(match (answers, last) {
                    (0, _) => Fail::new(
                        "no-browser",
                        "no browser with the Presto extension answered",
                    ),
                    (_, Fill::NoSite) => Fail::new(
                        "no-site",
                        format!("\"{}\" has no website saved", item.title),
                    ),
                    (_, Fill::Insecure) => Fail::new("insecure", "the page is not https"),
                    _ => Fail::new(
                        "other-site",
                        format!("the open tab is not a site of \"{}\"", item.title),
                    ),
                });
            };
            let writer = self
                .conn(conn, |c| c.writer.clone())
                .ok_or_else(|| Fail::new("no-browser", "the browser went away"))?;
            let mut event = fill_payload(&item, now_secs());
            event["event"] = json!("fill");
            event["request"] = json!(req);
            event["url"] = json!(url);
            send(&writer, &event);
            let filled = loop {
                match rx.recv_timeout(Duration::from_secs(10)) {
                    Ok((_, m)) if m.get("op").and_then(Value::as_str) == Some("filled") => {
                        break m.get("ok").and_then(Value::as_bool).unwrap_or(false);
                    }
                    Ok(_) => continue,
                    Err(_) => {
                        return Err(Fail::new("timeout", "the browser did not confirm the fill"));
                    }
                }
            };
            if !filled {
                return Err(Fail::new(
                    "other-site",
                    "the tab changed before it could be filled",
                ));
            }
            Ok(url)
        })();
        self.inner
            .pending
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&req);
        let url = result?;
        if let Ok(home) = Home::open(None) {
            let _ = activity::note(&home, &agent, &id, &item.title, "fill", why.as_deref());
        }
        Ok(json!({ "filled": true, "url": url, "title": item.title }))
    }
}

fn b64_list(msg: &Value, key: &str) -> Vec<String> {
    msg.get(key)
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

fn summary(id: &str, item: &Item) -> Value {
    json!({
        "id": id,
        "title": item.title,
        "type": item.kind.name(),
        "username": if item.kind.sensitive() { None } else { item.user_field().and_then(|k| item.fields.get(k)).cloned() },
        "totp": item.totp.is_some(),
        "sites": item.sites(),
    })
}

fn check_site(item: &Item, url: &str) -> Result<(), Fail> {
    match site::fills_on(item, url) {
        Fill::Ok => Ok(()),
        Fill::NoSite => Err(Fail::new(
            "no-site",
            format!("add a website to \"{}\" before filling it", item.title),
        )),
        Fill::Insecure => Err(Fail::new("insecure", "this page is not https")),
        Fill::OtherSite => Err(Fail::new(
            "other-site",
            format!("\"{}\" is not for this site", item.title),
        )),
    }
}

mod url {
    pub fn host_of(url: &str) -> String {
        url.split("://")
            .nth(1)
            .unwrap_or(url)
            .split(['/', '?', '#'])
            .next()
            .unwrap_or("")
            .split('@')
            .next_back()
            .unwrap_or("")
            .to_owned()
    }
}
