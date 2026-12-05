use std::time::Duration;

use crate::platform::{Arrival, Current, Event};

/// The cadence of the resident's own pump: an idle resident wakes no more often than it did.
const GTK_PUMP_EVERY: Duration = Duration::from_millis(120);

thread_local! {
    static GTK_PUMP: slint::Timer = slint::Timer::default();
}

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

    /// The tray's menu is GTK, so GTK starts here, before the tray, and Slint's loop pumps it.
    fn before_the_first_window(&self) -> Result<(), slint::PlatformError> {
        linkunbound_linux::tray::start_gtk().map_err(slint::PlatformError::Other)?;
        GTK_PUMP.with(|pump| {
            pump.start(
                slint::TimerMode::Repeated,
                GTK_PUMP_EVERY,
                linkunbound_linux::tray::pump_gtk,
            );
        });
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::platform::fake::{self, OtherLike};
    use crate::platform::{Arrival, Current, conformance};
    use crate::tray::Tray;
    use linkunbound_core::Language;

    #[test]
    fn nothing_listens_and_a_plain_launch_decides_at_once_like_the_untold_double() {
        Current.comes_back_after_updates();
        conformance::arrival(&Current, &fake::System::<OtherLike>::new());
        const { assert!(!<Current as Arrival>::DECIDES_LATER_ON_A_PLAIN_LAUNCH) };
    }

    /// The resident's start up to its tray, where GTK panicked when nobody had started it. Where
    /// GTK cannot start (no display), the resident is told why instead of falling over later.
    #[test]
    fn the_tray_is_built_after_the_first_window_is_prepared_and_nothing_panics() {
        let prepared = Current.before_the_first_window();
        if let Err(why) = &prepared {
            assert!(!why.to_string().is_empty());
        } else {
            assert!(
                Current.before_the_first_window().is_ok(),
                "a second call is harmless"
            );
            let words = Language::of_code("en").expect("en is embedded").strings();
            let _tray = Tray::install(&words);
        }
    }
}
