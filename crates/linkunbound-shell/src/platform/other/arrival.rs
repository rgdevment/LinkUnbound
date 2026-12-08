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
        false
    }

    fn leave_for_settings(&self) -> Option<String> {
        None
    }

    fn before_the_first_window(&self) -> Result<(), slint::PlatformError> {
        Ok(())
    }
}
