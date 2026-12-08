//! The xdg-activation tokens tabear holds, each good once: taken, never read.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Mutex, PoisonError};

/// Files sets both; Dolphin and KWin's panel only the first; a terminal neither.
const NAMES: [&str; 2] = ["XDG_ACTIVATION_TOKEN", "DESKTOP_STARTUP_ID"];

struct Slot(Mutex<Option<String>>);

impl Slot {
    const fn new() -> Self {
        Self(Mutex::new(None))
    }

    fn keep(&self, token: String) {
        if token.trim().is_empty() {
            return;
        }
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(token);
    }

    fn take(&self) -> Option<String> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).take()
    }
}

static PENDING: Slot = Slot::new();

static ARMED: AtomicBool = AtomicBool::new(false);

static FOR_THE_BROWSER: Slot = Slot::new();

pub fn came_with() -> Option<String> {
    found_in(|name| std::env::var(name).ok())
}

fn found_in(read: impl Fn(&str) -> Option<String>) -> Option<String> {
    NAMES
        .into_iter()
        .find_map(|name| read(name).filter(|token| !token.trim().is_empty()))
}

/// A link that brings its own token outdates the one a picker asked before, which may be left
/// from a picker put away unchosen.
pub fn keep(token: String) {
    if token.trim().is_empty() {
        return;
    }
    forget_the_browsers();
    PENDING.keep(token);
}

/// Only the next window made after the picker came up takes it: a notice made first would spend it.
pub fn arm_the_next_window() {
    ARMED.store(true, Ordering::Relaxed);
}

/// The picker's window already exists, so the token can no longer reach it.
pub fn drop_pending() {
    ARMED.store(false, Ordering::Relaxed);
    drop(PENDING.take());
}

pub fn take_pending() -> Option<String> {
    taken_if(ARMED.swap(false, Ordering::Relaxed), &PENDING)
}

fn taken_if(armed: bool, slot: &Slot) -> Option<String> {
    if armed { slot.take() } else { None }
}

pub fn keep_for_the_browser(token: String) {
    FOR_THE_BROWSER.keep(token);
}

pub fn forget_the_browsers() {
    drop(FOR_THE_BROWSER.take());
}

/// The picker's own token names the input that chose, so it goes first. A link a rule answers
/// brings up no window, and then the token it came with, which names the click in the app it
/// left, goes to the browser instead.
pub fn take_for_the_browser() -> Option<String> {
    FOR_THE_BROWSER
        .take()
        .or_else(|| taken_if(!ARMED.load(Ordering::Relaxed), &PENDING))
}

/// An X11 startup id is weighed by the `_TIME` in it: a window manager lets the browser take the
/// front only if that time is no older than the last input it saw.
#[must_use]
pub fn startup_id_at(time: u32) -> String {
    static COUNT: AtomicU32 = AtomicU32::new(0);
    stamped(
        std::process::id(),
        COUNT.fetch_add(1, Ordering::Relaxed),
        time,
    )
}

fn stamped(pid: u32, count: u32, time: u32) -> String {
    format!("tabear{pid}-{count}_TIME{time}")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// GTK and Mutter read the time as the digits after the last `_TIME`.
    #[test]
    fn a_startup_id_ends_in_the_time_it_was_stamped_with() {
        assert_eq!(stamped(6267, 0, 1_139_633), "tabear6267-0_TIME1139633");
        let id = stamped(6267, 7, u32::MAX);
        assert_eq!(id.rsplit_once("_TIME").map(|(_, t)| t), Some("4294967295"));
    }

    #[test]
    fn each_startup_id_is_told_apart_from_the_last() {
        let first = startup_id_at(42);
        let second = startup_id_at(42);
        assert_ne!(first, second);
        assert!(first.ends_with("_TIME42") && second.ends_with("_TIME42"));
    }

    #[test]
    fn a_slot_hands_its_token_once() {
        let slot = Slot::new();
        assert_eq!(slot.take(), None);
        slot.keep("kwin-4".to_owned());
        assert_eq!(slot.take().as_deref(), Some("kwin-4"));
        assert_eq!(slot.take(), None);
    }

    #[test]
    fn a_slot_does_not_keep_a_blank_token() {
        let slot = Slot::new();
        slot.keep(String::new());
        slot.keep(" \t\n".to_owned());
        assert_eq!(slot.take(), None);
    }

    #[test]
    fn a_blank_token_leaves_the_one_already_kept() {
        let slot = Slot::new();
        slot.keep("kwin-4".to_owned());
        slot.keep("   ".to_owned());
        assert_eq!(slot.take().as_deref(), Some("kwin-4"));
    }

    #[test]
    fn a_newer_token_replaces_the_older_one() {
        let slot = Slot::new();
        slot.keep("kwin-4".to_owned());
        slot.keep("kwin-5".to_owned());
        assert_eq!(slot.take().as_deref(), Some("kwin-5"));
        assert_eq!(slot.take(), None);
    }

    fn env<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
        move |name| {
            pairs
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| (*value).to_owned())
        }
    }

    #[test]
    fn the_first_name_wins_over_the_second() {
        let read = env(&[
            ("XDG_ACTIVATION_TOKEN", "first"),
            ("DESKTOP_STARTUP_ID", "second"),
        ]);
        assert_eq!(found_in(read).as_deref(), Some("first"));
    }

    #[test]
    fn the_startup_id_is_used_when_the_activation_token_is_absent() {
        let read = env(&[("DESKTOP_STARTUP_ID", "second")]);
        assert_eq!(found_in(read).as_deref(), Some("second"));
    }

    #[test]
    fn blank_values_are_skipped_for_the_next_name() {
        let read = env(&[
            ("XDG_ACTIVATION_TOKEN", "  "),
            ("DESKTOP_STARTUP_ID", "second"),
        ]);
        assert_eq!(found_in(read).as_deref(), Some("second"));
        let read = env(&[("XDG_ACTIVATION_TOKEN", ""), ("DESKTOP_STARTUP_ID", "\t")]);
        assert_eq!(found_in(read), None);
    }

    #[test]
    fn no_token_comes_when_neither_name_is_set() {
        assert_eq!(found_in(env(&[])), None);
    }

    #[test]
    fn an_unarmed_window_leaves_the_token_for_the_armed_one() {
        let slot = Slot::new();
        slot.keep("kwin-4".to_owned());
        assert_eq!(taken_if(false, &slot), None);
        assert_eq!(taken_if(true, &slot).as_deref(), Some("kwin-4"));
        assert_eq!(taken_if(true, &slot), None);
    }

    #[test]
    fn the_global_slots_are_independent_and_give_each_token_once() {
        keep("pending-1".to_owned());
        assert_eq!(take_pending(), None);
        arm_the_next_window();
        assert_eq!(take_pending().as_deref(), Some("pending-1"));
        arm_the_next_window();
        assert_eq!(take_pending(), None);
        keep("pending-2".to_owned());
        keep_for_the_browser("browser-1".to_owned());
        assert_eq!(take_pending(), None, "arming lasts one window");
        arm_the_next_window();
        drop_pending();
        assert_eq!(take_pending(), None);
        assert_eq!(take_for_the_browser().as_deref(), Some("browser-1"));
        assert_eq!(take_for_the_browser(), None);
        keep_for_the_browser("browser-2".to_owned());
        forget_the_browsers();
        assert_eq!(take_for_the_browser(), None);
        keep("  ".to_owned());
        assert_eq!(take_pending(), None);

        // A rule brings up no window: the link's own token goes to the browser, and it outdates
        // one a picker left behind.
        keep_for_the_browser("browser-3".to_owned());
        keep("link".to_owned());
        assert_eq!(take_for_the_browser().as_deref(), Some("link"));
        assert_eq!(take_for_the_browser(), None);
        assert_eq!(take_pending(), None, "the link's token went once");

        // A second link comes while the picker is up: the input that chose outweighs its token.
        keep("link-b".to_owned());
        keep_for_the_browser("chosen".to_owned());
        assert_eq!(take_for_the_browser().as_deref(), Some("chosen"));
        assert_eq!(take_for_the_browser().as_deref(), Some("link-b"));
        assert_eq!(take_for_the_browser(), None);

        // A picker is armed: the link's token is the window's, not the browser's.
        keep("link-2".to_owned());
        arm_the_next_window();
        assert_eq!(take_for_the_browser(), None);
        assert_eq!(take_pending().as_deref(), Some("link-2"));

        // The window came to exist without taking it: only the browser's own token is left.
        keep("link-3".to_owned());
        keep_for_the_browser("browser-5".to_owned());
        arm_the_next_window();
        drop_pending();
        assert_eq!(take_for_the_browser().as_deref(), Some("browser-5"));
        assert_eq!(take_for_the_browser(), None);
        assert_eq!(take_pending(), None);
    }
}
