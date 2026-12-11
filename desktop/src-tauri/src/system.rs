use std::ptr::NonNull;
use std::sync::Arc;

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{AnyThread, ClassType, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{
    NSApp, NSDragOperation, NSDraggingContext, NSDraggingItem, NSDraggingSession, NSDraggingSource,
    NSEvent, NSEventModifierFlags, NSEventType, NSPanel, NSRunningApplication, NSWindow,
    NSWindowCollectionBehavior, NSWindowStyleMask, NSWorkspace,
    NSWorkspaceScreensDidSleepNotification, NSWorkspaceSessionDidResignActiveNotification,
    NSWorkspaceWillSleepNotification,
};
use objc2_foundation::{
    NSArray, NSDictionary, NSDistributedNotificationCenter, NSFileManager, NSNotification,
    NSNumber, NSPoint, NSRect, NSSize, NSString, NSURL,
};

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "PrestoDragSource"]
    struct DragSource;

    unsafe impl NSObjectProtocol for DragSource {}

    unsafe impl NSDraggingSource for DragSource {
        #[unsafe(method(draggingSession:sourceOperationMaskForDraggingContext:))]
        fn mask(
            &self,
            _session: &NSDraggingSession,
            _context: NSDraggingContext,
        ) -> NSDragOperation {
            NSDragOperation::Copy | NSDragOperation::Generic
        }
    }
);

define_class!(
    #[unsafe(super(NSPanel))]
    #[thread_kind = MainThreadOnly]
    #[name = "PrestoFloatingPanel"]
    struct FloatingPanel;

    impl FloatingPanel {
        #[unsafe(method(canBecomeKeyWindow))]
        fn can_become_key(&self) -> bool {
            true
        }

        #[unsafe(method(canBecomeMainWindow))]
        fn can_become_main(&self) -> bool {
            false
        }
    }
);

pub fn float_without_activating(window: usize) {
    unsafe {
        let raw = window as *mut AnyObject;
        unsafe extern "C" {
            fn object_setClass(object: *mut AnyObject, class: *const objc2::runtime::AnyClass);
        }
        object_setClass(raw, FloatingPanel::class());
        let panel = &*(window as *const NSPanel);
        panel.setStyleMask(panel.styleMask() | NSWindowStyleMask::NonactivatingPanel);
        panel.setFloatingPanel(true);
        panel.setHidesOnDeactivate(false);
        panel.setBecomesKeyOnlyIfNeeded(true);
        panel.setCollectionBehavior(
            NSWindowCollectionBehavior::CanJoinAllSpaces
                | NSWindowCollectionBehavior::FullScreenAuxiliary
                | NSWindowCollectionBehavior::Stationary
                | NSWindowCollectionBehavior::IgnoresCycle,
        );
    }
}

pub fn app_bundle() -> Option<std::path::PathBuf> {
    let exe = std::env::current_exe().ok()?;
    exe.ancestors()
        .find(|p| p.extension().is_some_and(|e| e == "app"))
        .map(|p| p.to_path_buf())
}

pub fn drag_app(window: usize) {
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let Some(bundle) = app_bundle() else {
        return;
    };
    unsafe {
        let window = &*(window as *const NSWindow);
        let Some(view) = window.contentView() else {
            return;
        };
        let path = NSString::from_str(&bundle.to_string_lossy());
        let url = NSURL::fileURLWithPath_isDirectory(&path, true);
        let icon = NSWorkspace::sharedWorkspace().iconForFile(&path);
        let side = 64.0;
        icon.setSize(NSSize::new(side, side));
        let at = window.mouseLocationOutsideOfEventStream();
        let item = NSDraggingItem::initWithPasteboardWriter(
            NSDraggingItem::alloc(),
            &ProtocolObject::from_retained(url),
        );
        item.setDraggingFrame_contents(
            NSRect::new(
                NSPoint::new(at.x - side / 2.0, at.y - side / 2.0),
                NSSize::new(side, side),
            ),
            Some(&*icon),
        );
        let items = NSArray::from_retained_slice(&[item]);
        let stamp = NSApp(mtm)
            .currentEvent()
            .map(|e| e.timestamp())
            .unwrap_or(0.0);
        let Some(event) = NSEvent::mouseEventWithType_location_modifierFlags_timestamp_windowNumber_context_eventNumber_clickCount_pressure(
            NSEventType::LeftMouseDragged,
            at,
            NSEventModifierFlags::empty(),
            stamp,
            window.windowNumber(),
            None,
            0,
            1,
            1.0,
        ) else {
            return;
        };
        let source: Retained<DragSource> = msg_send![DragSource::alloc(mtm), init];
        view.beginDraggingSessionWithItems_event_source(
            &items,
            &event,
            ProtocolObject::from_ref(&*source),
        );
        std::mem::forget(source);
    }
}

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    fn AXIsProcessTrusted() -> bool;
}

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGWindowListCopyWindowInfo(option: u32, relative: u32) -> *mut AnyObject;
}

pub fn ax_trusted() -> bool {
    unsafe { AXIsProcessTrusted() }
}

pub fn settings_frame() -> Option<(f64, f64, f64, f64)> {
    objc2::rc::autoreleasepool(|_| unsafe {
        let id = NSString::from_str("com.apple.systempreferences");
        let pids: Vec<i32> = NSRunningApplication::runningApplicationsWithBundleIdentifier(&id)
            .iter()
            .map(|a| a.processIdentifier())
            .collect();
        if pids.is_empty() {
            return None;
        }
        let raw = CGWindowListCopyWindowInfo(1 | 16, 0);
        let list: Retained<NSArray<NSDictionary<NSString, AnyObject>>> =
            Retained::from_raw(raw.cast())?;
        let num = |d: &NSDictionary<NSString, AnyObject>, k: &str| -> Option<f64> {
            let v = d.objectForKey(&NSString::from_str(k))?;
            v.downcast_ref::<NSNumber>().map(|n| n.doubleValue())
        };
        list.iter().find_map(|w| {
            let pid = num(&w, "kCGWindowOwnerPID")? as i32;
            if !pids.contains(&pid) || num(&w, "kCGWindowLayer")? != 0.0 {
                return None;
            }
            let b = w.objectForKey(&NSString::from_str("kCGWindowBounds"))?;
            let b: &NSDictionary<NSString, AnyObject> = &*(Retained::as_ptr(&b).cast());
            let (x, y, wd, h) = (
                num(b, "X")?,
                num(b, "Y")?,
                num(b, "Width")?,
                num(b, "Height")?,
            );
            (wd > 300.0 && h > 200.0).then_some((x, y, wd, h))
        })
    })
}

pub fn lock_on_sleep(lock: Arc<dyn Fn() + Send + Sync>) {
    let block = RcBlock::new(move |_n: NonNull<NSNotification>| lock());
    unsafe {
        let center = NSWorkspace::sharedWorkspace().notificationCenter();
        for name in [
            NSWorkspaceWillSleepNotification,
            NSWorkspaceScreensDidSleepNotification,
            NSWorkspaceSessionDidResignActiveNotification,
        ] {
            let token =
                center.addObserverForName_object_queue_usingBlock(Some(name), None, None, &block);
            std::mem::forget(token);
        }
        let distributed = NSDistributedNotificationCenter::defaultCenter();
        let name = NSString::from_str("com.apple.screenIsLocked");
        let token =
            distributed.addObserverForName_object_queue_usingBlock(Some(&name), None, None, &block);
        std::mem::forget(token);
    }
}

pub fn trash(path: &std::path::Path) -> Result<(), String> {
    objc2::rc::autoreleasepool(|_| {
        let url = NSURL::from_file_path(path).ok_or_else(|| "not a file path".to_owned())?;
        NSFileManager::defaultManager()
            .trashItemAtURL_resultingItemURL_error(&url, None)
            .map_err(|e| e.localizedDescription().to_string())
    })
}
