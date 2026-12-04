use crate::platform::{Current, WindowChrome};
use tauri::{Runtime, WebviewWindow};

impl WindowChrome for Current {
    fn dress<R: Runtime>(&self, _window: &WebviewWindow<R>, _dark: Option<bool>) {}

    fn drop_the_title_icon<R: Runtime>(&self, _window: &WebviewWindow<R>) {}
}

#[cfg(test)]
mod tests {
    use crate::platform::fake::{self, OtherLike};
    use crate::platform::{Current, WindowChrome};

    /// A window cannot be built on the test machine, so what is held is that both answer the
    /// same contract: the double's calls are checked where a window can be had.
    fn answers<C: WindowChrome>() {}

    #[test]
    fn other_leaves_the_window_as_built_on_the_same_surface_as_its_double() {
        answers::<Current>();
        answers::<fake::System<OtherLike>>();
    }
}
