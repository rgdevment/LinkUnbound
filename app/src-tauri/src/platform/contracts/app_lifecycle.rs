use tauri::plugin::TauriPlugin;
use tauri::{App, AppHandle, RunEvent, Runtime};

/// A hook does nothing unless a system has something to do at that moment.
pub trait AppLifecycle {
    fn before_the_window(&self) {}

    /// Keeps settings to one copy: a second one hands its arguments to the first and leaves.
    fn one_copy<R: Runtime>(
        &self,
        told: impl Fn(&AppHandle<R>, Vec<String>) + Send + Sync + 'static,
    ) -> TauriPlugin<R> {
        tauri_plugin_single_instance::init(move |app, args, _cwd| told(app, args))
    }

    fn started<R: Runtime>(&self, _app: &AppHandle<R>, _errand: bool) {}

    fn built<R: Runtime>(&self, _app: &mut App<R>, _errand: bool) {}

    /// Gets every event: `RunEvent::Opened` exists only on macOS, so only `macos/` names it.
    fn ran<R: Runtime>(&self, _app: &AppHandle<R>, _event: &RunEvent) {}
}
