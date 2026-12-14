use std::sync::Arc;

use serde_json::Value;
use tauri::State;

use crate::app::{AppCore, Draft, Fail, GenOptions};

pub type Shared = Arc<AppCore>;

async fn blocking<F>(f: F) -> Result<Value, Fail>
where
    F: FnOnce() -> anyhow::Result<Value> + Send + 'static,
{
    tauri::async_runtime::spawn_blocking(f)
        .await
        .map_err(|e| Fail {
            code: "other",
            message: e.to_string(),
        })?
        .map_err(Fail::from)
}

macro_rules! commands {
    ($( $name:ident ( $($arg:ident : $ty:ty),* ) ;)*) => {
        $(
            #[tauri::command]
            pub async fn $name(core: State<'_, Shared>, $($arg: $ty),*) -> Result<Value, Fail> {
                let c = core.inner().clone();
                blocking(move || c.$name($($arg),*)).await
            }
        )*
    };
}

commands! {
    hello(lang: String);
    status();
    setup_create(password: String, confirm: String);
    setup_save_kit(path: String);
    setup_finish();
    unlock(password: String);
    unlock_biometric(reason: String);
    enable_biometric(reason: String);
    decline_biometric();
    disable_biometric();
    set_verify_days(days: u32);
    open_autofill_settings();
    pair_offer();
    pair_cancel();
    pair_join(code: String);
    pair_finish(password: String);
    peer_forget(device: String);
    peers_sync();
    lock();
    set_auto_lock(minutes: u64);
    recovery_check(words: String);
    recovery_from_file(path: String);
    recover_finish(words: String, password: String, confirm: String);
    change_password(current: String, password: String, confirm: String);
    secret_key_show(password: String);
    recovery_new_start(password: String);
    recovery_new_save_kit(path: String);
    recovery_new_confirm(answers: Vec<String>);
    recovery_new_cancel();
    emergency_kit(words: String, people: u8, need: u8, folder: String);
    default_folder();
    reset(confirm: String);
    items_list();
    item_open(id: String);
    item_reveal(id: String, field: String);
    item_copy(id: String, field: String);
    copy_text(value: String, secret: bool);
    item_totp(id: String);
    item_draft(id: String);
    item_new_draft(kind: String);
    item_save(id: Option<String>, draft: Draft);
    item_delete(id: String);
    item_passkey_delete(id: String, credential_id: String);
    item_favorite(id: String, on: bool);
    items_delete(ids: Vec<String>);
    items_favorite(ids: Vec<String>, on: bool);
    items_restore(ids: Vec<String>);
    items_purge(ids: Vec<String>);
    item_set_access(id: String, access: Option<String>);
    activity(id: Option<String>);
    generate(options: GenOptions);
    strength(value: String);
    import_preview(path: String);
    import_commit(path: String);
    import_candidates();
    trash_export(path: String);
    export(path: String, format: String, passwords: bool, notes: bool, totp: bool, password: String);
    check();
    check_breached();
    share_key();
    share_inspect(key: String);
    share_item(id: String, key: String, from: String, password: String, path: String);
    receive_preview(path: String);
    receive_commit(path: String);
    sync_set(folder: String);
    sync_off();
    sync_now();
    set_agent_default(access: String);
    ui_set(key: String, value: Value);
    set_always_while_locked(on: bool, password: Option<String>);
    prompt_answer(prompt: u64, allow: bool);
}

#[tauri::command]
pub fn show_main(app: tauri::AppHandle) {
    crate::show_main(&app);
}

#[tauri::command]
pub fn ax_state() -> Option<bool> {
    crate::ax_state()
}

#[tauri::command]
pub fn pointer_next(app: tauri::AppHandle) {
    crate::pointer_next(&app);
}

#[tauri::command]
pub fn pointer_hide(app: tauri::AppHandle, back: bool) {
    crate::pointer_close(&app, back);
}

#[tauri::command]
pub fn buddy_drag(app: tauri::AppHandle) {
    crate::buddy_drag(&app);
}

#[tauri::command]
pub fn ax_guide(app: tauri::AppHandle) {
    crate::ax_guide(&app);
}

#[tauri::command]
pub fn buddy_show(app: tauri::AppHandle, guide: Value) {
    crate::buddy_open(&app, guide);
}

#[tauri::command]
pub fn buddy_done(app: tauri::AppHandle, mode: String, text: String) {
    crate::buddy_finish(&app, &mode, &text);
}

#[tauri::command]
pub fn buddy_hide(app: tauri::AppHandle, back: bool) {
    crate::buddy_close(&app, back);
}

#[tauri::command]
pub fn hide_quick(app: tauri::AppHandle) {
    crate::hide_quick(&app);
}

#[tauri::command]
pub fn browser_connected(app: tauri::AppHandle) -> bool {
    #[cfg(all(unix, desktop))]
    {
        use tauri::Manager;
        if let Some(server) = app.try_state::<presto_bridge::server::Server>() {
            return server.broadcast(serde_json::json!({ "event": "ping" })) > 0;
        }
    }
    let _ = app;
    false
}

#[tauri::command]
pub async fn browsers_installed() -> Result<Vec<crate::browsers::Browser>, Fail> {
    tauri::async_runtime::spawn_blocking(crate::browsers::installed)
        .await
        .map_err(|e| Fail {
            code: "other",
            message: e.to_string(),
        })
}

#[tauri::command]
pub async fn open_export_page(id: String) -> Result<(), Fail> {
    tauri::async_runtime::spawn_blocking(move || crate::browsers::open_export_page(&id))
        .await
        .map_err(|e| e.to_string())
        .and_then(|r| r)
        .map_err(|message| Fail {
            code: "other",
            message,
        })
}

#[tauri::command]
pub async fn open_in_browser(id: String, url: String) -> Result<(), Fail> {
    tauri::async_runtime::spawn_blocking(move || crate::browsers::open_in_browser(&id, &url))
        .await
        .map_err(|e| e.to_string())
        .and_then(|r| r)
        .map_err(|message| Fail {
            code: "other",
            message,
        })
}

#[tauri::command]
pub fn take_opened_file(opened: State<'_, crate::Opened>) -> Option<String> {
    opened.take()
}
