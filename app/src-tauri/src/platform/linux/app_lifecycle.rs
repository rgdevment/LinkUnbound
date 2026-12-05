use crate::platform::{AppLifecycle, Current};

impl AppLifecycle for Current {}

#[cfg(test)]
mod tests {
    use crate::platform::fake::{self, OtherLike};
    use crate::platform::{AppLifecycle, Current};

    fn answers<C: AppLifecycle>() {}

    #[test]
    fn linux_needs_nothing_while_the_app_lives_on_the_same_surface_as_its_double() {
        answers::<Current>();
        answers::<fake::System<OtherLike>>();
        Current.before_the_window();
    }
}
