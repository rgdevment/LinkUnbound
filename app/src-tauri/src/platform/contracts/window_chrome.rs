use tauri::window::Color;
use tauri::{Runtime, WebviewWindow};

pub trait WindowChrome {
    /// Hops to the main thread and finds the window again by its label.
    fn dress<R: Runtime>(&self, window: &WebviewWindow<R>, dark: Option<bool>);

    /// Where Tauri's own `set_background_color` reaches the window and not the web view in it.
    fn color_behind_the_page<R: Runtime>(&self, _window: &WebviewWindow<R>, _color: Option<Color>) {
    }

    fn drop_the_title_icon<R: Runtime>(&self, window: &WebviewWindow<R>);

    /// Brings an open window over whatever covers it, beyond what `set_focus` gets past the
    /// window manager, with the leave the input asking for it carried when there is one.
    fn bring_forward<R: Runtime>(&self, window: &WebviewWindow<R>, leave: Option<&str>);

    /// Whether the picker can be put where the person chose; a Wayland compositor places it.
    fn places_the_picker(&self) -> bool {
        true
    }

    /// Keeps `window` stacked over `under` where the window manager will not raise it on asking.
    fn keep_over<R: Runtime>(&self, window: &WebviewWindow<R>, under: &WebviewWindow<R>);
}
