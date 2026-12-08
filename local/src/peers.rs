use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use presto_core::crypto::{self, KEY_LEN, b64, unb64};
use presto_core::{Doc, sync};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use zeroize::Zeroizing;

use crate::home::{Home, now_ms, write_private};
use crate::store::Store;

pub const PORT: u16 = 47823;

pub fn port() -> u16 {
    std::env::var("PRESTO_PEER_PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(PORT)
}
const MAX_FRAME: usize = 64 << 20;
const OFFER_MS: u64 = 10 * 60_000;
const OFFER_TRIES: u32 = 5;
const CODE_PREFIX: &str = "presto-pair:";
const MAX_CONNECTIONS: usize = 8;

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Peer {
    pub device: String,
    pub name: String,
    #[serde(default)]
    pub addrs: Vec<String>,
    #[serde(default)]
    pub serves: bool,
    #[serde(default)]
    pub last_sync: Option<u64>,
}

fn list_path(dir: &Path) -> PathBuf {
    dir.join("peers.json")
}

pub fn root(dir: &Path) -> PathBuf {
    dir.join("peers")
}

fn key_account(device: &str) -> String {
    format!("peer:{device}")
}

pub fn list(dir: &Path) -> Vec<Peer> {
    std::fs::read_to_string(list_path(dir))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

fn save_list(dir: &Path, peers: &[Peer]) -> Result<()> {
    write_private(
        &list_path(dir),
        serde_json::to_string_pretty(peers)?.as_bytes(),
    )
}

fn upsert(dir: &Path, peer: Peer) -> Result<()> {
    let mut all = list(dir);
    all.retain(|p| p.device != peer.device);
    all.push(peer);
    save_list(dir, &all)
}

fn touch(dir: &Path, device: &str, addr: Option<String>) {
    let mut all = list(dir);
    if let Some(p) = all.iter_mut().find(|p| p.device == device) {
        p.last_sync = Some(now_ms());
        if let Some(a) = addr {
            p.addrs.retain(|x| x != &a);
            p.addrs.insert(0, a);
            p.addrs.truncate(4);
        }
        let _ = save_list(dir, &all);
    }
}

pub fn forget(home: &Home, device: &str) -> Result<()> {
    let mut all = list(&home.dir);
    all.retain(|p| p.device != device);
    save_list(&home.dir, &all)?;
    home.store.delete(&key_account(device))?;
    if let Ok(doc) = home.read_doc() {
        let _ = std::fs::remove_file(sync::device_file(&root(&home.dir), doc.vault_id(), device));
    }
    Ok(())
}

pub fn forget_all(home: &Home) -> Result<()> {
    for p in list(&home.dir) {
        home.store.delete(&key_account(&p.device))?;
    }
    let _ = std::fs::remove_file(list_path(&home.dir));
    let _ = std::fs::remove_dir_all(root(&home.dir));
    Ok(())
}

fn peer_key(store: &Store, device: &str) -> Result<Option<Zeroizing<[u8; KEY_LEN]>>> {
    Ok(store.get(&key_account(device))?.and_then(|raw| {
        <[u8; KEY_LEN]>::try_from(raw.as_slice())
            .ok()
            .map(Zeroizing::new)
    }))
}

pub fn device_name() -> String {
    if let Some(p) = crate::platform::get()
        && let Some(n) = p.device_name()
    {
        return n;
    }
    #[cfg(target_os = "macos")]
    if let Ok(out) = std::process::Command::new("scutil")
        .args(["--get", "ComputerName"])
        .output()
    {
        let name = String::from_utf8_lossy(&out.stdout).trim().to_owned();
        if !name.is_empty() {
            return name;
        }
    }
    std::env::var("HOSTNAME").unwrap_or_else(|_| "Computer".into())
}

pub fn local_ipv4() -> Option<Ipv4Addr> {
    let s = UdpSocket::bind(("0.0.0.0", 0)).ok()?;
    s.connect(("192.0.2.1", 9)).ok()?;
    match s.local_addr().ok()?.ip() {
        IpAddr::V4(ip) if !ip.is_loopback() && !ip.is_unspecified() => Some(ip),
        _ => None,
    }
}

fn send(stream: &mut TcpStream, v: &Value) -> Result<()> {
    let body = serde_json::to_vec(v)?;
    stream.write_all(&(body.len() as u32).to_be_bytes())?;
    stream.write_all(&body)?;
    stream.flush()?;
    Ok(())
}

fn recv(stream: &mut TcpStream) -> Result<Value> {
    let mut len = [0u8; 4];
    stream.read_exact(&mut len)?;
    let len = u32::from_be_bytes(len) as usize;
    if len > MAX_FRAME {
        bail!("message too large");
    }
    let mut body = vec![0u8; len];
    stream.read_exact(&mut body)?;
    Ok(serde_json::from_slice(&body)?)
}

fn pair_key(token: &[u8]) -> Zeroizing<[u8; KEY_LEN]> {
    crypto::hkdf(token, b"presto", "presto pair v1")
}

fn field<'a>(v: &'a Value, k: &str) -> Result<&'a str> {
    v[k].as_str().ok_or_else(|| anyhow!("missing {k}"))
}

pub struct Code {
    pub addrs: Vec<String>,
    pub port: u16,
    pub token: Zeroizing<Vec<u8>>,
    pub name: String,
}

pub fn parse_code(text: &str) -> Result<Code> {
    let raw = text.trim();
    let body = raw
        .strip_prefix(CODE_PREFIX)
        .ok_or_else(|| anyhow!("this is not a Presto pairing code"))?;
    let json = unb64(body).map_err(|_| anyhow!("this pairing code is damaged"))?;
    let v: Value =
        serde_json::from_slice(&json).map_err(|_| anyhow!("this pairing code is damaged"))?;
    let token = unb64(field(&v, "t")?).map_err(|_| anyhow!("this pairing code is damaged"))?;
    if token.len() != 32 {
        bail!("this pairing code is damaged");
    }
    Ok(Code {
        addrs: v["a"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str().map(str::to_owned))
                    .collect()
            })
            .unwrap_or_default(),
        port: v["p"].as_u64().unwrap_or(PORT as u64) as u16,
        token: Zeroizing::new(token),
        name: v["n"].as_str().unwrap_or_default().to_owned(),
    })
}

struct Offer {
    token: Zeroizing<Vec<u8>>,
    expires: u64,
    tries: u32,
}

pub type Notify = Arc<dyn Fn(&str, Value) + Send + Sync>;

pub struct Server {
    dir: PathBuf,
    offer: Mutex<Option<Offer>>,
    running: AtomicBool,
    busy: AtomicUsize,
    notify: Notify,
}

impl Server {
    pub fn new(dir: PathBuf, notify: Notify) -> Arc<Server> {
        Arc::new(Server {
            dir,
            offer: Mutex::new(None),
            running: AtomicBool::new(false),
            busy: AtomicUsize::new(0),
            notify,
        })
    }

    pub fn ensure_running(self: &Arc<Self>) -> Result<()> {
        if self.running.swap(true, Ordering::SeqCst) {
            return Ok(());
        }
        let listener = match TcpListener::bind(("0.0.0.0", port())) {
            Ok(l) => l,
            Err(e) => {
                self.running.store(false, Ordering::SeqCst);
                return Err(anyhow!("could not listen on port {}: {e}", port()));
            }
        };
        let me = self.clone();
        std::thread::spawn(move || {
            for conn in listener.incoming() {
                let Ok(stream) = conn else { continue };
                if me.busy.fetch_add(1, Ordering::SeqCst) >= MAX_CONNECTIONS {
                    me.busy.fetch_sub(1, Ordering::SeqCst);
                    continue;
                }
                let me = me.clone();
                std::thread::spawn(move || {
                    let _ = me.handle(stream);
                    me.busy.fetch_sub(1, Ordering::SeqCst);
                });
            }
        });
        Ok(())
    }

    pub fn start_if_paired(self: &Arc<Self>) {
        if list(&self.dir).iter().any(|p| !p.serves) {
            let _ = self.ensure_running();
        }
    }

    pub fn offer(self: &Arc<Self>) -> Result<Value> {
        self.ensure_running()?;
        let ip = local_ipv4().ok_or_else(|| anyhow!("this computer is not on a network"))?;
        let token = Zeroizing::new(crypto::random::<32>().to_vec());
        let expires = now_ms() + OFFER_MS;
        let name = device_name();
        let code = format!(
            "{CODE_PREFIX}{}",
            b64(
                json!({ "a": [ip.to_string()], "p": port(), "t": b64(&token), "n": name })
                    .to_string()
                    .as_bytes()
            )
        );
        *self.offer.lock().unwrap() = Some(Offer {
            token,
            expires,
            tries: 0,
        });
        Ok(json!({ "code": code, "expires": expires, "address": ip.to_string() }))
    }

    pub fn cancel(&self) {
        *self.offer.lock().unwrap() = None;
    }

    fn handle(&self, mut stream: TcpStream) -> Result<()> {
        stream.set_read_timeout(Some(Duration::from_secs(20)))?;
        stream.set_write_timeout(Some(Duration::from_secs(20)))?;
        let hello = recv(&mut stream)?;
        match field(&hello, "kind")? {
            "pair" => self.pair(&mut stream, &hello),
            "sync" => self.sync(&mut stream, &hello),
            _ => bail!("unknown request"),
        }
    }

    fn pair(&self, stream: &mut TcpStream, hello: &Value) -> Result<()> {
        let key = {
            let mut slot = self.offer.lock().unwrap();
            let Some(offer) = slot.as_mut() else {
                bail!("no pairing offer");
            };
            if now_ms() > offer.expires {
                *slot = None;
                bail!("pairing offer expired");
            }
            let key = pair_key(&offer.token);
            let body = match crypto::open(&key, field(hello, "body")?, "presto pair hello") {
                Ok(b) => b,
                Err(_) => {
                    offer.tries += 1;
                    if offer.tries >= OFFER_TRIES {
                        *slot = None;
                    }
                    bail!("wrong pairing key");
                }
            };
            *slot = None;
            (key, body)
        };
        let (key, body) = key;
        let who: Value = serde_json::from_slice(&body)?;
        let device = field(&who, "device")?.to_owned();
        let name = field(&who, "name")?.to_owned();
        let home = Home::open_in(self.dir.clone(), None)?;
        let doc_json = std::fs::read_to_string(home.vault_path()).context("no vault here")?;
        let doc = Doc::from_json(&doc_json)?;
        let sk = home
            .secret_key(doc.vault_id())?
            .ok_or_else(|| anyhow!("no secret key on this computer"))?;
        let peer_key = crypto::random_key();
        home.store.set(&key_account(&device), peer_key.as_ref())?;
        upsert(
            &self.dir,
            Peer {
                device: device.clone(),
                name: name.clone(),
                addrs: vec![],
                serves: false,
                last_sync: Some(now_ms()),
            },
        )?;
        let reply = Zeroizing::new(
            json!({
                "doc": doc_json,
                "secretKey": sk.display().to_string(),
                "peerKey": b64(peer_key.as_ref()),
                "device": home.device.device_id,
                "name": device_name(),
            })
            .to_string(),
        );
        send(
            stream,
            &json!({ "body": crypto::seal(&key, reply.as_bytes(), "presto pair reply") }),
        )?;
        (self.notify)("paired", json!({ "device": device, "name": name }));
        Ok(())
    }

    fn sync(&self, stream: &mut TcpStream, hello: &Value) -> Result<()> {
        let device = field(hello, "device")?.to_owned();
        let home = Home::open_in(self.dir.clone(), None)?;
        let key = peer_key(&home.store, &device)?.ok_or_else(|| anyhow!("unknown device"))?;
        let body = crypto::open(&key, field(hello, "body")?, "presto sync up")?;
        let theirs = Doc::from_json(std::str::from_utf8(&body)?)?;
        let mine_json = std::fs::read_to_string(home.vault_path()).context("no vault here")?;
        let mine = Doc::from_json(&mine_json)?;
        if theirs.vault_id() != mine.vault_id() {
            bail!("another vault");
        }
        write_private(
            &sync::device_file(&root(&self.dir), mine.vault_id(), &device),
            &body,
        )?;
        send(
            stream,
            &json!({ "body": crypto::seal(&key, mine_json.as_bytes(), "presto sync down") }),
        )?;
        touch(&self.dir, &device, None);
        (self.notify)("peer-sync", json!({ "device": device }));
        Ok(())
    }
}

fn connect(addrs: &[String], port: u16, wait: Duration) -> Result<(TcpStream, String)> {
    let mut last = anyhow!("no address to try");
    for a in addrs {
        let Ok(ip) = a.parse::<IpAddr>() else {
            continue;
        };
        match TcpStream::connect_timeout(&SocketAddr::new(ip, port), wait) {
            Ok(s) => {
                s.set_read_timeout(Some(Duration::from_secs(30)))?;
                s.set_write_timeout(Some(Duration::from_secs(30)))?;
                return Ok((s, a.clone()));
            }
            Err(e) => last = e.into(),
        }
    }
    Err(last)
}

pub struct Paired {
    pub doc: Doc,
    pub secret_key: Zeroizing<String>,
    pub peer: Peer,
    pub key: Zeroizing<Vec<u8>>,
}

pub fn pair(code: &Code, my_device: &str) -> Result<Paired> {
    let (mut s, addr) = connect(&code.addrs, code.port, Duration::from_secs(4)).map_err(|_| {
        anyhow!(
            "could not reach {} on this network",
            display_name(&code.name)
        )
    })?;
    let key = pair_key(&code.token);
    let hello = json!({ "device": my_device, "name": device_name() }).to_string();
    send(
        &mut s,
        &json!({ "kind": "pair", "body": crypto::seal(&key, hello.as_bytes(), "presto pair hello") }),
    )?;
    let reply = recv(&mut s)
        .map_err(|_| anyhow!("the other device refused; make a new code and try again"))?;
    let body = crypto::open(&key, field(&reply, "body")?, "presto pair reply")?;
    let v: Value = serde_json::from_slice(&body)?;
    let peer_key = Zeroizing::new(unb64(field(&v, "peerKey")?)?);
    if peer_key.len() != KEY_LEN {
        bail!("damaged reply");
    }
    Ok(Paired {
        doc: Doc::from_json(field(&v, "doc")?)?,
        secret_key: Zeroizing::new(field(&v, "secretKey")?.to_owned()),
        peer: Peer {
            device: field(&v, "device")?.to_owned(),
            name: field(&v, "name")?.to_owned(),
            addrs: vec![addr],
            serves: true,
            last_sync: Some(now_ms()),
        },
        key: peer_key,
    })
}

fn display_name(n: &str) -> &str {
    if n.is_empty() { "the other device" } else { n }
}

pub fn keep(home: &Home, paired: &Paired) -> Result<()> {
    home.store
        .set(&key_account(&paired.peer.device), &paired.key)?;
    upsert(&home.dir, paired.peer.clone())?;
    write_private(
        &sync::device_file(&root(&home.dir), paired.doc.vault_id(), &paired.peer.device),
        paired.doc.to_json().as_bytes(),
    )
}

fn exchange(
    s: &mut TcpStream,
    key: &[u8; KEY_LEN],
    my_device: &str,
    doc_json: &str,
) -> Result<String> {
    send(
        s,
        &json!({ "kind": "sync", "device": my_device, "body": crypto::seal(key, doc_json.as_bytes(), "presto sync up") }),
    )?;
    let reply = recv(s)?;
    let body = crypto::open(key, field(&reply, "body")?, "presto sync down")?;
    Ok(String::from_utf8(body.to_vec())?)
}

fn sweep(port: u16) -> Vec<String> {
    let Some(ip) = local_ipv4() else {
        return vec![];
    };
    let [a, b, c, me] = ip.octets();
    let found = Arc::new(Mutex::new(Vec::new()));
    let mut threads = Vec::new();
    for chunk in (1u8..=254).collect::<Vec<_>>().chunks(32) {
        let chunk = chunk.to_vec();
        let found = found.clone();
        threads.push(std::thread::spawn(move || {
            for d in chunk {
                if d == me {
                    continue;
                }
                let target = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(a, b, c, d)), port);
                if TcpStream::connect_timeout(&target, Duration::from_millis(250)).is_ok() {
                    found.lock().unwrap().push(target.ip().to_string());
                }
            }
        }));
    }
    for t in threads {
        let _ = t.join();
    }
    Arc::try_unwrap(found)
        .map(|m| m.into_inner().unwrap())
        .unwrap_or_default()
}

#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub reached: Vec<String>,
    pub missed: Vec<String>,
}

pub fn sync_all(home: &Home, allow_sweep: bool) -> Result<Report> {
    let mut report = Report::default();
    let peers: Vec<Peer> = list(&home.dir).into_iter().filter(|p| p.serves).collect();
    if peers.is_empty() {
        return Ok(report);
    }
    let doc_json = std::fs::read_to_string(home.vault_path()).context("no vault here")?;
    let vid = Doc::from_json(&doc_json)?.vault_id().to_owned();
    let mut swept: Option<Vec<String>> = None;
    for peer in peers {
        let Some(key) = peer_key(&home.store, &peer.device)? else {
            report.missed.push(peer.name.clone());
            continue;
        };
        let attempt = |addrs: &[String]| -> Option<(String, String)> {
            let (mut s, addr) = connect(addrs, port(), Duration::from_millis(1500)).ok()?;
            exchange(&mut s, &key, &home.device.device_id, &doc_json)
                .ok()
                .map(|d| (d, addr))
        };
        let mut got = attempt(&peer.addrs);
        if got.is_none() && allow_sweep {
            let others = swept.get_or_insert_with(|| sweep(port())).clone();
            let others: Vec<String> = others
                .into_iter()
                .filter(|a| !peer.addrs.contains(a))
                .collect();
            for a in others {
                if let Some(r) = attempt(std::slice::from_ref(&a)) {
                    got = Some(r);
                    break;
                }
            }
        }
        match got {
            Some((theirs, addr)) => {
                let doc = Doc::from_json(&theirs)?;
                if doc.vault_id() == vid {
                    write_private(
                        &sync::device_file(&root(&home.dir), &vid, &peer.device),
                        theirs.as_bytes(),
                    )?;
                    touch(&home.dir, &peer.device, Some(addr));
                    report.reached.push(peer.name.clone());
                }
            }
            None => report.missed.push(peer.name.clone()),
        }
    }
    Ok(report)
}
