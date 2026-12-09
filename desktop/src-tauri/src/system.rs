use std::ptr::NonNull;
use std::sync::Arc;

use block2::RcBlock;
use objc2_app_kit::{
    NSWorkspace, NSWorkspaceScreensDidSleepNotification,
    NSWorkspaceSessionDidResignActiveNotification, NSWorkspaceWillSleepNotification,
};
use objc2_foundation::{
    NSDistributedNotificationCenter, NSFileManager, NSNotification, NSString, NSURL,
};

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
