use crate::platform::{Current, Focus};
use slint::winit_030::winit::event::WindowEvent;

pub(super) fn heard(_event: &WindowEvent) {}

/// Always in front: a picker is never dismissed for a focus loss nobody reports.
impl Focus for Current {
    const TAKES_THE_FRONT_BACK: bool = false;
    const YIELDS_AFTER_A_NOTICE: bool = false;

    fn take_the_keyboard(&self, window: isize) {
        linkunbound_linux::take_the_keyboard(window);
    }

    fn is_in_front(&self, window: isize) -> bool {
        linkunbound_linux::is_in_front(window)
    }

    fn front_is_ours(&self) -> bool {
        linkunbound_linux::front_is_ours()
    }

    fn front_window(&self) -> isize {
        linkunbound_linux::front_application()
    }

    fn let_whoever_opens_next_come_forward(&self) {
        linkunbound_linux::let_whoever_opens_next_come_forward();
    }

    /// No token is read, kept or handed on yet: every window opens without one.
    fn token_we_came_with(&self) -> Option<String> {
        None
    }

    fn keep_for_the_next_window(&self, _token: String) {}

    fn token_for_whoever_opens_next(&self) -> Option<String> {
        None
    }
}

#[cfg(test)]
mod tests {
    use crate::platform::fake::{self, OtherLike};
    use crate::platform::{Current, Focus};

    #[test]
    fn a_system_with_no_window_manager_asked_holds_the_front_like_its_untold_double() {
        const {
            assert!(!<Current as Focus>::TAKES_THE_FRONT_BACK);
            assert!(!<Current as Focus>::YIELDS_AFTER_A_NOTICE);
        };
        assert_eq!(
            <Current as Focus>::TAKES_THE_FRONT_BACK,
            <fake::System<OtherLike> as Focus>::TAKES_THE_FRONT_BACK
        );
        assert_eq!(
            <Current as Focus>::YIELDS_AFTER_A_NOTICE,
            <fake::System<OtherLike> as Focus>::YIELDS_AFTER_A_NOTICE
        );
        let double = fake::System::<OtherLike>::new();
        Current.take_the_keyboard(1);
        Current.let_whoever_opens_next_come_forward();
        Current.keep_for_the_next_window("kwin-4".to_owned());
        assert_eq!(Current.token_we_came_with(), None);
        assert_eq!(Current.token_for_whoever_opens_next(), None);
        for window in [0, 1, 7] {
            assert!(Current.is_in_front(window));
            assert_eq!(Current.is_in_front(window), double.is_in_front(window));
        }
        assert!(Current.front_is_ours());
        assert_eq!(Current.front_window(), 0);
        assert_eq!(Current.front_is_ours(), double.front_is_ours());
        assert_eq!(Current.front_window(), double.front_window());
    }
}
