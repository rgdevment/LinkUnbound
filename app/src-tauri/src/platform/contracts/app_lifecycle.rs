use tauri::{App, AppHandle, RunEvent, Runtime};

pub trait AppLifecycle {
    fn before_the_window(&self);

    fn started<R: Runtime>(&self, app: &AppHandle<R>, errand: bool);

    fn built<R: Runtime>(&self, app: &mut App<R>, errand: bool);

    /// Gets every event: `RunEvent::Opened` exists only on macOS, so only `macos/` names it.
    fn ran<R: Runtime>(&self, app: &AppHandle<R>, event: &RunEvent);
}
