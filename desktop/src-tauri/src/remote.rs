use std::time::Duration;

use presto_bridge::Fail;
use presto_core::Access;
use serde_json::{Value, json};
use tauri::{Emitter, Manager};

use crate::app::access_name;
use crate::host::AppHost;
use crate::prefs::{Prefs, SIDEBAR_DEFAULT, SIDEBAR_MAX, SIDEBAR_MIN};

const SETTINGS: [(&str, &str, &str); 8] = [
    (
        "auto-lock",
        "15m, 1h, 4h, 8h, 1d, 1w or never",
        "How long an unlock lasts",
    ),
    (
        "biometric",
        "on or off",
        "Unlock with Touch ID or Windows Hello",
    ),
    (
        "password-check",
        "off, 14d, 30d or 90d",
        "Ask for the vault password this often even with Touch ID",
    ),
    (
        "agent-access",
        "never, unlocked or always",
        "What agents may use by default (items can override)",
    ),
    (
        "always-while-locked",
        "on or off",
        "Agents may use 'always' items while the vault is locked",
    ),
    (
        "sync",
        "a folder path, or off",
        "Cloud folder this vault syncs through",
    ),
    (
        "sidebar",
        "shown or hidden",
        "Show the sidebar in the main window",
    ),
    (
        "sidebar-width",
        "180 to 360",
        "Sidebar width in points (232 is the default)",
    ),
];

const ACTIONS: [(&str, &str, &str); 14] = [
    ("show", "", "Bring the main window to the front"),
    ("hide", "", "Hide the main window"),
    ("quick", "", "Open or close quick search"),
    ("lock", "", "Lock the vault now"),
    (
        "open",
        "items|watchtower|generator|activity|settings [section]",
        "Go to a page; settings sections: general, security, agents, sync, sharing, data",
    ),
    ("search", "TEXT", "Search items in the main window"),
    ("new", "[type]", "Start a new item (login, card, note, ...)"),
    ("import", "", "Open the import sheet"),
    (
        "import-from",
        "BROWSER",
        "Open a browser's or app's password export and show the person where to click (chrome, arc, firefox, passwords, ...)",
    ),
    ("export", "", "Open the export sheet"),
    (
        "accessibility",
        "",
        "Ask for the Accessibility permission and walk the person through System Settings",
    ),
    ("sidebar", "show|hide|toggle", "Show or hide the sidebar"),
    ("sync-now", "", "Sync now through the cloud folder"),
    ("devices-sync", "", "Sync now with devices on this network"),
];

const LOCKS: [(&str, u64); 7] = [
    ("15m", 15),
    ("1h", 60),
    ("4h", 240),
    ("8h", 480),
    ("1d", 1440),
    ("1w", 10080),
    ("never", 0),
];

fn bad(text: impl Into<String>) -> Fail {
    Fail::new("bad-request", text)
}

fn fail(e: anyhow::Error) -> Fail {
    Fail::from(e)
}

fn lock_name(minutes: u64) -> String {
    LOCKS
        .iter()
        .find(|(_, m)| *m == minutes)
        .map(|(n, _)| (*n).to_owned())
        .unwrap_or_else(|| format!("{minutes}m"))
}

fn ko_lock(minutes: u64) -> String {
    let when = match minutes {
        0 => return "자동 잠금 끄기".to_owned(),
        15 => "15분",
        60 => "1시간",
        240 => "4시간",
        480 => "8시간",
        1440 => "하루",
        10080 => "일주일",
        _ => "더 길게",
    };
    format!("자동 잠금을 {when} 뒤로 늘리기")
}

fn ko_access(a: Access) -> &'static str {
    match a {
        Access::Never => "사용 안 함",
        Access::Unlocked => "잠금 해제 시",
        Access::Always => "항상 허용",
    }
}

fn lock_span(minutes: u64) -> u64 {
    if minutes == 0 { u64::MAX } else { minutes }
}

fn check_span(days: u32) -> u32 {
    if days == 0 { u32::MAX } else { days }
}

fn rank(a: Access) -> u8 {
    match a {
        Access::Never => 0,
        Access::Unlocked => 1,
        Access::Always => 2,
    }
}

fn on_off(v: &str) -> Result<bool, Fail> {
    match v.trim().to_ascii_lowercase().as_str() {
        "on" | "true" | "yes" | "1" | "show" | "shown" => Ok(true),
        "off" | "false" | "no" | "0" | "hide" | "hidden" => Ok(false),
        _ => Err(bad("use on or off")),
    }
}

fn text_arg(args: &Value, i: usize) -> Option<String> {
    match args {
        Value::Array(a) => a.get(i).and_then(Value::as_str).map(str::to_owned),
        Value::String(s) if i == 0 => Some(s.clone()),
        _ => None,
    }
}

impl AppHost {
    pub fn remote(&self, action: &str, args: &Value, agent: Option<&str>) -> Result<Value, Fail> {
        match action {
            "actions" => Ok(
                json!({ "actions": ACTIONS.iter().map(|(n, a, d)| json!({ "name": n, "args": a, "about": d })).collect::<Vec<_>>() }),
            ),
            "config.list" => self.config_list(),
            "config.get" => {
                let key = text_arg(args, 0).ok_or_else(|| bad("which setting?"))?;
                let list = self.config_list()?;
                list["settings"]
                    .as_array()
                    .and_then(|a| a.iter().find(|s| s["key"] == key.as_str()))
                    .cloned()
                    .ok_or_else(|| bad(format!("no setting called {key}")))
            }
            "config.set" => {
                let key = text_arg(args, 0).ok_or_else(|| bad("which setting?"))?;
                let value = text_arg(args, 1).ok_or_else(|| bad("what value?"))?;
                self.config_set(&key, &value, agent)?;
                let list = self.config_list()?;
                Ok(list["settings"]
                    .as_array()
                    .and_then(|a| a.iter().find(|s| s["key"] == key.as_str()))
                    .cloned()
                    .unwrap_or(json!({})))
            }
            "show" => {
                crate::show_main(&self.app);
                Ok(json!({}))
            }
            "hide" => {
                if let Some(w) = self.app.get_webview_window("main") {
                    let _ = w.hide();
                }
                Ok(json!({}))
            }
            "quick" => {
                crate::toggle_quick(&self.app);
                Ok(json!({}))
            }
            "lock" => {
                self.core.lock().map_err(fail)?;
                Ok(json!({}))
            }
            "open" => {
                let page = text_arg(args, 0).ok_or_else(|| bad("which page?"))?;
                let pages = ["items", "watchtower", "generator", "activity", "settings"];
                if !pages.contains(&page.as_str()) {
                    return Err(bad(format!("pages: {}", pages.join(", "))));
                }
                let section = text_arg(args, 1);
                if let Some(sec) = &section {
                    let sections = ["general", "security", "agents", "sync", "sharing", "data"];
                    if page != "settings" || !sections.contains(&sec.as_str()) {
                        return Err(bad(format!("settings sections: {}", sections.join(", "))));
                    }
                }
                self.ui(json!({ "action": "open", "page": page, "section": section }));
                Ok(json!({}))
            }
            "search" => {
                let text = match args {
                    Value::Array(a) => a
                        .iter()
                        .filter_map(Value::as_str)
                        .collect::<Vec<_>>()
                        .join(" "),
                    Value::String(s) => s.clone(),
                    _ => String::new(),
                };
                self.ui(json!({ "action": "search", "text": text }));
                Ok(json!({}))
            }
            "new" => {
                self.ui(json!({ "action": "new", "type": text_arg(args, 0) }));
                Ok(json!({}))
            }
            "import-from" => {
                let browser = text_arg(args, 0).ok_or_else(|| bad("which browser or app?"))?;
                let want = browser.to_lowercase();
                let b = crate::browsers::installed()
                    .into_iter()
                    .find(|b| b.id.to_lowercase() == want || b.name.to_lowercase() == want)
                    .ok_or_else(|| bad(format!("{browser} is not on this computer")))?;
                crate::browsers::open_export_page(&b.id).map_err(bad)?;
                let _ = self
                    .app
                    .emit_to("main", "remote", json!({ "action": "import" }));
                crate::buddy_open(
                    &self.app,
                    json!({ "mode": "export", "id": b.id, "kind": b.kind, "name": b.name, "icon": b.icon }),
                );
                Ok(json!({ "opened": b.name }))
            }
            "import" | "export" => {
                self.ui(json!({ "action": action }));
                Ok(json!({}))
            }
            "sidebar" => {
                let how = text_arg(args, 0).unwrap_or_else(|| "toggle".into());
                let hidden = match how.as_str() {
                    "toggle" => !Prefs::load(&self.core.home().map_err(fail)?).sidebar_hidden,
                    other => !on_off(other)?,
                };
                self.config_set("sidebar", if hidden { "hidden" } else { "shown" }, agent)?;
                Ok(json!({ "sidebar": if hidden { "hidden" } else { "shown" } }))
            }
            "accessibility" => {
                crate::ax_guide(&self.app);
                Ok(json!({ "accessibility": crate::ax_state() }))
            }
            "sync-now" => self.core.sync_now().map_err(fail),
            "devices-sync" => self.core.peers_sync().map_err(fail),
            other => Err(bad(format!("no action called {other}; see presto actions"))),
        }
    }

    fn ui(&self, payload: Value) {
        crate::show_main(&self.app);
        let _ = self.app.emit_to("main", "remote", payload);
    }

    fn config_list(&self) -> Result<Value, Fail> {
        let s = self.core.status().map_err(fail)?;
        let bio = &s["biometric"];
        let value = |key: &str| -> Value {
            match key {
                "auto-lock" => json!(lock_name(s["autoLockMinutes"].as_u64().unwrap_or(0))),
                "biometric" => json!(if bio["enabled"].as_bool() == Some(true) {
                    "on"
                } else {
                    "off"
                }),
                "password-check" => match bio["verifyDays"].as_u64().unwrap_or(0) {
                    0 => json!("off"),
                    d => json!(format!("{d}d")),
                },
                "agent-access" => s["agentDefault"].clone(),
                "always-while-locked" => json!(if s["alwaysWhileLocked"].as_bool() == Some(true) {
                    "on"
                } else {
                    "off"
                }),
                "sync" => match s["sync"].as_str() {
                    Some(f) => json!(f),
                    None => json!("off"),
                },
                "sidebar" => json!(if s["ui"]["sidebarHidden"].as_bool() == Some(true) {
                    "hidden"
                } else {
                    "shown"
                }),
                "sidebar-width" => s["ui"]["sidebarWidth"].clone(),
                _ => Value::Null,
            }
        };
        let settings: Vec<Value> = SETTINGS
            .iter()
            .filter(|(k, _, _)| *k != "biometric" || bio["available"].as_bool() == Some(true))
            .map(|(k, choices, about)| json!({ "key": k, "value": value(k), "choices": choices, "about": about }))
            .collect();
        Ok(json!({ "settings": settings }))
    }

    fn config_set(&self, key: &str, value: &str, agent: Option<&str>) -> Result<(), Fail> {
        let home = self.core.home().map_err(fail)?;
        let prefs = Prefs::load(&home);
        let ko = self.core.korean();
        let v = value.trim();
        match key {
            "auto-lock" => {
                let minutes = LOCKS
                    .iter()
                    .find(|(n, _)| *n == v.to_ascii_lowercase())
                    .map(|(_, m)| *m)
                    .ok_or_else(|| bad("15m, 1h, 4h, 8h, 1d, 1w or never"))?;
                if lock_span(minutes) > lock_span(home.device.auto_lock_minutes) {
                    self.approve(
                        agent,
                        &if ko {
                            ko_lock(minutes)
                        } else {
                            if minutes == 0 {
                                "never lock the vault on its own".to_owned()
                            } else {
                                format!("keep the vault unlocked for {}", lock_name(minutes))
                            }
                        },
                    )?;
                }
                self.core.set_auto_lock(minutes).map_err(fail)?;
            }
            "biometric" => {
                if on_off(v)? {
                    let reason = if ko {
                        "Touch ID로 잠금 해제 켜기"
                    } else {
                        "turn on Touch ID unlock"
                    };
                    self.core.enable_biometric(reason.into()).map_err(fail)?;
                } else {
                    self.core.disable_biometric().map_err(fail)?;
                }
            }
            "password-check" => {
                let days: u32 = match v.to_ascii_lowercase().trim_end_matches('d') {
                    "off" | "never" | "0" => 0,
                    n => n.parse().map_err(|_| bad("off, 14d, 30d or 90d"))?,
                };
                if check_span(days) > check_span(prefs.verify_days) {
                    self.approve(
                        agent,
                        &if ko {
                            "비밀번호 확인을 덜 자주 하기".to_owned()
                        } else {
                            "ask for the vault password less often".to_owned()
                        },
                    )?;
                }
                self.core.set_verify_days(days).map_err(fail)?;
            }
            "agent-access" => {
                let a = Access::parse(v).ok_or_else(|| bad("never, unlocked or always"))?;
                if rank(a) > rank(prefs.agent_default) {
                    self.approve(
                        agent,
                        &if ko {
                            format!("에이전트 기본 권한을 「{}」(으)로 넓히기", ko_access(a))
                        } else {
                            format!("let agents use items by default ({})", access_name(a))
                        },
                    )?;
                }
                self.core
                    .set_agent_default(access_name(a).into())
                    .map_err(fail)?;
            }
            "always-while-locked" => {
                if on_off(v)? {
                    return Err(Fail::new(
                        "denied",
                        "a person turns this on: run `presto always-while-locked on` or use Settings",
                    ));
                }
                self.core
                    .set_always_while_locked(false, None)
                    .map_err(fail)?;
            }
            "sync" => {
                if v.eq_ignore_ascii_case("off") {
                    self.core.sync_off().map_err(fail)?;
                } else {
                    self.approve(
                        agent,
                        &if ko {
                            format!("금고를 {v} 폴더로 동기화하기")
                        } else {
                            format!("sync the vault through {v}")
                        },
                    )?;
                    self.core.sync_set(v.into()).map_err(fail)?;
                }
            }
            "sidebar" => {
                let hidden = !on_off(v)?;
                let ui = self
                    .core
                    .ui_set("sidebarHidden".into(), json!(hidden))
                    .map_err(fail)?;
                let _ = self.app.emit_to("main", "ui", ui);
            }
            "sidebar-width" => {
                let w: u32 = if v == "default" {
                    SIDEBAR_DEFAULT
                } else {
                    v.parse().map_err(|_| bad("a number from 180 to 360"))?
                };
                if !(SIDEBAR_MIN..=SIDEBAR_MAX).contains(&w) {
                    return Err(bad("a number from 180 to 360"));
                }
                let ui = self
                    .core
                    .ui_set("sidebarWidth".into(), json!(w))
                    .map_err(fail)?;
                let _ = self.app.emit_to("main", "ui", ui);
            }
            other => return Err(bad(format!("no setting called {other}; see presto config"))),
        }
        let _ = self.app.emit("changed", json!({ "from": "app" }));
        Ok(())
    }

    fn approve(&self, agent: Option<&str>, what: &str) -> Result<(), Fail> {
        let who = agent.unwrap_or("presto CLI");
        let ko = self.core.korean();
        let reason = if ko {
            format!("{who}의 설정 변경 허용: {what}")
        } else {
            format!("let {who} {what}")
        };
        let allowed = match self.touch_id(&reason) {
            Some(a) => a,
            None => {
                crate::show_main(&self.app);
                self.core.ask(
                    "setting-ask",
                    json!({ "agent": who, "what": what }),
                    Duration::from_secs(60),
                )
            }
        };
        if allowed {
            Ok(())
        } else {
            Err(Fail::new("denied", "not allowed in the app"))
        }
    }
}
