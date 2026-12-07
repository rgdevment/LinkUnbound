use crate::platform::{Current, Focus};
use linkunbound_linux::activation;
use slint::winit_030::WinitWindowAccessor;
use slint::winit_030::winit::event::WindowEvent;
use slint::winit_030::winit::event_loop::AsyncRequestSerial;
use slint::winit_030::winit::platform::startup_notify::WindowExtStartupNotify;
use std::sync::{Mutex, PoisonError};

/// Only the answer to the latest request: a late one belongs to a picker already gone.
static ASKED: Mutex<Option<AsyncRequestSerial>> = Mutex::new(None);

fn asked() -> std::sync::MutexGuard<'static, Option<AsyncRequestSerial>> {
    ASKED.lock().unwrap_or_else(PoisonError::into_inner)
}

pub(super) fn heard(event: &WindowEvent) {
    match event {
        WindowEvent::Focused(focused) => linkunbound_linux::focus::noticed(*focused),
        WindowEvent::ActivationTokenDone { serial, token } if *asked() == Some(*serial) => {
            activation::keep_for_the_browser(token.clone().into_raw());
        }
        _ => {}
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
        activation::take_for_the_browser()
    }

    /// The token arrives later, in `ActivationTokenDone`; a browser chosen before it starts without.
    /// On Wayland the window was made anew and the old one's focus loss may never be heard: the
    /// focus starts unheard, so a stale one cannot arm the dismissal before this window holds it.
    fn picker_is_up(&self, window: &slint::Window) {
        linkunbound_linux::focus::noticed(false);
        activation::forget_the_browsers();
        let serial = window
            .with_winit_window(WindowExtStartupNotify::request_activation_token)
            .and_then(Result::ok);
        *asked() = serial;
    }
}

#[cfg(test)]
mod tests {
    use crate::platform::{Current, Focus, NO_WINDOW};
    use slint::winit_030::winit::event::WindowEvent;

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
    fn a_window_winit_does_not_back_asks_nothing_and_hands_no_token_on() {
        i_slint_backend_testing::init_no_event_loop();
        let picker = crate::Picker::new().expect("a window");
        Current.picker_is_up(slint::ComponentHandle::window(&picker));
        assert_eq!(*super::asked(), None);
        assert_eq!(Current.token_for_whoever_opens_next(), None);
    }

    #[test]
    fn a_focus_heard_before_is_not_kept_by_a_new_picker() {
        i_slint_backend_testing::init_no_event_loop();
        let picker = crate::Picker::new().expect("a window");
        super::heard(&WindowEvent::Focused(true));
        Current.picker_is_up(slint::ComponentHandle::window(&picker));
        assert!(!Current.front_is_ours());
        assert!(!Current.is_in_front(NO_WINDOW));
    }

    #[test]
    fn the_stand_in_follows_the_focus_heard_and_nothing_else() {
        super::heard(&WindowEvent::Focused(true));
        crate::platform::conformance::focus(&Current);
        super::heard(&WindowEvent::Focused(false));
        crate::platform::conformance::focus(&Current);
    }

    #[test]
    fn what_the_picker_hears_besides_its_focus_is_let_pass() {
        super::heard(&WindowEvent::Focused(true));
        super::heard(&WindowEvent::Focused(false));
        super::heard(&WindowEvent::CloseRequested);
    }
}
