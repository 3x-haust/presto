use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::time::Duration;

use serde_json::{Value, json};
use tauri::{AppHandle, Emitter, Manager};

use crate::ax::{self, Frame};

const WIDTH: f64 = 420.0;
const HEIGHT: f64 = 84.0;
const TIP: f64 = 35.0;
const GAP: f64 = 2.0;

#[derive(Default)]
pub struct Pointer {
    run: AtomicU64,
    next: AtomicUsize,
    mode: Mutex<Option<String>>,
    glide: AtomicU64,
}

struct Spot {
    key: &'static str,
    labels: &'static [&'static str],
    menu_bar: bool,
    keep: bool,
    auth: bool,
}

const fn press(key: &'static str, labels: &'static [&'static str]) -> Spot {
    Spot {
        key,
        labels,
        menu_bar: false,
        keep: false,
        auth: false,
    }
}

const fn stay(key: &'static str, labels: &'static [&'static str]) -> Spot {
    Spot {
        key,
        labels,
        menu_bar: false,
        keep: true,
        auth: false,
    }
}

const fn menu(key: &'static str, labels: &'static [&'static str]) -> Spot {
    Spot {
        key,
        labels,
        menu_bar: true,
        keep: false,
        auth: false,
    }
}

const fn bar(labels: &'static [&'static str]) -> Spot {
    Spot {
        key: "menu",
        labels,
        menu_bar: true,
        keep: true,
        auth: false,
    }
}

const AUTH: Spot = Spot {
    key: "auth",
    labels: &[],
    menu_bar: false,
    keep: false,
    auth: true,
};

const SAVE: &[&str] = &["저장", "Save"];
const FILE: &[&str] = &["파일", "File"];

fn spots(mode: &str, id: &str, kind: &str) -> Vec<Spot> {
    if mode == "ext" {
        return if kind == "firefox" {
            vec![
                stay("press", &["Firefox에 추가", "Add to Firefox"]),
                press("press", &["추가", "Add"]),
            ]
        } else {
            vec![
                stay(
                    "press",
                    &["Chrome에 추가", "Add to Chrome", "가져오기", "Get"],
                ),
                press("press", &["확장 프로그램 추가", "Add extension"]),
            ]
        };
    }
    match (kind, id) {
        ("firefox", _) => vec![
            stay("press", &["메뉴 열기", "Open menu"]),
            menu(
                "press",
                &[
                    "비밀번호 내보내기",
                    "Export Passwords",
                    "로그인 정보 내보내기",
                    "Export Logins",
                ],
            ),
            press("press", &["내보내기", "Export"]),
            AUTH,
            press("save", SAVE),
        ],
        (_, "passwords") => vec![
            press("unlock", &["암호 사용", "Use Password"]),
            bar(FILE),
            menu(
                "press",
                &[
                    "모든 암호를 파일로 내보내기",
                    "Export All Passwords to File",
                ],
            ),
            press("press", &["암호 내보내기", "Export Passwords"]),
            press("save", SAVE),
        ],
        (_, "1password") => vec![
            bar(FILE),
            menu("press", &["내보내기", "Export"]),
            press("save", &["저장", "Save", "데이터 내보내기", "Export Data"]),
        ],
        (_, "bitwarden") => vec![
            bar(FILE),
            menu(
                "press",
                &["보관함 내보내기", "금고 내보내기", "Export vault"],
            ),
            press(
                "press",
                &["형식", "File format", "보관함 내보내기", "Export vault"],
            ),
            press("save", SAVE),
        ],
        _ => vec![
            stay(
                "press",
                &[
                    "파일 다운로드",
                    "Download file",
                    "비밀번호 내보내기",
                    "Export passwords",
                ],
            ),
            AUTH,
            press("save", SAVE),
        ],
    }
}

fn screen_of(app: &AppHandle, x: f64, y: f64) -> Frame {
    let monitors = app
        .get_webview_window("pointer")
        .and_then(|w| w.available_monitors().ok())
        .unwrap_or_default();
    monitors
        .iter()
        .map(|m| {
            let s = m.scale_factor();
            let a = m.work_area();
            (
                a.position.x as f64 / s,
                a.position.y as f64 / s,
                a.size.width as f64 / s,
                a.size.height as f64 / s,
            )
        })
        .find(|(mx, my, mw, mh)| x >= *mx && x < mx + mw && y >= *my - 40.0 && y < my + mh)
        .unwrap_or((0.0, 25.0, 1440.0, 875.0))
}

fn place(
    app: &AppHandle,
    target: Option<Frame>,
    window: Option<Frame>,
    beside: bool,
) -> (f64, f64, &'static str) {
    if let Some((x, y, w, h)) = target {
        let (sx, sy, sw, sh) = screen_of(app, x + w / 2.0, y + h / 2.0);
        let cx = x + w / 2.0;
        if beside {
            let cy = y + h / 2.0;
            let top = (cy - HEIGHT / 2.0).clamp(sy, sy + sh - HEIGHT);
            if x + w + 2.0 + WIDTH <= sx + sw - 4.0 {
                return (x + w + 2.0, top, "left");
            }
            return ((x - 2.0 - WIDTH).max(sx), top, "right");
        }
        let below = y + h + GAP;
        let up = below + HEIGHT <= sy + sh - 8.0;
        let top = if up { below } else { y - GAP - HEIGHT };
        let left = (cx - TIP).clamp(sx + 8.0, sx + sw - WIDTH - 8.0);
        return (
            left,
            top.clamp(sy, sy + sh - HEIGHT),
            if up { "up" } else { "down" },
        );
    }
    let (x, y, w, h) = window.unwrap_or_else(|| screen_of(app, 400.0, 400.0));
    (x + w - WIDTH - 16.0, y + h - HEIGHT - 16.0, "up")
}

fn glide(app: &AppHandle, from: (f64, f64), to: (f64, f64)) {
    let Some(w) = app.get_webview_window("pointer") else {
        return;
    };
    let state = app.state::<Pointer>();
    let id = state.glide.fetch_add(1, Ordering::Relaxed) + 1;
    if from.0.is_nan() || ((to.0 - from.0).powi(2) + (to.1 - from.1).powi(2)).sqrt() > 1600.0 {
        let _ = w.set_position(tauri::LogicalPosition::new(to.0, to.1));
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        let state = app.state::<Pointer>();
        let steps = 22;
        for i in 1..=steps {
            if state.glide.load(Ordering::Relaxed) != id {
                return;
            }
            let t = i as f64 / steps as f64;
            let e = 1.0 - (1.0 - t).powi(3);
            let x = from.0 + (to.0 - from.0) * e;
            let y = from.1 + (to.1 - from.1) * e;
            let _ = w.set_position(tauri::LogicalPosition::new(x, y));
            std::thread::sleep(Duration::from_millis(14));
        }
    });
}

pub fn open(app: &AppHandle, guide: Value) {
    let state = app.state::<Pointer>();
    let mode = guide["mode"].as_str().unwrap_or("export").to_owned();
    let id = guide["id"].as_str().unwrap_or("").to_owned();
    let kind = guide["kind"].as_str().unwrap_or("").to_owned();
    let Some(bundle) = crate::browsers::bundle_of(&id) else {
        return;
    };
    *state.mode.lock().unwrap() = Some(mode.clone());
    state.next.store(0, Ordering::Relaxed);
    let run = state.run.fetch_add(1, Ordering::Relaxed) + 1;
    if let Some(w) = app.get_webview_window("pointer") {
        let _ = w.set_ignore_cursor_events(true);
        let _ = app.emit_to("pointer", "pointer-start", &guide);
        let _ = w.show();
    }
    if mode == "export" {
        crate::saved::watch(app);
    }
    let app = app.clone();
    std::thread::spawn(move || walk(app, run, bundle, spots(&mode, &id, &kind)));
}

fn walk(app: AppHandle, run: u64, bundle: &'static str, spots: Vec<Spot>) {
    let state = app.state::<Pointer>();
    let mut woke = false;
    let mut last = Value::Null;
    let mut spot_at = (f64::NAN, f64::NAN);
    let started = std::time::Instant::now();
    while state.run.load(Ordering::Relaxed) == run && started.elapsed() < Duration::from_secs(1800)
    {
        std::thread::sleep(Duration::from_millis(300));
        let Some(pid) = ax::pid_of(bundle) else {
            continue;
        };
        let trusted = crate::system::ax_trusted();
        if trusted && !woke {
            ax::wake(pid);
            woke = true;
        }
        let mut hit: Option<(usize, Frame, Option<String>)> = None;
        if trusted {
            let look = |i: usize, s: &Spot| -> Option<(usize, Frame, Option<String>)> {
                if s.auth {
                    return ax::system_prompt().map(|f| (i, f, None));
                }
                ax::find(pid, s.labels, s.menu_bar).map(|(f, t)| (i, f, Some(t)))
            };
            hit = spots
                .iter()
                .enumerate()
                .rev()
                .filter(|(_, s)| !s.keep)
                .find_map(|(i, s)| look(i, s))
                .or_else(|| {
                    spots
                        .iter()
                        .enumerate()
                        .rev()
                        .filter(|(_, s)| s.keep)
                        .find_map(|(i, s)| look(i, s))
                });
        }
        let front = ax::front_pid();
        let auth = hit.as_ref().is_some_and(|(i, _, _)| spots[*i].auth);
        let show = auth || front == Some(pid);
        let manual = state.next.load(Ordering::Relaxed).min(spots.len() - 1);
        let index = hit.as_ref().map(|h| h.0).unwrap_or(manual);
        let spot = &spots[index];
        let window = if trusted {
            ax::window(pid).or_else(|| ax::window_of(pid))
        } else {
            ax::window_of(pid)
        };
        let beside = hit.is_some() && spot.menu_bar && !spot.keep;
        let (x, y, side) = place(&app, hit.as_ref().map(|h| h.1), window, beside);
        let view = json!({
            "show": show,
            "key": spot.key,
            "label": hit.as_ref().and_then(|h| h.2.clone()),
            "labels": spot.labels,
            "aimed": hit.is_some(),
            "up": side != "down",
            "side": side,
            "trusted": trusted,
            "more": !trusted && manual + 1 < spots.len(),
        });
        let Some(w) = app.get_webview_window("pointer") else {
            return;
        };
        if spot_at != (x, y) {
            glide(&app, spot_at, (x, y));
            spot_at = (x, y);
        }
        if view != last {
            let _ = w.set_ignore_cursor_events(!show);
            let _ = app.emit_to("pointer", "pointer", &view);
            last = view;
        }
    }
}

pub fn next(app: &AppHandle) {
    app.state::<Pointer>().next.fetch_add(1, Ordering::Relaxed);
}

pub fn finish(app: &AppHandle, mode: &str, text: &str) {
    let state = app.state::<Pointer>();
    let mut active = state.mode.lock().unwrap();
    if active.as_deref() == Some(mode) {
        *active = None;
        crate::saved::stop();
        state.run.fetch_add(1, Ordering::Relaxed);
        if let Some(w) = app.get_webview_window("pointer") {
            let _ = w.set_ignore_cursor_events(false);
            let _ = app.emit_to("pointer", "pointer-done", json!({ "text": text }));
        }
    }
}

pub fn close(app: &AppHandle, back: bool) {
    let state = app.state::<Pointer>();
    *state.mode.lock().unwrap() = None;
    crate::saved::stop();
    state.run.fetch_add(1, Ordering::Relaxed);
    if let Some(w) = app.get_webview_window("pointer") {
        let _ = w.hide();
    }
    if back {
        crate::show_main(app);
    }
}
