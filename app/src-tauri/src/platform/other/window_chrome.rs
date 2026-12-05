use crate::platform::{Current, WindowChrome};
use tauri::{Runtime, WebviewWindow};

impl WindowChrome for Current {
    fn dress<R: Runtime>(&self, _window: &WebviewWindow<R>, _dark: Option<bool>) {}

    fn drop_the_title_icon<R: Runtime>(&self, _window: &WebviewWindow<R>) {}
}
