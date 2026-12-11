use std::ffi::c_void;
use std::time::{Duration, Instant};

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_app_kit::{NSRunningApplication, NSWorkspace};
use objc2_foundation::{NSArray, NSDictionary, NSNumber, NSString};

type Ref = *const c_void;

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    fn AXUIElementCreateApplication(pid: i32) -> Ref;
    fn AXUIElementCopyAttributeValue(element: Ref, attribute: Ref, value: *mut Ref) -> i32;
    fn AXUIElementSetAttributeValue(element: Ref, attribute: Ref, value: Ref) -> i32;
    fn AXUIElementSetMessagingTimeout(element: Ref, seconds: f32) -> i32;
    fn AXValueGetValue(value: Ref, kind: u32, out: *mut c_void) -> bool;
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFRelease(value: Ref);
    fn CFRetain(value: Ref) -> Ref;
    fn CFGetTypeID(value: Ref) -> usize;
    fn CFStringGetTypeID() -> usize;
    fn CFArrayGetTypeID() -> usize;
    fn CFArrayGetCount(array: Ref) -> isize;
    fn CFArrayGetValueAtIndex(array: Ref, index: isize) -> Ref;
    static kCFBooleanTrue: Ref;
}

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGWindowListCopyWindowInfo(option: u32, relative: u32) -> *mut AnyObject;
}

pub type Frame = (f64, f64, f64, f64);

struct El(Ref);

impl Drop for El {
    fn drop(&mut self) {
        unsafe { CFRelease(self.0) }
    }
}

fn cf(text: &str) -> Retained<NSString> {
    NSString::from_str(text)
}

fn name(text: &NSString) -> Ref {
    text as *const NSString as Ref
}

impl El {
    fn app(pid: i32) -> Option<El> {
        let raw = unsafe { AXUIElementCreateApplication(pid) };
        if raw.is_null() {
            return None;
        }
        unsafe { AXUIElementSetMessagingTimeout(raw, 0.25) };
        Some(El(raw))
    }

    fn get(&self, attribute: &str) -> Option<El> {
        let key = cf(attribute);
        let mut out: Ref = std::ptr::null();
        let status = unsafe { AXUIElementCopyAttributeValue(self.0, name(&key), &mut out) };
        (status == 0 && !out.is_null()).then(|| El(out))
    }

    fn text(&self, attribute: &str) -> Option<String> {
        let v = self.get(attribute)?;
        if unsafe { CFGetTypeID(v.0) != CFStringGetTypeID() } {
            return None;
        }
        let s = unsafe { &*(v.0 as *const NSString) };
        Some(s.to_string())
    }

    fn list(&self, attribute: &str) -> Vec<El> {
        let Some(v) = self.get(attribute) else {
            return Vec::new();
        };
        if unsafe { CFGetTypeID(v.0) != CFArrayGetTypeID() } {
            return Vec::new();
        }
        let n = unsafe { CFArrayGetCount(v.0) };
        (0..n)
            .map(|i| El(unsafe { CFRetain(CFArrayGetValueAtIndex(v.0, i)) }))
            .collect()
    }

    fn frame(&self) -> Option<Frame> {
        let mut point = [0f64; 2];
        let mut size = [0f64; 2];
        let p = self.get("AXPosition")?;
        let s = self.get("AXSize")?;
        unsafe {
            if !AXValueGetValue(p.0, 1, point.as_mut_ptr().cast())
                || !AXValueGetValue(s.0, 2, size.as_mut_ptr().cast())
            {
                return None;
            }
        }
        (size[0] > 1.0 && size[1] > 1.0).then_some((point[0], point[1], size[0], size[1]))
    }

    fn turn_on(&self, attribute: &str) {
        let key = cf(attribute);
        unsafe { AXUIElementSetAttributeValue(self.0, name(&key), kCFBooleanTrue) };
    }
}

fn plain(text: &str) -> String {
    text.trim()
        .replace("...", "…")
        .trim_end_matches('…')
        .trim()
        .to_lowercase()
}

pub fn pid_of(bundle: &str) -> Option<i32> {
    NSRunningApplication::runningApplicationsWithBundleIdentifier(&cf(bundle))
        .iter()
        .next()
        .map(|a| a.processIdentifier())
}

pub fn front_pid() -> Option<i32> {
    NSWorkspace::sharedWorkspace()
        .frontmostApplication()
        .map(|a| a.processIdentifier())
}

pub fn wake(pid: i32) {
    if let Some(app) = El::app(pid) {
        app.turn_on("AXEnhancedUserInterface");
        app.turn_on("AXManualAccessibility");
    }
}

pub fn window(pid: i32) -> Option<Frame> {
    let app = El::app(pid)?;
    app.get("AXFocusedWindow")
        .or_else(|| app.get("AXMainWindow"))
        .and_then(|w| w.frame())
}

const PRESSABLE: [&str; 7] = [
    "AXButton",
    "AXLink",
    "AXMenuItem",
    "AXMenuBarItem",
    "AXMenuButton",
    "AXPopUpButton",
    "AXRadioButton",
];

pub fn find(pid: i32, labels: &[&str], menu_bar: bool) -> Option<(Frame, String)> {
    let app = El::app(pid)?;
    let want: Vec<String> = labels.iter().map(|l| plain(l)).collect();
    let deadline = Instant::now() + Duration::from_millis(220);
    let mut queue: std::collections::VecDeque<(El, u8)> = std::collections::VecDeque::new();
    if menu_bar {
        if let Some(bar) = app.get("AXMenuBar") {
            queue.push_back((bar, 0));
        }
    } else {
        for w in app.list("AXWindows") {
            queue.push_back((w, 0));
        }
    }
    let mut seen = 0;
    while let Some((el, depth)) = queue.pop_front() {
        seen += 1;
        if seen > 6000 || Instant::now() > deadline {
            break;
        }
        let role = el.text("AXRole").unwrap_or_default();
        if PRESSABLE.contains(&role.as_str()) {
            for attribute in ["AXTitle", "AXDescription", "AXValue"] {
                if let Some(t) = el.text(attribute)
                    && want.contains(&plain(&t))
                    && let Some(f) = el.frame()
                {
                    return Some((f, t));
                }
            }
        }
        if depth < 40 {
            for c in el.list("AXChildren") {
                queue.push_back((c, depth + 1));
            }
        }
    }
    None
}

pub fn system_prompt() -> Option<Frame> {
    objc2::rc::autoreleasepool(|_| unsafe {
        let raw = CGWindowListCopyWindowInfo(1 | 16, 0);
        let list: Retained<NSArray<NSDictionary<NSString, AnyObject>>> =
            Retained::from_raw(raw.cast())?;
        let num = |d: &NSDictionary<NSString, AnyObject>, k: &str| -> Option<f64> {
            let v = d.objectForKey(&cf(k))?;
            v.downcast_ref::<NSNumber>().map(|n| n.doubleValue())
        };
        list.iter().find_map(|w| {
            let owner = w.objectForKey(&cf("kCGWindowOwnerName"))?;
            let owner = owner.downcast_ref::<NSString>()?.to_string();
            let known = ["SecurityAgent", "coreautha", "LocalAuthentication"];
            if !known.iter().any(|k| owner.contains(k)) {
                return None;
            }
            let b = w.objectForKey(&cf("kCGWindowBounds"))?;
            let b: &NSDictionary<NSString, AnyObject> = &*(Retained::as_ptr(&b).cast());
            let f = (
                num(b, "X")?,
                num(b, "Y")?,
                num(b, "Width")?,
                num(b, "Height")?,
            );
            (f.2 > 150.0 && f.3 > 80.0).then_some(f)
        })
    })
}

pub fn window_of(pid: i32) -> Option<Frame> {
    objc2::rc::autoreleasepool(|_| unsafe {
        let raw = CGWindowListCopyWindowInfo(1 | 16, 0);
        let list: Retained<NSArray<NSDictionary<NSString, AnyObject>>> =
            Retained::from_raw(raw.cast())?;
        let num = |d: &NSDictionary<NSString, AnyObject>, k: &str| -> Option<f64> {
            let v = d.objectForKey(&cf(k))?;
            v.downcast_ref::<NSNumber>().map(|n| n.doubleValue())
        };
        list.iter().find_map(|w| {
            if num(&w, "kCGWindowOwnerPID")? as i32 != pid || num(&w, "kCGWindowLayer")? != 0.0 {
                return None;
            }
            let b = w.objectForKey(&cf("kCGWindowBounds"))?;
            let b: &NSDictionary<NSString, AnyObject> = &*(Retained::as_ptr(&b).cast());
            let f = (
                num(b, "X")?,
                num(b, "Y")?,
                num(b, "Width")?,
                num(b, "Height")?,
            );
            (f.2 > 300.0 && f.3 > 200.0).then_some(f)
        })
    })
}
