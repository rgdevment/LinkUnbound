//! Who holds the keyboard: only the picker hears its focus, so the view asked about is the picker.

use crate::placing::x11::{Display, display};
use crate::session::{self, Backend};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock, PoisonError};
use std::time::Duration;
use x11rb::connection::Connection;
use x11rb::protocol::Event;
use x11rb::protocol::xproto::{
    AtomEnum, ClientMessageEvent, ConnectionExt as _, CreateWindowAux, EventMask, MapState,
    PropMode, Window, WindowClass,
};
use x11rb::wrapper::ConnectionExt as _;

static PICKER_FOCUSED: AtomicBool = AtomicBool::new(false);

const FROM_AN_APPLICATION: u32 = 1;

const MAP_CHECKS: u32 = 50;
const MAP_CHECK_EVERY: Duration = Duration::from_millis(10);

pub fn noticed(focused: bool) {
    PICKER_FOCUSED.store(focused, Ordering::Relaxed);
}

fn on_x11(view: isize) -> Option<Window> {
    if session::current().backend != Backend::X11 {
        return None;
    }
    Window::try_from(view).ok().filter(|&window| window != 0)
}

/// On Wayland no client may ask.
pub fn take_the_keyboard(view: isize) {
    if let Some(window) = on_x11(view) {
        let _ = std::thread::Builder::new()
            .name("x11-front".into())
            .spawn(move || ask_once_mapped(window));
    }
}

/// Asked before it is mapped, or with no time, a window manager's focus-stealing guard refuses.
fn ask_once_mapped(window: Window) {
    let Some(display) = display() else { return };
    let mut checks = 0;
    while !is_viewable(display, window) {
        if checks == MAP_CHECKS {
            return;
        }
        std::thread::sleep(MAP_CHECK_EVERY);
        checks += 1;
    }
    let time = server_time(display).unwrap_or(x11rb::CURRENT_TIME);
    let event =
        ClientMessageEvent::new(32, window, display.atoms._NET_ACTIVE_WINDOW, the_ask(time));
    let mask = EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY;
    if display
        .conn
        .send_event(false, display.root, mask, event)
        .is_ok()
    {
        let _ = display.conn.flush();
    }
}

const fn the_ask(time: u32) -> [u32; 5] {
    [FROM_AN_APPLICATION, time, 0, 0, 0]
}

fn is_viewable(display: &Display, window: Window) -> bool {
    display
        .conn
        .get_window_attributes(window)
        .ok()
        .and_then(|cookie| cookie.reply().ok())
        .is_some_and(|attributes| attributes.map_state == MapState::VIEWABLE)
}

/// The server's clock, read off the `PropertyNotify` an empty append to a window of ours brings.
fn server_time(display: &Display) -> Option<u32> {
    static TURN: Mutex<()> = Mutex::new(());
    let _turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
    let clock = clock_window(display)?;
    display
        .conn
        .change_property8(
            PropMode::APPEND,
            clock,
            AtomEnum::WM_NAME,
            AtomEnum::STRING,
            &[],
        )
        .ok()?
        .check()
        .ok()?;
    stamped_on(
        clock,
        std::iter::from_fn(|| display.conn.poll_for_event().ok().flatten()),
    )
}

/// The time a window manager's focus-stealing guard measures an ask against: an older one, like
/// the last input a process saw, loses to whatever the person touched since.
#[must_use]
pub fn x11_server_time() -> Option<u32> {
    server_time(display()?)
}

/// The startup id a browser chosen this instant is launched with on X11: stamped with the server's
/// time now, never with that of an input heard before the one that chose.
#[must_use]
pub fn startup_id_now() -> Option<String> {
    stamped_if(session::current().backend == Backend::X11, x11_server_time)
}

fn stamped_if(on_x11: bool, now: impl FnOnce() -> Option<u32>) -> Option<String> {
    if !on_x11 {
        return None;
    }
    now()
        .filter(|&time| time != x11rb::CURRENT_TIME)
        .map(crate::activation::startup_id_at)
}

fn stamped_on(clock: Window, mut events: impl Iterator<Item = Event>) -> Option<u32> {
    events.find_map(|event| match event {
        Event::PropertyNotify(notify) if notify.window == clock => Some(notify.time),
        _ => None,
    })
}

/// Only a window made is kept: a failed attempt is tried again on the next ask.
fn clock_window(display: &Display) -> Option<Window> {
    static CLOCK: OnceLock<Window> = OnceLock::new();
    if let Some(&clock) = CLOCK.get() {
        return Some(clock);
    }
    let id = display.conn.generate_id().ok()?;
    display
        .conn
        .create_window(
            x11rb::COPY_DEPTH_FROM_PARENT,
            id,
            display.root,
            -1,
            -1,
            1,
            1,
            0,
            WindowClass::INPUT_ONLY,
            x11rb::COPY_FROM_PARENT,
            &CreateWindowAux::new().event_mask(EventMask::PROPERTY_CHANGE),
        )
        .ok()?
        .check()
        .ok()?;
    Some(*CLOCK.get_or_init(|| id))
}

fn input_focus() -> Option<Window> {
    let display = display()?;
    Some(display.conn.get_input_focus().ok()?.reply().ok()?.focus)
}

/// A grab, like dragging the bear, reports a focus loss to winit but leaves the input focus be.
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

/// The desktops whose compositor is Mutter, as `XDG_CURRENT_DESKTOP` names them.
const ON_MUTTER: [&str; 2] = ["GNOME", "Pantheon"];

fn runs_on_mutter(desktops: &str) -> bool {
    desktops
        .split(':')
        .any(|desktop| ON_MUTTER.contains(&desktop))
}

/// Mutter honours a browser's token only while the window it names still holds the keyboard,
/// and the browser asks it up to a few hundred milliseconds after the choice, so the picker has
/// to outlive it. KWin and X11 need no such wait.
pub fn the_picker_waits_for_the_browser() -> bool {
    static WAITS: OnceLock<bool> = OnceLock::new();
    *WAITS.get_or_init(|| {
        session::current().backend == Backend::Wayland
            && runs_on_mutter(&std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default())
    })
}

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
    }

    #[test]
    fn the_ask_comes_from_an_application_stamped_with_the_time_given() {
        assert_eq!(the_ask(4_242), [FROM_AN_APPLICATION, 4_242, 0, 0, 0]);
        assert_eq!(the_ask(x11rb::CURRENT_TIME)[1], 0);
    }

    #[test]
    fn the_server_s_clock_reads_and_an_unmapped_window_is_never_viewable() {
        let Some(display) = display() else { return };
        let clock = clock_window(display).expect("a window of ours");
        assert_eq!(clock_window(display), Some(clock));
        assert!(server_time(display).is_some_and(|time| time > 0));
        assert!(!is_viewable(display, clock));
        ask_once_mapped(clock);
    }

    #[test]
    fn the_time_is_the_one_our_clock_window_was_stamped_with() {
        use x11rb::protocol::xproto::{FocusInEvent, PropertyNotifyEvent};
        let stamp = |window, time| {
            Event::PropertyNotify(PropertyNotifyEvent {
                window,
                time,
                ..PropertyNotifyEvent::default()
            })
        };
        let events = vec![
            Event::FocusIn(FocusInEvent::default()),
            stamp(9, 100),
            stamp(7, 4_242),
            stamp(7, 5_000),
        ];
        assert_eq!(stamped_on(7, events.clone().into_iter()), Some(4_242));
        assert_eq!(stamped_on(8, events.into_iter()), None);
    }

    #[test]
    fn only_x11_stamps_a_startup_id_and_never_with_no_time() {
        assert_eq!(stamped_if(false, || panic!("Wayland reads no clock")), None);
        assert_eq!(stamped_if(true, || None), None);
        assert_eq!(stamped_if(true, || Some(x11rb::CURRENT_TIME)), None);
        let id = stamped_if(true, || Some(1_163_358)).expect("a startup id");
        assert!(id.ends_with("_TIME1163358"), "{id}");
    }

    #[test]
    fn mutter_is_told_by_the_desktops_it_runs() {
        for desktops in ["GNOME", "ubuntu:GNOME", "GNOME-Classic:GNOME", "Pantheon"] {
            assert!(runs_on_mutter(desktops), "{desktops}");
        }
        for desktops in ["", "KDE", "X-Cinnamon", "GNOME-Flashback", "XFCE"] {
            assert!(!runs_on_mutter(desktops), "{desktops}");
        }
    }

    #[test]
    fn the_server_s_input_focus_outweighs_what_winit_heard() {
        assert!(in_front(Some((7, 7)), false));
        assert!(!in_front(Some((7, 9)), true));
        assert!(in_front(None, true));
        assert!(!in_front(None, false));
    }
}
