pub mod app;
pub mod browsers;
mod commands;
pub mod prefs;

#[cfg(target_os = "macos")]
mod ax;
#[cfg(target_os = "macos")]
mod guide;
#[cfg(all(unix, desktop))]
mod host;
#[cfg(all(unix, desktop))]
mod remote;
#[cfg(target_os = "macos")]
mod saved;
#[cfg(target_os = "macos")]
mod system;

use std::sync::{Arc, Mutex};
use std::time::Duration;

#[cfg(desktop)]
use serde_json::json;
#[cfg(desktop)]
use tauri::WindowEvent;
#[cfg(desktop)]
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem, Submenu};
#[cfg(desktop)]
use tauri::tray::TrayIconBuilder;
#[allow(unused_imports)]
use tauri::{AppHandle, Emitter, Manager, RunEvent};

use crate::app::AppCore;

#[derive(Default)]
pub struct Opened(Mutex<Option<String>>);

#[derive(Default)]
pub struct Buddy(Mutex<Option<String>>);

pub fn buddy_open(app: &AppHandle, guide: serde_json::Value) {
    let mode = guide["mode"].as_str().unwrap_or("export").to_owned();
    if mode != "ax" {
        #[cfg(target_os = "macos")]
        guide::open(app, guide);
        return;
    }
    *app.state::<Buddy>().0.lock().unwrap() = Some(mode);
    #[cfg(desktop)]
    if let Some(w) = app.get_webview_window("buddy") {
        buddy_place(app);
        let _ = w.show();
        let _ = app.emit_to("buddy", "buddy", guide);
    }
}

pub fn buddy_finish(app: &AppHandle, mode: &str, text: &str) {
    if mode != "ax" {
        #[cfg(target_os = "macos")]
        guide::finish(app, mode, text);
        return;
    }
    ghost_hide(app);
    let state = app.state::<Buddy>();
    let mut active = state.0.lock().unwrap();
    if active.as_deref() == Some(mode) {
        *active = None;
        let _ = app.emit_to("buddy", "buddy-done", json!({ "text": text }));
    }
}

pub fn pointer_close(app: &AppHandle, back: bool) {
    #[cfg(target_os = "macos")]
    guide::close(app, back);
    #[cfg(not(target_os = "macos"))]
    let _ = (app, back);
}

pub fn pointer_next(app: &AppHandle) {
    #[cfg(target_os = "macos")]
    guide::next(app);
    let _ = app;
}

pub fn buddy_close(app: &AppHandle, back: bool) {
    ghost_hide(app);
    *app.state::<Buddy>().0.lock().unwrap() = None;
    #[cfg(desktop)]
    if let Some(w) = app.get_webview_window("buddy") {
        let _ = w.hide();
    }
    if back {
        show_main(app);
    }
}

#[cfg(target_os = "macos")]
fn guide_state() -> guide::Pointer {
    guide::Pointer::default()
}

#[cfg(not(target_os = "macos"))]
struct NoPointer;

#[cfg(not(target_os = "macos"))]
fn guide_state() -> NoPointer {
    NoPointer
}

pub fn ax_state() -> Option<bool> {
    #[cfg(target_os = "macos")]
    return Some(system::ax_trusted());
    #[cfg(not(target_os = "macos"))]
    None
}

pub fn ax_guide(app: &AppHandle) {
    #[cfg(target_os = "macos")]
    {
        if system::ax_trusted() {
            let _ = app.emit_to("main", "ax", true);
            return;
        }
        let _ = std::process::Command::new("open")
            .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility")
            .status();
        buddy_open(
            app,
            json!({ "mode": "ax", "id": "presto", "kind": "ax", "name": "Presto", "icon": null }),
        );
        let app = app.clone();
        std::thread::spawn(move || {
            let start = std::time::Instant::now();
            let mut last = None;
            while start.elapsed() < Duration::from_secs(900) {
                std::thread::sleep(Duration::from_millis(500));
                if app.state::<Buddy>().0.lock().unwrap().as_deref() != Some("ax") {
                    return;
                }
                if system::ax_trusted() {
                    buddy_finish(&app, "ax", "");
                    let _ = app.emit_to("main", "ax", true);
                    return;
                }
                if let Some(frame) = system::settings_frame()
                    && last != Some(frame)
                {
                    last = Some(frame);
                    buddy_dock(&app, frame);
                }
            }
        });
    }
    let _ = app;
}

pub fn buddy_drag(app: &AppHandle) {
    let _ = app.emit_to("ghost", "ghost-pause", ());
    #[cfg(target_os = "macos")]
    if let Some(w) = app.get_webview_window("buddy")
        && let Ok(ptr) = w.ns_window()
    {
        let ptr = ptr as usize;
        let _ = app.run_on_main_thread(move || system::drag_app(ptr));
    }
    let _ = app;
}

#[cfg(target_os = "macos")]
fn buddy_dock(app: &AppHandle, (sx, sy, sw, sh): (f64, f64, f64, f64)) {
    let Some(w) = app.get_webview_window("buddy") else {
        return;
    };
    let width = 400.0;
    let left = w
        .available_monitors()
        .unwrap_or_default()
        .into_iter()
        .map(|m| {
            let s = m.scale_factor();
            let p = m.position();
            (p.x as f64 / s, m.size().width as f64 / s)
        })
        .find(|(x, wd)| sx >= *x && sx < x + wd)
        .map(|(x, _)| x)
        .unwrap_or(0.0);
    let x = if sx - width >= left {
        sx - width
    } else {
        sx + sw
    };
    let _ = w.set_position(tauri::LogicalPosition::new(x, sy));
    ghost_place(
        app,
        (x + width / 2.0, sy + 62.0),
        (sx + sw * 0.64, sy + sh * 0.42),
    );
}

#[cfg(target_os = "macos")]
fn ghost_place(app: &AppHandle, from: (f64, f64), to: (f64, f64)) {
    let Some(g) = app.get_webview_window("ghost") else {
        return;
    };
    let pad = 70.0;
    let left = from.0.min(to.0) - pad;
    let top = from.1.min(to.1) - pad - 60.0;
    let right = from.0.max(to.0) + pad;
    let bottom = from.1.max(to.1) + pad;
    let _ = g.set_ignore_cursor_events(true);
    let _ = g.set_size(tauri::LogicalSize::new(right - left, bottom - top));
    let _ = g.set_position(tauri::LogicalPosition::new(left, top));
    let _ = app.emit_to(
        "ghost",
        "ghost",
        json!({ "from": [from.0 - left, from.1 - top], "to": [to.0 - left, to.1 - top] }),
    );
    let _ = app.emit_to("buddy", "ghost-sync", ());
    let _ = g.show();
}

fn ghost_hide(app: &AppHandle) {
    #[cfg(desktop)]
    if let Some(g) = app.get_webview_window("ghost") {
        let _ = g.hide();
    }
    let _ = app;
}

impl Opened {
    pub fn take(&self) -> Option<String> {
        self.0.lock().unwrap().take()
    }

    fn peek(&self) -> Option<String> {
        self.0.lock().unwrap().clone()
    }

    fn set(&self, path: String) {
        *self.0.lock().unwrap() = Some(path);
    }
}

#[cfg(target_os = "macos")]
fn open_file(app: &AppHandle, path: String) {
    app.state::<Opened>().set(path.clone());
    show_main(app);
    let _ = app.emit_to("main", "open-file", json_path(&path));
}

fn json_path(path: &str) -> serde_json::Value {
    serde_json::json!({ "path": path })
}

#[cfg(desktop)]
fn opened_from_args() -> Option<String> {
    std::env::args_os().skip(1).find_map(|a| {
        let path = std::path::PathBuf::from(a);
        let share = path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("prestoshare"));
        (share && path.is_file()).then(|| path.to_string_lossy().into_owned())
    })
}

pub fn show_main(app: &AppHandle) {
    #[cfg(desktop)]
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
    let _ = app;
}

pub fn hide_quick(app: &AppHandle) {
    #[cfg(desktop)]
    if let Some(w) = app.get_webview_window("quick") {
        let _ = w.hide();
    }
    let _ = app;
}

#[cfg(desktop)]
pub fn buddy_place(app: &AppHandle) {
    let Some(w) = app.get_webview_window("buddy") else {
        return;
    };
    let anchor = app.get_webview_window("main").unwrap_or_else(|| w.clone());
    let Ok(Some(mon)) = anchor.current_monitor() else {
        return;
    };
    let scale = mon.scale_factor();
    let area = mon.work_area();
    let (x, y) = (
        area.position.x as f64 / scale,
        area.position.y as f64 / scale,
    );
    let (aw, ah) = (
        area.size.width as f64 / scale,
        area.size.height as f64 / scale,
    );
    let size = w
        .outer_size()
        .map(|s| s.to_logical::<f64>(scale))
        .unwrap_or(tauri::LogicalSize::new(400.0, 420.0));
    let _ = w.set_position(tauri::LogicalPosition::new(
        x + aw - size.width,
        y + ah - size.height,
    ));
}

#[cfg(desktop)]
pub(crate) fn toggle_quick(app: &AppHandle) {
    let Some(w) = app.get_webview_window("quick") else {
        return;
    };
    if w.is_visible().unwrap_or(false) {
        let _ = w.hide();
    } else {
        let _ = w.center();
        let _ = w.show();
        let _ = w.set_focus();
        let _ = app.emit_to("quick", "quick-open", json!({}));
    }
}

#[cfg(all(unix, desktop))]
fn start_bridge(app: &AppHandle, core: Arc<AppCore>) {
    let Ok(home) = core.home() else { return };
    let mut trusted = Vec::new();
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        let bundled = dir.join("presto-bridge");
        if exe.to_string_lossy().contains(".app/Contents/MacOS/") && bundled.exists() {
            let bridge = bundled.clone();
            std::thread::spawn(move || {
                if let Some(user) = std::env::var_os("HOME")
                    && let Err(e) = presto_bridge::install::install_native_hosts(
                        std::path::Path::new(&user),
                        &bridge,
                    )
                {
                    eprintln!("presto: browser connection not installed: {e}");
                }
            });
        }
        trusted.push(bundled);
    }
    #[cfg(debug_assertions)]
    trusted.push(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/debug/presto-bridge"),
    );
    let host = Arc::new(host::AppHost {
        core: core.clone(),
        app: app.clone(),
    });
    match presto_bridge::server::start(&home.dir, host, trusted) {
        Ok(server) => {
            let s = server.clone();
            core.set_on_lock(Arc::new(move |_, _| {
                s.broadcast(json!({ "event": "locked" }));
            }));
            app.manage(server);
        }
        Err(e) => eprintln!("presto: bridge not started: {e:#}"),
    }
}

#[cfg(desktop)]
fn start_peers(app: &AppHandle, core: Arc<AppCore>) {
    let Ok(home) = core.home() else {
        return;
    };
    let emitter = app.clone();
    let c = core.clone();
    let server = presto_local::peers::Server::new(
        home.dir,
        Arc::new(move |event, payload| {
            if event == "peer-sync" {
                let c = c.clone();
                std::thread::spawn(move || c.peer_arrived());
            } else {
                let _ = emitter.emit("peers", payload);
            }
        }),
    );
    server.start_if_paired();
    core.set_peer_server(server);
}

#[cfg(desktop)]
fn tray(app: &AppHandle) -> tauri::Result<()> {
    let ko = sys_locale_ko();
    let open = MenuItem::with_id(
        app,
        "open",
        if ko { "Presto 열기" } else { "Open Presto" },
        true,
        None::<&str>,
    )?;
    let quick = MenuItem::with_id(
        app,
        "quick",
        if ko { "빠른 찾기" } else { "Quick Access" },
        true,
        Some("CmdOrCtrl+Shift+Space"),
    )?;
    let lock = MenuItem::with_id(
        app,
        "lock",
        if ko { "잠그기" } else { "Lock" },
        true,
        None::<&str>,
    )?;
    let quit = MenuItem::with_id(
        app,
        "quit",
        if ko {
            "Presto 끝내기"
        } else {
            "Quit Presto"
        },
        true,
        None::<&str>,
    )?;
    let sep = PredefinedMenuItem::separator(app)?;
    let sep2 = PredefinedMenuItem::separator(app)?;
    let menu = Menu::with_items(app, &[&open, &quick, &sep, &lock, &sep2, &quit])?;
    let icon = tauri::image::Image::from_bytes(include_bytes!("../icons/tray.png"))?;
    TrayIconBuilder::with_id("presto")
        .icon_templated(icon)
        .tooltip("Presto")
        .menu(&menu)
        .show_menu_on_left_click(true)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open" => show_main(app),
            "quick" => toggle_quick(app),
            "lock" => {
                let core = app.state::<Arc<AppCore>>().inner().clone();
                std::thread::spawn(move || {
                    let _ = core.lock();
                });
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .build(app)?;
    Ok(())
}

#[cfg(desktop)]
fn sys_locale_ko() -> bool {
    std::env::var("LANG")
        .map(|l| l.starts_with("ko"))
        .unwrap_or(false)
        || std::process::Command::new("defaults")
            .args(["read", "-g", "AppleLanguages"])
            .output()
            .ok()
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .and_then(|s| s.lines().nth(1).map(|l| l.contains("ko")))
            .unwrap_or(false)
}

#[cfg(desktop)]
fn app_menu(app: &AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
    let ko = sys_locale_ko();
    let t = |k: &'static str, e: &'static str| if ko { k } else { e };
    let about = PredefinedMenuItem::about(app, Some(t("Presto 정보", "About Presto")), None)?;
    let settings = MenuItem::with_id(
        app,
        "menu:settings",
        t("설정…", "Settings…"),
        true,
        Some("CmdOrCtrl+,"),
    )?;
    let app_menu = Submenu::with_items(
        app,
        "Presto",
        true,
        &[
            &about,
            &PredefinedMenuItem::separator(app)?,
            &settings,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::hide(app, None)?,
            &PredefinedMenuItem::hide_others(app, None)?,
            &PredefinedMenuItem::show_all(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::quit(app, None)?,
        ],
    )?;
    let file = Submenu::with_items(
        app,
        t("파일", "File"),
        true,
        &[
            &MenuItem::with_id(
                app,
                "menu:new",
                t("새 항목", "New Item"),
                true,
                Some("CmdOrCtrl+N"),
            )?,
            &MenuItem::with_id(
                app,
                "menu:open-share",
                t("공유받은 항목 열기…", "Open Shared Item…"),
                true,
                Some("CmdOrCtrl+O"),
            )?,
            &MenuItem::with_id(
                app,
                "menu:import",
                t("가져오기…", "Import…"),
                true,
                None::<&str>,
            )?,
            &MenuItem::with_id(
                app,
                "menu:export",
                t("내보내기…", "Export…"),
                true,
                None::<&str>,
            )?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(
                app,
                "menu:lock",
                t("잠그기", "Lock"),
                true,
                Some("CmdOrCtrl+L"),
            )?,
            &PredefinedMenuItem::close_window(app, None)?,
        ],
    )?;
    let copy_password = format!(
        "{} ({})",
        t("비밀번호 복사", "Copy Password"),
        if cfg!(target_os = "macos") {
            "⌘C"
        } else {
            "Ctrl+C"
        }
    );
    let item = Submenu::with_items(
        app,
        t("항목", "Item"),
        true,
        &[
            &MenuItem::with_id(
                app,
                "menu:open-fill",
                t("열고 채우기", "Open and Fill"),
                true,
                Some("CmdOrCtrl+Enter"),
            )?,
            &MenuItem::with_id(app, "menu:copy-password", copy_password, true, None::<&str>)?,
            &MenuItem::with_id(
                app,
                "menu:copy-username",
                t("아이디 복사", "Copy Username"),
                true,
                Some("CmdOrCtrl+Shift+C"),
            )?,
            &MenuItem::with_id(
                app,
                "menu:copy-code",
                t("일회용 코드 복사", "Copy One-Time Code"),
                true,
                Some("CmdOrCtrl+Alt+C"),
            )?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(
                app,
                "menu:edit",
                t("편집", "Edit"),
                true,
                Some("CmdOrCtrl+E"),
            )?,
            &MenuItem::with_id(
                app,
                "menu:generator",
                t("비밀번호 만들기", "Generate Password"),
                true,
                None::<&str>,
            )?,
        ],
    )?;
    let view = Submenu::with_items(
        app,
        t("보기", "View"),
        true,
        &[
            &MenuItem::with_id(
                app,
                "menu:sidebar",
                t("사이드바 보기·가리기", "Show or Hide Sidebar"),
                true,
                Some("Ctrl+CmdOrCtrl+S"),
            )?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(
                app,
                "menu:watchtower",
                t("보안 점검", "Security Check"),
                true,
                None::<&str>,
            )?,
            &MenuItem::with_id(
                app,
                "menu:activity",
                t("활동 기록", "Activity"),
                true,
                None::<&str>,
            )?,
        ],
    )?;
    let edit = Submenu::with_items(
        app,
        t("편집", "Edit"),
        true,
        &[
            &PredefinedMenuItem::undo(app, None)?,
            &PredefinedMenuItem::redo(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::cut(app, None)?,
            &PredefinedMenuItem::copy(app, None)?,
            &PredefinedMenuItem::paste(app, None)?,
            &PredefinedMenuItem::select_all(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(
                app,
                "menu:find",
                t("찾기", "Find"),
                true,
                Some("CmdOrCtrl+F"),
            )?,
        ],
    )?;
    let window = Submenu::with_items(
        app,
        t("윈도우", "Window"),
        true,
        &[
            &PredefinedMenuItem::minimize(app, None)?,
            &MenuItem::with_id(
                app,
                "menu:quick",
                t("빠른 찾기", "Quick Access"),
                true,
                None::<&str>,
            )?,
        ],
    )?;
    Menu::with_items(app, &[&app_menu, &file, &edit, &item, &view, &window])
}

#[cfg(desktop)]
fn shortcut(app: &AppHandle) -> tauri::Result<()> {
    use tauri_plugin_global_shortcut::{
        Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState,
    };
    #[cfg(target_os = "macos")]
    let mods = Modifiers::SUPER | Modifiers::SHIFT;
    #[cfg(not(target_os = "macos"))]
    let mods = Modifiers::CONTROL | Modifiers::SHIFT;
    let wanted = Shortcut::new(Some(mods), Code::Space);
    app.plugin(
        tauri_plugin_global_shortcut::Builder::new()
            .with_handler(move |app, sc, event| {
                if *sc == wanted && event.state() == ShortcutState::Pressed {
                    toggle_quick(app);
                }
            })
            .build(),
    )?;
    if let Err(e) = app.global_shortcut().register(wanted) {
        eprintln!("presto: quick access shortcut not registered: {e}");
    }
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let core = Arc::new(AppCore::new());
    #[cfg(mobile)]
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_presto_device::init())
        .plugin(tauri_plugin_barcode_scanner::init());
    #[cfg(desktop)]
    let builder = tauri::Builder::default();
    let builder = builder
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(core.clone())
        .manage(Opened::default())
        .manage(Buddy::default())
        .manage(guide_state())
        .on_page_load(|webview, payload| {
            if webview.label() == "main"
                && matches!(payload.event(), tauri::webview::PageLoadEvent::Finished)
                && let Some(path) = webview.app_handle().state::<Opened>().peek()
            {
                let _ = webview.emit_to("main", "open-file", json_path(&path));
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::hello,
            commands::status,
            commands::setup_create,
            commands::setup_save_kit,
            commands::setup_finish,
            commands::unlock,
            commands::unlock_biometric,
            commands::enable_biometric,
            commands::decline_biometric,
            commands::disable_biometric,
            commands::set_verify_days,
            commands::open_autofill_settings,
            commands::pair_offer,
            commands::pair_cancel,
            commands::pair_join,
            commands::pair_finish,
            commands::peer_forget,
            commands::peers_sync,
            commands::lock,
            commands::set_auto_lock,
            commands::recovery_check,
            commands::recovery_from_file,
            commands::recover_finish,
            commands::change_password,
            commands::secret_key_show,
            commands::recovery_new_start,
            commands::recovery_new_save_kit,
            commands::recovery_new_confirm,
            commands::recovery_new_cancel,
            commands::emergency_kit,
            commands::default_folder,
            commands::reset,
            commands::items_list,
            commands::item_open,
            commands::item_reveal,
            commands::item_copy,
            commands::copy_text,
            commands::item_totp,
            commands::item_draft,
            commands::item_new_draft,
            commands::item_save,
            commands::item_delete,
            commands::item_passkey_delete,
            commands::item_favorite,
            commands::items_delete,
            commands::items_favorite,
            commands::items_restore,
            commands::items_purge,
            commands::item_set_access,
            commands::activity,
            commands::generate,
            commands::strength,
            commands::import_preview,
            commands::import_commit,
            commands::import_candidates,
            commands::trash_export,
            commands::browsers_installed,
            commands::open_export_page,
            commands::open_in_browser,
            commands::take_opened_file,
            commands::export,
            commands::check,
            commands::check_breached,
            commands::share_key,
            commands::share_inspect,
            commands::share_item,
            commands::receive_preview,
            commands::receive_commit,
            commands::sync_set,
            commands::sync_off,
            commands::sync_now,
            commands::set_agent_default,
            commands::ui_set,
            commands::set_always_while_locked,
            commands::prompt_answer,
            commands::show_main,
            commands::hide_quick,
            commands::buddy_show,
            commands::ax_state,
            commands::ax_guide,
            commands::buddy_drag,
            commands::pointer_next,
            commands::pointer_hide,
            commands::buddy_done,
            commands::buddy_hide,
            commands::browser_connected,
        ]);
    #[cfg(desktop)]
    let builder = builder
        .menu(app_menu)
        .on_menu_event(|app, event| {
            let id = event.id().as_ref().to_owned();
            if let Some(action) = id.strip_prefix("menu:") {
                match action {
                    "quick" => toggle_quick(app),
                    "lock" => {
                        let core = app.state::<Arc<AppCore>>().inner().clone();
                        std::thread::spawn(move || {
                            let _ = core.lock();
                        });
                    }
                    other => {
                        show_main(app);
                        let _ = app.emit_to("main", "menu", json!({ "action": other }));
                    }
                }
            }
        })
        .on_window_event(|window, event| match event {
            WindowEvent::CloseRequested { api, .. } => {
                api.prevent_close();
                let _ = window.hide();
            }
            WindowEvent::Focused(false) if window.label() == "quick" => {
                let _ = window.hide();
            }
            _ => {}
        });
    let builder = builder.setup(move |app| {
        let handle = app.handle().clone();
        #[cfg(any(target_os = "windows", target_os = "linux"))]
        if let Some(main) = handle.get_webview_window("main") {
            let _ = main.set_decorations(false);
            let _ = main.set_shadow(true);
        }
        #[cfg(desktop)]
        if let Some(path) = opened_from_args() {
            handle.state::<Opened>().set(path);
        }
        let emitter = handle.clone();
        core.set_notify(Arc::new(move |event, payload| {
            let _ = emitter.emit(event, payload);
        }));
        #[cfg(all(unix, desktop))]
        start_bridge(&handle, core.clone());
        #[cfg(desktop)]
        start_peers(&handle, core.clone());
        #[cfg(desktop)]
        tray(&handle)?;
        #[cfg(desktop)]
        shortcut(&handle)?;
        #[cfg(target_os = "macos")]
        {
            let c = core.clone();
            system::lock_on_sleep(Arc::new(move || {
                let c = c.clone();
                std::thread::spawn(move || {
                    let _ = c.lock();
                });
            }));
            for label in ["buddy", "pointer", "ghost"] {
                if let Some(w) = handle.get_webview_window(label)
                    && let Ok(ns) = w.ns_window()
                {
                    system::float_without_activating(ns as usize);
                }
            }
        }
        let watcher = core.clone();
        std::thread::spawn(move || {
            let mut tick = 0u64;
            loop {
                std::thread::sleep(Duration::from_secs(15));
                watcher.watch();
                tick += 1;
                if tick.is_multiple_of(4) {
                    watcher.sync_tick();
                }
            }
        });
        Ok(())
    });
    let app = builder
        .build(tauri::generate_context!())
        .expect("error while building Presto");
    app.run(|app, event| {
        #[cfg(target_os = "macos")]
        match &event {
            RunEvent::Reopen { .. } => show_main(app),
            RunEvent::Opened { urls } => {
                if let Some(path) = urls
                    .iter()
                    .filter(|u| u.scheme() == "file")
                    .find_map(|u| u.to_file_path().ok())
                {
                    open_file(app, path.to_string_lossy().into_owned());
                }
            }
            _ => {}
        }
        let _ = (app, &event);
    });
}
