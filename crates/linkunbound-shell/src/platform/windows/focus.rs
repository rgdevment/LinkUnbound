use crate::platform::{Current, Focus};

impl Focus for Current {
    const TAKES_THE_FRONT_BACK: bool = true;
    const YIELDS_AFTER_A_NOTICE: bool = false;
    const HEARS_ITS_OWN_FOCUS: bool = false;

    fn take_the_keyboard(&self, window: isize) {
        linkunbound_win::take_the_keyboard(window);
    }

    fn is_in_front(&self, window: isize) -> bool {
        linkunbound_win::is_in_front(window)
    }

    fn front_is_ours(&self) -> bool {
        linkunbound_win::front_is_ours()
    }

    fn front_window(&self) -> isize {
        linkunbound_win::front_window()
    }

    fn let_whoever_opens_next_come_forward(&self) {
        linkunbound_win::let_whoever_opens_next_come_forward();
    }

    /// Nothing travels with the link: the front window says where it came from.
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
    use crate::platform::fake::{self, WindowsLike};
    use crate::platform::{Current, Focus};

    #[test]
    fn windows_takes_the_front_back_and_yields_nothing_after_a_notice_like_its_double() {
        const {
            assert!(<Current as Focus>::TAKES_THE_FRONT_BACK);
            assert!(!<Current as Focus>::YIELDS_AFTER_A_NOTICE);
            assert!(!<Current as Focus>::HEARS_ITS_OWN_FOCUS);
        };
        assert_eq!(
            <Current as Focus>::TAKES_THE_FRONT_BACK,
            <fake::System<WindowsLike> as Focus>::TAKES_THE_FRONT_BACK
        );
        assert_eq!(
            <Current as Focus>::YIELDS_AFTER_A_NOTICE,
            <fake::System<WindowsLike> as Focus>::YIELDS_AFTER_A_NOTICE
        );
        assert_eq!(
            <Current as Focus>::HEARS_ITS_OWN_FOCUS,
            <fake::System<WindowsLike> as Focus>::HEARS_ITS_OWN_FOCUS
        );
    }

    /// Taking the keyboard is left out: it would pull a window of the test machine forward.
    #[test]
    fn a_handle_no_window_has_is_never_in_front() {
        assert!(!Current.is_in_front(-1));
        let _ = Current.front_window();
        let _ = Current.front_is_ours();
        Current.let_whoever_opens_next_come_forward();
    }
}
