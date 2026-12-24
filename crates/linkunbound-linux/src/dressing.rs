//! The material and the place of each window: no glass anywhere, and only X11 lets a window be kept off the taskbar or stacked.

use crate::placing::x11::{Display, display};
use crate::session;
use x11rb::cookie::VoidCookie;
use x11rb::errors::ConnectionError;
use x11rb::properties::WmHints;
use x11rb::protocol::xproto::{
    Atom, AtomEnum, ClientMessageEvent, ConnectionExt as _, EventMask, PropMode, StackMode, Window,
};
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;

pub fn wear_glass(_view: isize, _dark: bool, _corner: f64) -> bool {
    false
}

pub fn take_off_glass(_view: isize) {}

pub fn shows_the_bear() -> bool {
    session::current().x11_only_features()
}

pub fn keep_off_the_taskbar(view: isize, _corner: f64) {
    dress(view, |display, window| {
        skip_taskbar(display, window);
        set_type(display, window, display.atoms._NET_WM_WINDOW_TYPE_UTILITY);
    });
}

pub fn never_activates(view: isize) {
    dress(view, |display, window| {
        skip_taskbar(display, window);
        set_type(
            display,
            window,
            display.atoms._NET_WM_WINDOW_TYPE_NOTIFICATION,
        );
        refuse_focus(display, window);
    });
}

/// Window managers keep a transient above its owner, so only the paws are made one; the head is restacked alone.
pub fn tuck_beside(view: isize, picker: isize, under: bool) {
    let Some(picker) = xid(picker) else { return };
    dress(view, |display, window| {
        if !under {
            sent(display.conn.change_property32(
                PropMode::REPLACE,
                window,
                AtomEnum::WM_TRANSIENT_FOR,
                AtomEnum::WINDOW,
                &[picker],
            ));
        }
        skip_taskbar(display, window);
        set_type(display, window, display.atoms._NET_WM_WINDOW_TYPE_UTILITY);
        refuse_focus(display, window);
        let detail = if under {
            StackMode::BELOW
        } else {
            StackMode::ABOVE
        };
        ask(
            display,
            window,
            display.atoms._NET_RESTACK_WINDOW,
            [2, picker, u32::from(detail), 0, 0],
        );
    });
}

fn xid(view: isize) -> Option<Window> {
    u32::try_from(view).ok().filter(|&window| window != 0)
}

fn dress(view: isize, wear: impl FnOnce(&Display, Window)) {
    if !session::current().x11_only_features() {
        return;
    }
    let (Some(window), Some(display)) = (xid(view), display()) else {
        return;
    };
    wear(display, window);
    // winit shows the window over a connection of its own: a flush would let it get there first.
    let _ = display.conn.sync();
}

/// Nobody reads the connection's events, so an error left on it would stay queued for good.
fn sent(request: Result<VoidCookie<'_, RustConnection>, ConnectionError>) {
    if let Ok(cookie) = request {
        cookie.ignore_error();
    }
}

/// The WM may manage the window already or be about to: the property is set and it is asked too.
fn skip_taskbar(display: &Display, window: Window) {
    let atoms = &display.atoms;
    let states = [
        atoms._NET_WM_STATE_SKIP_TASKBAR,
        atoms._NET_WM_STATE_SKIP_PAGER,
        atoms._NET_WM_STATE_ABOVE,
    ];
    let held: Vec<Atom> = display
        .conn
        .get_property(false, window, atoms._NET_WM_STATE, AtomEnum::ATOM, 0, 64)
        .ok()
        .and_then(|cookie| cookie.reply().ok())
        .and_then(|reply| reply.value32().map(Iterator::collect))
        .unwrap_or_default();
    let missing = missing_from(&held, &states);
    if !missing.is_empty() {
        sent(display.conn.change_property32(
            PropMode::APPEND,
            window,
            atoms._NET_WM_STATE,
            AtomEnum::ATOM,
            &missing,
        ));
    }
    for data in adding(&states) {
        ask(display, window, atoms._NET_WM_STATE, data);
    }
}

fn adding(states: &[Atom]) -> Vec<[u32; 5]> {
    const ADD: u32 = 1;
    const FROM_AN_APPLICATION: u32 = 1;
    states
        .chunks(2)
        .map(|pair| {
            [
                ADD,
                pair[0],
                pair.get(1).copied().unwrap_or(0),
                FROM_AN_APPLICATION,
                0,
            ]
        })
        .collect()
}

fn missing_from(held: &[Atom], wanted: &[Atom]) -> Vec<Atom> {
    wanted
        .iter()
        .copied()
        .filter(|atom| !held.contains(atom))
        .collect()
}

fn set_type(display: &Display, window: Window, kind: Atom) {
    sent(display.conn.change_property32(
        PropMode::REPLACE,
        window,
        display.atoms._NET_WM_WINDOW_TYPE,
        AtomEnum::ATOM,
        &[kind],
    ));
}

fn refuse_focus(display: &Display, window: Window) {
    let mut hints = WmHints::get(&display.conn, window)
        .ok()
        .and_then(|cookie| cookie.reply().ok())
        .flatten()
        .unwrap_or_default();
    hints.input = Some(false);
    sent(hints.set(&display.conn, window));
}

fn ask(display: &Display, window: Window, message: Atom, data: [u32; 5]) {
    let event = ClientMessageEvent::new(32, window, message, data);
    sent(display.conn.send_event(
        false,
        display.root,
        EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY,
        event,
    ));
}

#[cfg(test)]
mod tests {
    use super::*;
    use x11rb::connection::Connection as _;
    use x11rb::protocol::xproto::{CreateWindowAux, WindowClass};

    #[test]
    fn only_the_states_not_held_yet_are_added() {
        assert_eq!(missing_from(&[], &[7, 8]), vec![7, 8]);
        assert_eq!(missing_from(&[3, 8], &[7, 8]), vec![7]);
        assert!(missing_from(&[8, 7, 3], &[7, 8]).is_empty());
    }

    #[test]
    fn the_states_go_two_to_a_message_and_an_odd_one_alone() {
        assert_eq!(adding(&[7, 8, 9]), vec![[1, 7, 8, 1, 0], [1, 9, 0, 1, 0]]);
        assert_eq!(adding(&[7, 8]), vec![[1, 7, 8, 1, 0]]);
        assert!(adding(&[]).is_empty());
    }

    #[test]
    fn no_glass_is_worn() {
        assert!(!wear_glass(1, true, 14.0));
        take_off_glass(1);
    }

    #[test]
    fn only_a_real_window_is_dressed() {
        assert_eq!(xid(0), None);
        assert_eq!(xid(-1), None);
        assert_eq!(xid(isize::try_from(u64::from(u32::MAX) + 1).unwrap()), None);
        assert_eq!(xid(0x0420_0003), Some(0x0420_0003));
    }

    #[test]
    fn the_bear_shows_only_where_the_session_allows_x11_features() {
        assert_eq!(shows_the_bear(), session::current().x11_only_features());
    }

    #[test]
    fn a_handle_that_is_no_window_never_reaches_the_server() {
        keep_off_the_taskbar(0, 14.0);
        keep_off_the_taskbar(-1, 14.0);
        never_activates(0);
        never_activates(-1);
        tuck_beside(0, 2, true);
        tuck_beside(1, -1, false);
    }

    #[test]
    fn the_largest_window_id_is_kept_and_the_widest_handles_are_not() {
        assert_eq!(xid(isize::try_from(u32::MAX).unwrap()), Some(u32::MAX));
        assert_eq!(xid(1), Some(1));
        assert_eq!(xid(isize::MIN), None);
        assert_eq!(
            xid(isize::MAX),
            if usize::BITS > 32 {
                None
            } else {
                Some(isize::MAX as u32)
            }
        );
    }

    /// Read over another connection, as the window manager does the moment the window is mapped.
    #[test]
    fn a_window_that_never_activates_says_so_before_it_is_mapped() {
        if !session::current().x11_only_features() {
            return;
        }
        let (conn, screen) = x11rb::connect(None).expect("the X server");
        let window = conn.generate_id().expect("an id");
        conn.create_window(
            x11rb::COPY_DEPTH_FROM_PARENT,
            window,
            conn.setup().roots[screen].root,
            0,
            0,
            10,
            10,
            0,
            WindowClass::INPUT_OUTPUT,
            x11rb::COPY_FROM_PARENT,
            &CreateWindowAux::new(),
        )
        .expect("asked")
        .check()
        .expect("a window");

        never_activates(isize::try_from(window).expect("a handle"));

        let hints = WmHints::get(&conn, window).expect("asked").reply();
        assert_eq!(hints.expect("read").expect("hints").input, Some(false));
        let atoms = &display().expect("a display").atoms;
        let kind = conn
            .get_property(
                false,
                window,
                atoms._NET_WM_WINDOW_TYPE,
                AtomEnum::ATOM,
                0,
                1,
            )
            .expect("asked")
            .reply()
            .expect("read");
        assert_eq!(
            kind.value32().and_then(|mut kinds| kinds.next()),
            Some(atoms._NET_WM_WINDOW_TYPE_NOTIFICATION)
        );
    }

    #[test]
    fn past_x11_nothing_is_asked() {
        if !session::current().x11_only_features() {
            keep_off_the_taskbar(1, 14.0);
            never_activates(1);
            tuck_beside(1, 2, true);
            tuck_beside(1, 0, false);
        }
    }
}
