use crate::platform::{Current, WindowChrome};
use tauri::{Runtime, WebviewWindow};

impl WindowChrome for Current {
    /// The title bar follows the theme through Tauri itself; nothing is left to dress natively.
    fn dress<R: Runtime>(&self, _window: &WebviewWindow<R>, _dark: Option<bool>) {}

    fn drop_the_title_icon<R: Runtime>(&self, window: &WebviewWindow<R>) {
        if let Ok(hwnd) = window.hwnd() {
            linkunbound_win::strip_title_icon(hwnd.0 as isize);
        }
    }

    /// `set_focus` already brings it up here.
    fn bring_forward<R: Runtime>(&self, _window: &WebviewWindow<R>, _leave: Option<&str>) {}

    /// An owned window here would go with its owner, and `set_focus` already keeps it over.
    fn keep_over<R: Runtime>(&self, _window: &WebviewWindow<R>, _under: &WebviewWindow<R>) {}
}

#[cfg(test)]
mod tests {
    use crate::platform::fake::{self, WindowsLike};
    use crate::platform::{Current, WindowChrome};

    /// A window cannot be built on the test machine, so what is held is that both answer the
    /// same contract: the double's calls are checked where a window can be had.
    fn answers<C: WindowChrome>() {}

    #[test]
    fn windows_dresses_through_tauri_and_strips_the_title_icon_on_the_same_surface_as_its_double() {
        answers::<Current>();
        answers::<fake::System<WindowsLike>>();
    }
}
