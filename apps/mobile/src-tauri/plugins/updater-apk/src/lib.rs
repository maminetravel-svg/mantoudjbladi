//! In-app updates for the sideloaded APK (plan 15.5). All work happens in the
//! Kotlin plugin; the frontend calls `plugin:updater-apk|download_and_install`.

use tauri::{
    Runtime,
    plugin::{Builder, TauriPlugin},
};

#[cfg(target_os = "android")]
const PLUGIN_IDENTIFIER: &str = "dz.mantoudj.updater";

pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("updater-apk")
        .setup(|_app, _api| {
            #[cfg(target_os = "android")]
            _api.register_android_plugin(PLUGIN_IDENTIFIER, "UpdaterPlugin")?;
            Ok(())
        })
        .build()
}
