use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixStream;
use std::sync::{Arc, Mutex};

use presto_bridge::{CHROME_EXTENSION_ID, FIREFOX_EXTENSION_ID};
use serde_json::{Value, json};

fn read_message(input: &mut impl Read) -> Option<Value> {
    let mut len = [0u8; 4];
    input.read_exact(&mut len).ok()?;
    let len = u32::from_le_bytes(len) as usize;
    if len > 1024 * 1024 {
        return None;
    }
    let mut buf = vec![0u8; len];
    input.read_exact(&mut buf).ok()?;
    serde_json::from_slice(&buf).ok()
}

fn write_message(out: &Arc<Mutex<std::io::Stdout>>, v: &Value) -> bool {
    let bytes = serde_json::to_vec(v).unwrap_or_default();
    let mut o = out.lock().unwrap_or_else(|e| e.into_inner());
    o.write_all(&(bytes.len() as u32).to_le_bytes()).is_ok()
        && o.write_all(&bytes).is_ok()
        && o.flush().is_ok()
}

fn caller_allowed(args: &[String]) -> bool {
    let chrome = format!("chrome-extension://{CHROME_EXTENSION_ID}/");
    args.iter()
        .any(|a| *a == chrome || a == FIREFOX_EXTENSION_ID)
}

fn home_dir() -> Option<std::path::PathBuf> {
    match std::env::var_os("PRESTO_HOME") {
        Some(d) => Some(d.into()),
        None => dirs_data().map(|d| d.join("Presto")),
    }
}

fn dirs_data() -> Option<std::path::PathBuf> {
    let home = std::env::var_os("HOME")?;
    let home = std::path::PathBuf::from(home);
    if cfg!(target_os = "macos") {
        Some(home.join("Library/Application Support"))
    } else {
        Some(
            std::env::var_os("XDG_DATA_HOME")
                .map(Into::into)
                .unwrap_or_else(|| home.join(".local/share")),
        )
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = Arc::new(Mutex::new(std::io::stdout()));
    let mut stdin = std::io::stdin();
    if !caller_allowed(&args) {
        return;
    }
    let browser_ok = std::env::var("PRESTO_DEV_ANY_BROWSER").as_deref() == Ok("1")
        || presto_bridge::peer::parent_exe().is_some_and(|p| presto_bridge::peer::is_browser(&p));
    let socket = home_dir().map(|d| presto_bridge::socket_path(&d));
    let stream = if browser_ok {
        socket.as_ref().and_then(|p| UnixStream::connect(p).ok())
    } else {
        None
    };
    let Some(stream) = stream else {
        let (code, error) = if browser_ok {
            (
                "app-closed",
                "Open the Presto app to use your vault in this browser.",
            )
        } else {
            ("denied", "Presto only talks to known browsers.")
        };
        while let Some(m) = read_message(&mut stdin) {
            let id = m.get("id").cloned().unwrap_or(Value::Null);
            if !write_message(
                &out,
                &json!({ "id": id, "ok": false, "code": code, "error": error }),
            ) {
                break;
            }
        }
        return;
    };
    let Ok(mut to_app) = stream.try_clone() else {
        return;
    };
    let from_app = BufReader::new(stream);
    let out2 = out.clone();
    std::thread::spawn(move || {
        for line in from_app.lines() {
            let Ok(line) = line else { break };
            let Ok(v) = serde_json::from_str::<Value>(&line) else {
                continue;
            };
            if !write_message(&out2, &v) {
                break;
            }
        }
        std::process::exit(0);
    });
    while let Some(m) = read_message(&mut stdin) {
        let mut line = serde_json::to_string(&m).unwrap_or_default();
        line.push('\n');
        if to_app.write_all(line.as_bytes()).is_err() {
            break;
        }
    }
}
