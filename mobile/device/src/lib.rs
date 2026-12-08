use tauri::Runtime;
use tauri::plugin::{Builder, TauriPlugin};

#[cfg(mobile)]
mod native;

#[cfg(target_os = "ios")]
tauri::ios_plugin_binding!(init_plugin_presto_device);

pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("presto-device")
        .setup(|_app, _api| {
            #[cfg(target_os = "android")]
            let handle = _api.register_android_plugin("dev.presto.device", "DevicePlugin")?;
            #[cfg(target_os = "ios")]
            let handle = _api.register_ios_plugin(init_plugin_presto_device)?;
            #[cfg(mobile)]
            presto_local::platform::install(std::sync::Arc::new(native::Native::new(handle)));
            Ok(())
        })
        .build()
}
