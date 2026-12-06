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
    use linkunbound_core::Language;

    #[test]
    fn nothing_listens_and_a_plain_launch_decides_at_once_like_the_untold_double() {
        Current.comes_back_after_updates();
        conformance::arrival(&Current, &fake::System::<OtherLike>::new());
        const { assert!(!<Current as Arrival>::DECIDES_LATER_ON_A_PLAIN_LAUNCH) };
    }

    #[test]
    fn the_resident_starts_with_no_tray_and_nothing_to_prepare() {
        assert!(Current.before_the_first_window().is_ok());
        let words = Language::of_code("en").expect("en is embedded").strings();
        assert!(crate::tray::install(&words).is_none());
    }
}
