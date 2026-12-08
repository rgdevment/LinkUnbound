use crate::platform::{Current, Focus};

impl Focus for Current {
    const TAKES_THE_FRONT_BACK: bool = false;
    const YIELDS_AFTER_A_NOTICE: bool = true;
    const HEARS_ITS_OWN_FOCUS: bool = false;

    fn take_the_keyboard(&self, window: isize) {
        linkunbound_mac::take_the_keyboard(window);
    }

    fn is_in_front(&self, window: isize) -> bool {
        linkunbound_mac::is_in_front(window)
    }

    fn front_is_ours(&self) -> bool {
        linkunbound_mac::front_is_ours()
    }

    /// An application's process, not a window: what the picker was shown over.
    fn front_window(&self) -> isize {
        linkunbound_mac::front_application()
    }

    fn let_whoever_opens_next_come_forward(&self) {
        linkunbound_mac::let_whoever_opens_next_come_forward();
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
    use crate::platform::fake::{self, MacLike};
    use crate::platform::{Current, Focus};

    #[test]
    fn macos_yields_after_a_notice_and_never_takes_the_front_back_like_its_double() {
        const {
            assert!(!<Current as Focus>::TAKES_THE_FRONT_BACK);
            assert!(<Current as Focus>::YIELDS_AFTER_A_NOTICE);
            assert!(!<Current as Focus>::HEARS_ITS_OWN_FOCUS);
        };
        assert_eq!(
            <Current as Focus>::TAKES_THE_FRONT_BACK,
            <fake::System<MacLike> as Focus>::TAKES_THE_FRONT_BACK
        );
        assert_eq!(
            <Current as Focus>::YIELDS_AFTER_A_NOTICE,
            <fake::System<MacLike> as Focus>::YIELDS_AFTER_A_NOTICE
        );
        assert_eq!(
            <Current as Focus>::HEARS_ITS_OWN_FOCUS,
            <fake::System<MacLike> as Focus>::HEARS_ITS_OWN_FOCUS
        );
    }

    #[test]
    fn off_the_main_thread_appkit_is_never_asked_and_nothing_of_ours_is_in_front() {
        let answers = std::thread::spawn(|| {
            Current.take_the_keyboard(0);
            Current.let_whoever_opens_next_come_forward();
            (Current.is_in_front(0), Current.front_is_ours())
        })
        .join()
        .expect("the thread answers");
        assert_eq!(answers, (false, false));
    }
}
