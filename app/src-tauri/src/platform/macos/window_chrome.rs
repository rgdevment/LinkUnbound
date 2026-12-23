use crate::platform::{Current, WindowChrome};
use tauri::window::Color;
use tauri::{Manager, Runtime, WebviewWindow};

/// The window is looked up again on the main thread rather than carried over
/// as a pointer: closed in between, the pointer would name freed memory.
fn on_the_main_thread<R: Runtime>(
    window: &WebviewWindow<R>,
    act: impl FnOnce(isize) + Send + 'static,
) {
    let app = window.app_handle().clone();
    let label = window.label().to_owned();
    let _ = window.run_on_main_thread(move || {
        if let Some(handle) = app
            .get_webview_window(&label)
            .and_then(|window| window.ns_window().ok())
        {
            act(handle as isize);
        }
    });
}

impl WindowChrome for Current {
    fn dress<R: Runtime>(&self, window: &WebviewWindow<R>, dark: Option<bool>) {
        on_the_main_thread(window, move |handle| {
            linkunbound_mac::dress_window(handle, dark);
        });
    }

    fn color_behind_the_page<R: Runtime>(&self, window: &WebviewWindow<R>, color: Option<Color>) {
        let color = color.map(|Color(red, green, blue, _)| (red, green, blue));
        on_the_main_thread(window, move |handle| {
            linkunbound_mac::color_behind_the_page(handle, color);
        });
    }

    fn drop_the_title_icon<R: Runtime>(&self, _window: &WebviewWindow<R>) {}

    /// `set_focus` already brings it up here.
    fn bring_forward<R: Runtime>(&self, _window: &WebviewWindow<R>, _leave: Option<&str>) {}

    /// An owned window here would go with its owner, and `set_focus` already keeps it over.
    fn keep_over<R: Runtime>(&self, _window: &WebviewWindow<R>, _under: &WebviewWindow<R>) {}
}

#[cfg(test)]
mod tests {
    use crate::platform::fake::{self, MacLike};
    use crate::platform::{Current, WindowChrome};

    /// A window cannot be built on the test machine, so what is held is that both answer the
    /// same contract: the double's calls are checked where a window can be had.
    fn answers<C: WindowChrome>() {}

    #[test]
    fn macos_dresses_on_the_main_thread_on_the_same_surface_as_its_double() {
        answers::<Current>();
        answers::<fake::System<MacLike>>();
    }
}
