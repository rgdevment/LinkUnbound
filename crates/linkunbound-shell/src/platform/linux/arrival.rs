use std::sync::OnceLock;
use std::time::Duration;

use linkunbound_linux::session::{self, Backend};
use slint::winit_030::winit;
use winit::event_loop::EventLoop;
use winit::platform::startup_notify::WindowAttributesExtStartupNotify;
use winit::platform::wayland::{EventLoopBuilderExtWayland, WindowAttributesExtWayland};
use winit::platform::x11::EventLoopBuilderExtX11;
use winit::window::{ActivationToken, WindowAttributes};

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

    /// winit talks to the display server the session chose, and every window carries tabear's
    /// app id and the activation token its link arrived with. The tray's menu is GTK, so GTK
    /// starts here too, before the tray, and Slint's loop pumps it. Prepared once, on the thread
    /// that runs Slint's loop (winit allows one loop per process): a second call answers what the
    /// first one did.
    fn before_the_first_window(&self) -> Result<(), slint::PlatformError> {
        static PREPARED: OnceLock<Result<(), String>> = OnceLock::new();
        PREPARED
            .get_or_init(prepare)
            .clone()
            .map_err(slint::PlatformError::Other)
    }
}

fn prepare() -> Result<(), String> {
    let mut builder = EventLoop::<slint::winit_030::SlintEvent>::with_user_event();
    match session::current().backend {
        Backend::Wayland => {
            builder.with_wayland();
        }
        Backend::X11 => {
            builder.with_x11();
        }
        Backend::None => return Err(NO_DISPLAY.to_owned()),
    }
    slint::BackendSelector::new()
        .with_winit_event_loop_builder(builder)
        .with_winit_window_attributes_hook(dressed)
        .select()
        .map_err(|why| why.to_string())?;
    linkunbound_linux::tray::start_gtk()?;
    GTK_PUMP.with(|pump| {
        pump.start(
            slint::TimerMode::Repeated,
            GTK_PUMP_EVERY,
            linkunbound_linux::tray::pump_gtk,
        );
    });
    Ok(())
}

const NO_DISPLAY: &str = "no display: neither a Wayland compositor nor an X11 server answers";

/// The app id ties a window to tabear's `.desktop` (the Wayland app id and the X11 class share
/// one field in winit); the pending token lets the compositor bring it forward.
fn dressed(attributes: WindowAttributes) -> WindowAttributes {
    let named = attributes.with_name(
        linkunbound_linux::portal::APP_ID,
        linkunbound_linux::portal::APP_ID,
    );
    match linkunbound_linux::activation::take_pending() {
        Some(token) => named.with_activation_token(ActivationToken::from_raw(token)),
        None => named,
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

    /// With no display the reason is the one `before_the_first_window` states, and asking again
    /// gives the same words.
    #[test]
    fn without_a_display_the_reason_is_no_display_and_the_second_call_repeats_it() {
        let first = Current.before_the_first_window();
        let second = Current.before_the_first_window();
        assert_eq!(first.is_ok(), second.is_ok());
        if let (Err(first), Err(second)) = (first, second) {
            assert_eq!(first.to_string(), second.to_string());
            assert!(!first.to_string().is_empty());
            if linkunbound_linux::session::current().backend
                == linkunbound_linux::session::Backend::None
            {
                assert!(first.to_string().contains(super::NO_DISPLAY));
            }
        }
    }
}
