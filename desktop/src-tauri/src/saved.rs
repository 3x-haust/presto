use std::ffi::{CStr, c_char, c_void};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use objc2_foundation::{NSArray, NSString};
use serde_json::json;
use tauri::{AppHandle, Emitter};

type Callback =
    extern "C" fn(*const c_void, *mut c_void, usize, *mut c_void, *const u32, *const u64);

#[repr(C)]
struct Context {
    version: isize,
    info: *mut c_void,
    retain: *const c_void,
    release: *const c_void,
    describe: *const c_void,
}

#[link(name = "CoreServices", kind = "framework")]
unsafe extern "C" {
    fn FSEventStreamCreate(
        allocator: *const c_void,
        callback: Callback,
        context: *mut Context,
        paths: *const c_void,
        since: u64,
        latency: f64,
        flags: u32,
    ) -> *mut c_void;
    fn FSEventStreamSetDispatchQueue(stream: *mut c_void, queue: *mut c_void);
    fn FSEventStreamStart(stream: *mut c_void) -> bool;
    fn FSEventStreamStop(stream: *mut c_void);
    fn FSEventStreamInvalidate(stream: *mut c_void);
    fn FSEventStreamRelease(stream: *mut c_void);
}

unsafe extern "C" {
    fn dispatch_get_global_queue(identifier: isize, flags: usize) -> *mut c_void;
}

const SINCE_NOW: u64 = u64::MAX;
const NO_DEFER: u32 = 0x2;
const FILE_EVENTS: u32 = 0x10;
const CREATED: u32 = 0x100;
const RENAMED: u32 = 0x800;
const MODIFIED: u32 = 0x1000;
const IS_FILE: u32 = 0x10000;

struct Watch {
    stream: usize,
    app: AppHandle,
    home: PathBuf,
    sent: bool,
}

static WATCH: Mutex<Option<Watch>> = Mutex::new(None);

fn wanted(path: &Path, home: &Path) -> bool {
    let Ok(rest) = path.strip_prefix(home) else {
        return false;
    };
    if rest
        .components()
        .any(|c| c.as_os_str().to_string_lossy().starts_with('.'))
        || rest.starts_with("Library")
    {
        return false;
    }
    matches!(
        path.extension()
            .and_then(|e| e.to_str())
            .map(str::to_ascii_lowercase)
            .as_deref(),
        Some("csv" | "json")
    )
}

extern "C" fn on_events(
    _stream: *const c_void,
    _info: *mut c_void,
    count: usize,
    paths: *mut c_void,
    flags: *const u32,
    _ids: *const u64,
) {
    let paths = paths as *const *const c_char;
    for i in 0..count {
        let flag = unsafe { *flags.add(i) };
        if flag & IS_FILE == 0 || flag & (CREATED | RENAMED | MODIFIED) == 0 {
            continue;
        }
        let path = PathBuf::from(
            unsafe { CStr::from_ptr(*paths.add(i)) }
                .to_string_lossy()
                .into_owned(),
        );
        let mut watch = WATCH.lock().unwrap();
        let Some(w) = watch.as_mut() else { return };
        if w.sent || !wanted(&path, &w.home) || !path.is_file() {
            continue;
        }
        w.sent = true;
        let app = w.app.clone();
        std::thread::spawn(move || settle_then_send(app, path));
        return;
    }
}

fn settle_then_send(app: AppHandle, path: PathBuf) {
    let started = Instant::now();
    let mut last = None;
    while started.elapsed() < Duration::from_secs(10) {
        std::thread::sleep(Duration::from_millis(400));
        let size = std::fs::metadata(&path).ok().map(|m| m.len());
        if size.is_some_and(|s| s > 0) && size == last {
            break;
        }
        last = size;
    }
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let _ = app.emit_to(
        "main",
        "export-saved",
        json!({ "path": path, "name": name }),
    );
}

pub fn watch(app: &AppHandle) {
    stop();
    let Some(home) = dirs::home_dir() else { return };
    let paths = NSArray::from_retained_slice(&[NSString::from_str(&home.to_string_lossy())]);
    let mut context = Context {
        version: 0,
        info: std::ptr::null_mut(),
        retain: std::ptr::null(),
        release: std::ptr::null(),
        describe: std::ptr::null(),
    };
    unsafe {
        let stream = FSEventStreamCreate(
            std::ptr::null(),
            on_events,
            &mut context,
            &*paths as *const NSArray<NSString> as *const c_void,
            SINCE_NOW,
            0.3,
            NO_DEFER | FILE_EVENTS,
        );
        if stream.is_null() {
            return;
        }
        *WATCH.lock().unwrap() = Some(Watch {
            stream: stream as usize,
            app: app.clone(),
            home,
            sent: false,
        });
        FSEventStreamSetDispatchQueue(stream, dispatch_get_global_queue(0, 0));
        FSEventStreamStart(stream);
    }
}

pub fn stop() {
    let Some(w) = WATCH.lock().unwrap().take() else {
        return;
    };
    let stream = w.stream as *mut c_void;
    unsafe {
        FSEventStreamStop(stream);
        FSEventStreamInvalidate(stream);
        FSEventStreamRelease(stream);
    }
}
