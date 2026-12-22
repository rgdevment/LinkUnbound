use crate::platform::{Arrival, Current, Event};
use linkunbound_core::HUSHED;

/// Every link comes on the command line, so nothing is listened to.
impl Arrival for Current {
    type Listening = ();

    const DECIDES_LATER_ON_A_PLAIN_LAUNCH: bool = false;

    fn listen(&self, _on: impl Fn(Event) + 'static) -> Option<()> {
        None
    }

    fn is_bundled(&self) -> bool {
        false
    }

    fn leave_for_settings(&self) -> Option<String> {
        None
    }

    fn before_the_first_window(&self) -> Result<(), slint::PlatformError> {
        Ok(())
    }

    fn comes_back_after_updates(&self) {
        let _ = linkunbound_win::reopened_with(HUSHED);
    }

    fn settles_in(&self) {
        linkunbound_win::bring_the_data_home();
        std::thread::spawn(linkunbound_win::tuck_the_home);
    }

    /// A Store copy stays as it is: started by its path, it could come back without its package.
    fn started_over_on_the_desktop(&self) -> bool {
        !linkunbound_win::packaged() && linkunbound_win::started_over_on_the_desktop()
    }

    fn may_be_the_resident(&self) -> bool {
        linkunbound_win::runs_where_most_do()
    }

    fn on_session_end(&self, then: fn()) {
        let _ = linkunbound_win::on_session_end(then);
    }
}

#[cfg(test)]
mod tests {
    use crate::platform::fake::{self, WindowsLike};
    use crate::platform::{Arrival, Current, conformance};

    #[test]
    fn a_link_comes_on_the_command_line_and_a_plain_launch_decides_at_once() {
        conformance::arrival(&Current, &fake::System::<WindowsLike>::new());
        const { assert!(!<Current as Arrival>::DECIDES_LATER_ON_A_PLAIN_LAUNCH) };
        assert!(Current.before_the_first_window().is_ok());
    }
}
