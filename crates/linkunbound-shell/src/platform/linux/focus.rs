use crate::platform::{Current, Focus};
use linkunbound_linux::activation;
use slint::winit_030::WinitWindowAccessor;
use slint::winit_030::winit::event::{TouchPhase, WindowEvent};
use slint::winit_030::winit::event_loop::AsyncRequestSerial;
use slint::winit_030::winit::keyboard::{Key, NamedKey};
use slint::winit_030::winit::platform::startup_notify::WindowExtStartupNotify;
use slint::winit_030::winit::window::ActivationToken;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};

/// Only the answer to the latest request: a late one belongs to a picker already gone.
static ASKED: Mutex<Option<AsyncRequestSerial>> = Mutex::new(None);

static BROWSER_TOKEN_WAITS: AtomicBool = AtomicBool::new(false);

/// A leave went to the browser last launched: only then is holding the picker worth it.
static TOKEN_HANDED: AtomicBool = AtomicBool::new(false);

/// The picker is held unseen for the browser: what it hears asks for no leave.
static HELD: AtomicBool = AtomicBool::new(false);

fn asked() -> std::sync::MutexGuard<'static, Option<AsyncRequestSerial>> {
    ASKED.lock().unwrap_or_else(PoisonError::into_inner)
}

pub(super) fn heard(window: &slint::Window, event: &WindowEvent) {
    match event {
        WindowEvent::Focused(focused) => {
            linkunbound_linux::focus::noticed(*focused);
            if *focused && BROWSER_TOKEN_WAITS.swap(false, Ordering::Relaxed) {
                ask_for_the_browser_token(window);
            }
        }
        WindowEvent::ActivationTokenDone { serial, token } if *asked() == Some(*serial) => {
            activation::keep_for_the_browser(token.clone().into_raw());
        }
        _ if may_choose(event) => ask_for_this_input(window),
        _ => {}
    }
}

/// What can choose a row: a key going down, a click let go, a finger lifted.
fn may_choose(event: &WindowEvent) -> bool {
    match event {
        WindowEvent::KeyboardInput { event, .. } => {
            event.state.is_pressed() && !event.repeat && !is_a_modifier(&event.logical_key)
        }
        WindowEvent::MouseInput { state, .. } => !state.is_pressed(),
        WindowEvent::Touch(touch) => touch.phase == TouchPhase::Ended,
        _ => false,
    }
}

/// KWin counts no press of these as an interaction, so a token asked on one adds nothing.
fn is_a_modifier(key: &Key) -> bool {
    matches!(
        key,
        Key::Named(
            NamedKey::Shift
                | NamedKey::Control
                | NamedKey::Alt
                | NamedKey::AltGraph
                | NamedKey::Super
                | NamedKey::Meta
                | NamedKey::Hyper
                | NamedKey::CapsLock
                | NamedKey::NumLock
                | NamedKey::ScrollLock
        )
    )
}

/// The event is heard before the picker acts on it, so the browser it may launch gets a token
/// naming this very input: KWin refuses one older than the last key or click, and Mutter one
/// without a serial. On X11 the startup id is stamped with the server's time now: the one asked
/// on the focus carries the time of an input heard before, and loses to the choice itself.
///
/// Where the picker waits for the browser (Mutter), the token names the keyboard enter instead:
/// Mutter honours that one as long as the held picker keeps the focus, after a click as after a
/// key, where a click's serial needs the pointer over a picker that no longer takes it.
fn ask_for_this_input(window: &slint::Window) {
    if !linkunbound_linux::front_is_ours() || HELD.load(Ordering::Relaxed) {
        return;
    }
    let for_the_focus = linkunbound_linux::focus::the_picker_waits_for_the_browser();
    let token = window
        .with_winit_window(|winit| {
            let token = if for_the_focus {
                winit.activation_token_for_the_focus_now()
            } else {
                winit.activation_token_now()
            };
            token
                .map(ActivationToken::into_raw)
                .or_else(linkunbound_linux::focus::startup_id_now)
        })
        .flatten();
    if let Some(token) = token {
        *asked() = None;
        activation::keep_for_the_browser(token);
    }
}

/// Compositors lend a token only to the surface holding the keyboard.
fn ask_for_the_browser_token(window: &slint::Window) {
    *asked() = window
        .with_winit_window(WindowExtStartupNotify::request_activation_token)
        .and_then(Result::ok);
}

fn ready_the_link_token(window_exists: bool) {
    if window_exists {
        activation::drop_pending();
    } else {
        activation::arm_the_next_window();
    }
}

/// Only the picker's own focus is known: a front lost is what dismisses it.
impl Focus for Current {
    const TAKES_THE_FRONT_BACK: bool = false;
    const YIELDS_AFTER_A_NOTICE: bool = false;
    const HEARS_ITS_OWN_FOCUS: bool = true;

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

    fn token_we_came_with(&self) -> Option<String> {
        activation::came_with()
    }

    fn keep_for_the_next_window(&self, token: String) {
        activation::keep(token);
    }

    fn token_for_whoever_opens_next(&self) -> Option<String> {
        let token = activation::take_for_the_browser();
        TOKEN_HANDED.store(token.is_some(), Ordering::Relaxed);
        token
    }

    /// Only for a browser handed a leave, and only by a picker that holds the keyboard to lend.
    fn holds_the_picker_for_the_browser(&self) -> bool {
        TOKEN_HANDED.swap(false, Ordering::Relaxed)
            && linkunbound_linux::focus::the_picker_waits_for_the_browser()
            && linkunbound_linux::front_is_ours()
    }

    fn picker_held(&self, held: bool) {
        HELD.store(held, Ordering::Relaxed);
    }

    fn the_browser_waits_for_the_notice(&self) -> bool {
        linkunbound_linux::focus::the_picker_waits_for_the_browser()
    }

    /// Mutter honours the keyboard enter's serial while the notice keeps the keyboard, and the
    /// notice stays up seconds longer than the browser takes to ask.
    fn notice_lends_its_focus(&self, window: &slint::Window) {
        let token = window
            .with_winit_window(WindowExtStartupNotify::activation_token_for_the_focus_now)
            .flatten();
        if let Some(token) = token {
            *asked() = None;
            activation::keep_for_the_browser(token.into_raw());
        }
    }

    /// On Wayland the window is made anew and the old one's focus loss may never be heard: the
    /// focus starts unheard, so a stale one cannot arm the dismissal before this window holds it.
    fn picker_is_up(&self, window: &slint::Window) {
        linkunbound_linux::focus::noticed(false);
        activation::forget_the_browsers();
        TOKEN_HANDED.store(false, Ordering::Relaxed);
        HELD.store(false, Ordering::Relaxed);
        *asked() = None;
        let made = window.has_winit_window();
        BROWSER_TOKEN_WAITS.store(!made, Ordering::Relaxed);
        ready_the_link_token(made);
        if made {
            ask_for_the_browser_token(window);
        }
    }
}

/// The focus heard is one for the whole process, so the tests that move it take turns.
#[cfg(test)]
pub(super) fn heard_alone() -> std::sync::MutexGuard<'static, ()> {
    static TURN: Mutex<()> = Mutex::new(());
    TURN.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use super::{heard_alone, ready_the_link_token};
    use crate::platform::{Current, Focus, NO_WINDOW};
    use slint::winit_030::winit::event::WindowEvent;
    use slint::winit_030::winit::keyboard::{Key, NamedKey};

    /// The focus and the tokens live in `linkunbound_linux`, where their tests own them.
    #[test]
    fn nothing_is_taken_back_and_no_other_window_is_named() {
        const {
            assert!(!<Current as Focus>::TAKES_THE_FRONT_BACK);
            assert!(!<Current as Focus>::YIELDS_AFTER_A_NOTICE);
            assert!(<Current as Focus>::HEARS_ITS_OWN_FOCUS);
        };
        assert_eq!(Current.front_window(), 0);
    }

    #[test]
    fn the_token_we_came_with_is_the_one_the_launcher_left() {
        assert_eq!(
            Current.token_we_came_with(),
            linkunbound_linux::activation::came_with()
        );
    }

    #[test]
    fn a_blank_token_is_not_kept_for_the_next_window() {
        Current.keep_for_the_next_window(" ".to_owned());
        assert_eq!(linkunbound_linux::activation::take_pending(), None);
    }

    #[test]
    fn a_window_already_made_drops_the_token_it_can_no_longer_take() {
        ready_the_link_token(true);
        assert_eq!(linkunbound_linux::activation::take_pending(), None);
    }

    fn a_picker() -> crate::Picker {
        i_slint_backend_testing::init_no_event_loop();
        crate::Picker::new().expect("a window")
    }

    #[test]
    fn a_window_winit_does_not_back_asks_nothing_and_hands_no_token_on() {
        let _turn = heard_alone();
        let picker = a_picker();
        let window = slint::ComponentHandle::window(&picker);
        Current.picker_is_up(window);
        super::heard(window, &WindowEvent::Focused(true));
        assert_eq!(*super::asked(), None);
        assert_eq!(Current.token_for_whoever_opens_next(), None);
    }

    #[test]
    fn the_browser_waits_for_the_notice_where_the_picker_waits_for_the_browser() {
        assert_eq!(
            Current.the_browser_waits_for_the_notice(),
            linkunbound_linux::focus::the_picker_waits_for_the_browser()
        );
    }

    #[test]
    fn a_notice_without_a_winit_window_lends_no_token_to_the_browser() {
        let _turn = heard_alone();
        let picker = a_picker();
        let window = slint::ComponentHandle::window(&picker);
        linkunbound_linux::activation::forget_the_browsers();
        Current.notice_lends_its_focus(window);
        assert_eq!(linkunbound_linux::activation::take_for_the_browser(), None);
    }

    #[test]
    fn a_focus_heard_before_is_not_kept_by_a_new_picker() {
        let _turn = heard_alone();
        let picker = a_picker();
        let window = slint::ComponentHandle::window(&picker);
        super::heard(window, &WindowEvent::Focused(true));
        Current.picker_is_up(window);
        assert!(!Current.front_is_ours());
        assert!(!Current.is_in_front(NO_WINDOW));
    }

    #[test]
    fn the_stand_in_follows_the_focus_heard_and_nothing_else() {
        let _turn = heard_alone();
        let picker = a_picker();
        let window = slint::ComponentHandle::window(&picker);
        super::heard(window, &WindowEvent::Focused(true));
        crate::platform::conformance::focus(&Current);
        super::heard(window, &WindowEvent::Focused(false));
        crate::platform::conformance::focus(&Current);
    }

    #[test]
    fn what_the_picker_hears_besides_its_focus_is_let_pass() {
        let _turn = heard_alone();
        let picker = a_picker();
        let window = slint::ComponentHandle::window(&picker);
        super::heard(window, &WindowEvent::Focused(true));
        super::heard(window, &WindowEvent::Focused(false));
        super::heard(window, &WindowEvent::CloseRequested);
    }

    #[test]
    fn the_modifiers_are_told_from_the_keys_that_choose() {
        for key in [
            NamedKey::Shift,
            NamedKey::Control,
            NamedKey::Alt,
            NamedKey::AltGraph,
            NamedKey::Super,
            NamedKey::Meta,
            NamedKey::Hyper,
            NamedKey::CapsLock,
            NamedKey::NumLock,
            NamedKey::ScrollLock,
        ] {
            assert!(super::is_a_modifier(&Key::Named(key)), "{key:?}");
        }
        for key in [
            Key::Named(NamedKey::Enter),
            Key::Named(NamedKey::ArrowDown),
            Key::Named(NamedKey::Escape),
            Key::Character("1".into()),
        ] {
            assert!(!super::is_a_modifier(&key), "{key:?}");
        }
    }

    /// Keys, clicks and touches carry a device id winit only builds unsafely, so only the events
    /// that cannot choose are built here.
    #[test]
    fn a_focus_or_a_close_chooses_nothing() {
        assert!(!super::may_choose(&WindowEvent::Focused(true)));
        assert!(!super::may_choose(&WindowEvent::Focused(false)));
        assert!(!super::may_choose(&WindowEvent::CloseRequested));
    }

    #[test]
    fn asking_for_an_input_without_a_winit_window_keeps_the_token_for_the_browser() {
        let _turn = heard_alone();
        let picker = a_picker();
        let window = slint::ComponentHandle::window(&picker);
        linkunbound_linux::activation::drop_pending();
        linkunbound_linux::activation::forget_the_browsers();
        super::heard(window, &WindowEvent::Focused(true));
        assert!(Current.front_is_ours());
        linkunbound_linux::activation::keep_for_the_browser("kept".to_owned());
        super::ask_for_this_input(window);
        assert_eq!(*super::asked(), None);
        assert_eq!(
            Current.token_for_whoever_opens_next().as_deref(),
            Some("kept")
        );
        super::heard(window, &WindowEvent::Focused(false));
    }

    #[test]
    fn no_picker_is_held_for_a_browser_that_was_handed_no_leave() {
        let _turn = heard_alone();
        let picker = a_picker();
        let window = slint::ComponentHandle::window(&picker);
        linkunbound_linux::activation::drop_pending();
        linkunbound_linux::activation::forget_the_browsers();
        super::heard(window, &WindowEvent::Focused(true));
        assert_eq!(Current.token_for_whoever_opens_next(), None);
        assert!(!Current.holds_the_picker_for_the_browser());
        super::heard(window, &WindowEvent::Focused(false));
    }

    #[test]
    fn a_new_picker_forgets_the_leave_handed_to_the_last_browser() {
        let _turn = heard_alone();
        let picker = a_picker();
        let window = slint::ComponentHandle::window(&picker);
        super::TOKEN_HANDED.store(true, std::sync::atomic::Ordering::Relaxed);
        Current.picker_is_up(window);
        assert!(!Current.holds_the_picker_for_the_browser());
    }

    #[test]
    fn a_held_picker_asks_for_no_leave_and_a_new_one_is_not_held() {
        let _turn = heard_alone();
        let picker = a_picker();
        let window = slint::ComponentHandle::window(&picker);
        linkunbound_linux::activation::drop_pending();
        linkunbound_linux::activation::forget_the_browsers();
        super::heard(window, &WindowEvent::Focused(true));
        linkunbound_linux::activation::keep_for_the_browser("kept".to_owned());
        Current.picker_held(true);
        super::ask_for_this_input(window);
        assert_eq!(*super::asked(), None);
        assert!(super::HELD.load(std::sync::atomic::Ordering::Relaxed));
        assert_eq!(
            Current.token_for_whoever_opens_next().as_deref(),
            Some("kept")
        );
        Current.picker_is_up(window);
        assert!(!super::HELD.load(std::sync::atomic::Ordering::Relaxed));
        super::heard(window, &WindowEvent::Focused(false));
        Current.picker_held(false);
    }
}
