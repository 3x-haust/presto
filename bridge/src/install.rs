use std::path::{Path, PathBuf};

use serde_json::json;

use crate::{CHROME_EXTENSION_ID, FIREFOX_EXTENSION_ID, HOST_NAME};

const CHROMIUM: [&str; 7] = [
    "Google/Chrome",
    "Google/Chrome Beta",
    "Chromium",
    "BraveSoftware/Brave-Browser",
    "Microsoft Edge",
    "Arc/User Data",
    "Vivaldi",
];

pub fn chrome_origins() -> Vec<String> {
    let mut ids = vec![CHROME_EXTENSION_ID.to_owned()];
    if let Some(store) = option_env!("PRESTO_CHROME_STORE_ID").filter(|s| !s.is_empty()) {
        ids.push(store.to_owned());
    }
    ids.into_iter()
        .map(|id| format!("chrome-extension://{id}/"))
        .collect()
}

fn write_if_changed(file: &Path, body: &str) -> std::io::Result<()> {
    if std::fs::read_to_string(file).is_ok_and(|old| old == body) {
        return Ok(());
    }
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(file, body)
}

pub fn install_native_hosts(home: &Path, bridge: &Path) -> std::io::Result<Vec<String>> {
    let bridge: PathBuf = std::fs::canonicalize(bridge)?;
    let support = home.join("Library/Application Support");
    let chrome = serde_json::to_string_pretty(&json!({
        "name": HOST_NAME,
        "description": "Presto password manager",
        "path": bridge,
        "type": "stdio",
        "allowed_origins": chrome_origins(),
    }))?;
    let firefox = serde_json::to_string_pretty(&json!({
        "name": HOST_NAME,
        "description": "Presto password manager",
        "path": bridge,
        "type": "stdio",
        "allowed_extensions": [FIREFOX_EXTENSION_ID],
    }))?;
    let mut done = Vec::new();
    for b in CHROMIUM {
        let root = support.join(b);
        if root.exists() {
            write_if_changed(
                &root
                    .join("NativeMessagingHosts")
                    .join(format!("{HOST_NAME}.json")),
                &chrome,
            )?;
            done.push(b.split('/').next().unwrap_or(b).to_owned());
        }
    }
    let ff = support.join("Mozilla");
    if ff.exists() {
        write_if_changed(
            &ff.join("NativeMessagingHosts")
                .join(format!("{HOST_NAME}.json")),
            &firefox,
        )?;
        done.push("Firefox".into());
    }
    Ok(done)
}
