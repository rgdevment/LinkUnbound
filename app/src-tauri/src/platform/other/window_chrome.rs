use crate::platform::{Current, WindowChrome};
use tauri::{Runtime, WebviewWindow};

impl WindowChrome for Current {
    fn dress<R: Runtime>(&self, _window: &WebviewWindow<R>, _dark: Option<bool>) {}

    fn drop_the_title_icon<R: Runtime>(&self, _window: &WebviewWindow<R>) {}

    /// `set_focus` already brings it up here.
    fn bring_forward<R: Runtime>(&self, _window: &WebviewWindow<R>, _leave: Option<&str>) {}

    /// An owned window here would go with its owner, and `set_focus` already keeps it over.
    fn keep_over<R: Runtime>(&self, _window: &WebviewWindow<R>, _under: &WebviewWindow<R>) {}
}
