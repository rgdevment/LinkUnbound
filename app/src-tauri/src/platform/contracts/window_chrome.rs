use tauri::{Runtime, WebviewWindow};

pub trait WindowChrome {
    /// Hops to the main thread and finds the window again by its label.
    fn dress<R: Runtime>(&self, window: &WebviewWindow<R>, dark: Option<bool>);

    fn drop_the_title_icon<R: Runtime>(&self, window: &WebviewWindow<R>);
}
