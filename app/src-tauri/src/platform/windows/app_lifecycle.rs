use crate::platform::{AppLifecycle, Current};

impl AppLifecycle for Current {
    /// A debug build prints and panics into the terminal that started it, when one did.
    fn before_the_window(&self) {
        #[cfg(debug_assertions)]
        linkunbound_win::attach_parent_console();
    }
}

#[cfg(test)]
mod tests {
    use crate::platform::fake::{self, WindowsLike};
    use crate::platform::{AppLifecycle, Current};

    fn answers<C: AppLifecycle>() {}

    #[test]
    fn windows_lends_the_console_on_the_same_surface_as_its_double() {
        answers::<Current>();
        answers::<fake::System<WindowsLike>>();
    }
}
