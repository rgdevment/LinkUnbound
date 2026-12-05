use crate::platform::{Arrival, Current, Event};

/// Nothing is listened to and nothing comes back after an update: a plain launch opens settings at once.
impl Arrival for Current {
    type Listening = ();

    const DECIDES_LATER_ON_A_PLAIN_LAUNCH: bool = false;

    fn comes_back_after_updates(&self) {}

    fn listen(&self, _on: impl Fn(Event) + 'static) -> Option<()> {
        None
    }

    fn is_bundled(&self) -> bool {
        linkunbound_linux::is_bundled()
    }

    fn before_the_first_window(&self) -> Result<(), slint::PlatformError> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::platform::fake::{self, OtherLike};
    use crate::platform::{Arrival, Current, conformance};

    #[test]
    fn nothing_listens_and_a_plain_launch_decides_at_once_like_the_untold_double() {
        Current.comes_back_after_updates();
        assert!(Current.before_the_first_window().is_ok());
        conformance::arrival(&Current, &fake::System::<OtherLike>::new());
        const { assert!(!<Current as Arrival>::DECIDES_LATER_ON_A_PLAIN_LAUNCH) };
    }
}
