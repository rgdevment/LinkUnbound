//! Who holds the keyboard: only the picker hears its focus, so the view asked about is the picker.

use crate::placing::x11::display;
use crate::session::{self, Backend};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use x11rb::connection::Connection;
use x11rb::protocol::xproto::{Atom, ClientMessageEvent, ConnectionExt as _, EventMask, Window};

static PICKER_FOCUSED: AtomicBool = AtomicBool::new(false);

const FROM_AN_APPLICATION: u32 = 1;

pub fn noticed(focused: bool) {
    PICKER_FOCUSED.store(focused, Ordering::Relaxed);
}

fn on_x11(view: isize) -> Option<Window> {
    if session::current().backend != Backend::X11 {
        return None;
    }
    Window::try_from(view).ok().filter(|&window| window != 0)
}

/// What winit's `focus_window` sends; on Wayland no client may ask.
pub fn take_the_keyboard(view: isize) {
    if let Some(window) = on_x11(view) {
        ask_for_the_front(window);
    }
}

fn ask_for_the_front(window: Window) {
    let (Some(display), Some(active)) = (display(), net_active_window()) else {
        return;
    };
    let event = ClientMessageEvent::new(32, window, active, the_ask());
    let mask = EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY;
    if display
        .conn
        .send_event(false, display.root, mask, event)
        .is_ok()
    {
        let _ = display.conn.flush();
    }
}

const fn the_ask() -> [u32; 5] {
    [FROM_AN_APPLICATION, x11rb::CURRENT_TIME, 0, 0, 0]
}

fn net_active_window() -> Option<Atom> {
    static ATOM: OnceLock<Option<Atom>> = OnceLock::new();
    *ATOM.get_or_init(|| {
        let display = display()?;
        let cookie = display
            .conn
            .intern_atom(false, b"_NET_ACTIVE_WINDOW")
            .ok()?;
        Some(cookie.reply().ok()?.atom)
    })
}

fn input_focus() -> Option<Window> {
    let display = display()?;
    Some(display.conn.get_input_focus().ok()?.reply().ok()?.focus)
}

/// A grab, like the one dragging the bear takes, reports a focus loss to winit but leaves the
/// server's input focus where it was.
fn in_front(asked: Option<(Window, Window)>, heard: bool) -> bool {
    asked.map_or(heard, |(view, focus)| view == focus)
}

pub fn is_in_front(view: isize) -> bool {
    let asked = on_x11(view).and_then(|window| Some((window, input_focus()?)));
    in_front(asked, PICKER_FOCUSED.load(Ordering::Relaxed))
}

pub fn front_is_ours() -> bool {
    PICKER_FOCUSED.load(Ordering::Relaxed)
}

pub fn front_application() -> isize {
    0
}

pub fn let_whoever_opens_next_come_forward() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_front_follows_what_the_picker_hears() {
        noticed(true);
        assert!(front_is_ours());
        let_whoever_opens_next_come_forward();
        assert!(front_is_ours());
        noticed(false);
        assert!(!front_is_ours());
        assert_eq!(front_application(), 0);
        assert_eq!(the_ask()[0], FROM_AN_APPLICATION);
    }

    #[test]
    fn the_server_s_input_focus_outweighs_what_winit_heard() {
        assert!(in_front(Some((7, 7)), false));
        assert!(!in_front(Some((7, 9)), true));
        assert!(in_front(None, true));
        assert!(!in_front(None, false));
    }
}
