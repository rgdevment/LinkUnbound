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
        remembered(&PREPARED, || {
            prepare(session::current().backend, select_winit, start_gtk)
        })
    }
}

/// The first outcome is kept: winit builds one loop per process, so asking again repeats it.
fn remembered(
    kept: &OnceLock<Result<(), String>>,
    prepare: impl FnOnce() -> Result<(), String>,
) -> Result<(), slint::PlatformError> {
    kept.get_or_init(prepare)
        .clone()
        .map_err(slint::PlatformError::Other)
}

/// The loop is chosen from the session, Slint is handed it, and GTK starts only once a window
/// can open. What touches the display comes in from outside, so the order is tested without one.
fn prepare(
    backend: Backend,
    select: impl FnOnce(Looping) -> Result<(), String>,
    gtk: impl FnOnce() -> Result<(), String>,
) -> Result<(), String> {
    let looping = looping_for(backend).ok_or(NO_DISPLAY)?;
    select(looping)?;
    gtk()
}

type Looping = winit::event_loop::EventLoopBuilder<slint::winit_030::SlintEvent>;

/// The display server winit is told to use; with no display there is none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Forced {
    Wayland,
    X11,
}

fn forced(backend: Backend) -> Option<Forced> {
    match backend {
        Backend::Wayland => Some(Forced::Wayland),
        Backend::X11 => Some(Forced::X11),
        Backend::None => None,
    }
}

/// Only a builder: nothing connects until Slint builds the loop.
fn looping_for(backend: Backend) -> Option<Looping> {
    let mut builder = EventLoop::<slint::winit_030::SlintEvent>::with_user_event();
    match forced(backend)? {
        Forced::Wayland => {
            builder.with_wayland();
        }
        Forced::X11 => {
            builder.with_x11();
        }
    }
    Some(builder)
}

fn select_winit(looping: Looping) -> Result<(), String> {
    slint::BackendSelector::new()
        .with_winit_event_loop_builder(looping)
        .with_winit_window_attributes_hook(dressed)
        .select()
        .map_err(|why| why.to_string())
}

fn start_gtk() -> Result<(), String> {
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
    use super::*;
    use crate::platform::conformance;
    use crate::platform::fake::{self, OtherLike};
    use linkunbound_linux::session::{Seen, decide};
    use std::cell::RefCell;
    use std::ffi::OsStr;

    #[test]
    fn nothing_listens_and_a_plain_launch_decides_at_once_like_the_untold_double() {
        Current.comes_back_after_updates();
        conformance::arrival(&Current, &fake::System::<OtherLike>::new());
        const { assert!(!<Current as Arrival>::DECIDES_LATER_ON_A_PLAIN_LAUNCH) };
    }

    /// What each step was asked, in order, with what the display would have answered.
    fn steps(
        backend: Backend,
        select: Result<(), String>,
        gtk: Result<(), String>,
    ) -> (Result<(), String>, Vec<&'static str>) {
        let asked = RefCell::new(Vec::new());
        let outcome = prepare(
            backend,
            |_| {
                asked.borrow_mut().push("select");
                select
            },
            || {
                asked.borrow_mut().push("gtk");
                gtk
            },
        );
        (outcome, asked.into_inner())
    }

    /// GTK panicked when the tray was built before anybody started it: it starts here, after
    /// Slint has its loop and before `main` builds the tray.
    #[test]
    fn on_either_display_slint_gets_its_loop_and_then_gtk_starts() {
        for backend in [Backend::Wayland, Backend::X11] {
            assert_eq!(
                steps(backend, Ok(()), Ok(())),
                (Ok(()), vec!["select", "gtk"])
            );
        }
    }

    #[test]
    fn with_no_display_nothing_is_tried_and_the_reason_says_so() {
        assert_eq!(
            steps(Backend::None, Ok(()), Ok(())),
            (Err(NO_DISPLAY.to_owned()), vec![])
        );
    }

    #[test]
    fn a_loop_slint_refuses_leaves_gtk_alone_and_keeps_slints_words() {
        assert_eq!(
            steps(Backend::X11, Err("no X server".into()), Ok(())),
            (Err("no X server".into()), vec!["select"])
        );
    }

    #[test]
    fn gtk_that_cannot_start_is_the_reason_given() {
        assert_eq!(
            steps(Backend::Wayland, Ok(()), Err("gtk said no".into())),
            (Err("gtk said no".into()), vec!["select", "gtk"])
        );
    }

    /// The environment is handed in, not read: an X11 display alone gives an X11 loop, and
    /// nothing at all gives none.
    #[test]
    fn the_loop_follows_the_session_the_environment_decides() {
        let x11 = decide(&Seen {
            display: Some(OsStr::new(":0")),
            ..Seen::default()
        });
        assert_eq!(forced(x11.backend), Some(Forced::X11));
        assert_eq!(forced(Backend::Wayland), Some(Forced::Wayland));
        assert_eq!(forced(decide(&Seen::default()).backend), None);
        assert!(looping_for(x11.backend).is_some());
        assert!(looping_for(Backend::Wayland).is_some());
        assert!(looping_for(Backend::None).is_none());
    }

    #[test]
    fn the_first_outcome_is_kept_and_asking_again_prepares_nothing() {
        for first in [Ok(()), Err("first".to_owned())] {
            let kept = OnceLock::new();
            let runs = RefCell::new(0);
            let mut answers = Vec::new();
            for _ in 0..2 {
                let answer = remembered(&kept, || {
                    *runs.borrow_mut() += 1;
                    first.clone()
                });
                answers.push(answer.map_err(|why| why.to_string()));
            }
            assert_eq!(*runs.borrow(), 1);
            assert_eq!(answers[0], first);
            assert_eq!(answers[1], first);
        }
    }

    /// Every window carries the app id its `.desktop` is named after; with no token pending it
    /// carries none.
    #[test]
    fn each_window_is_named_after_the_app_and_no_token_is_invented() {
        let dressed = format!("{:?}", dressed(WindowAttributes::default()));
        assert!(dressed.contains(linkunbound_linux::portal::APP_ID));
        assert!(dressed.contains("activation_token: None"));
    }
}
