//! What a copy that just started is here for: to stay as the resident, to hand its link over, or
//! to answer that one link itself when there is nobody it can trust with it.

use std::time::Duration;

use linkunbound_shell::platform::{Arrival as _, Current};
use linkunbound_shell::single;
use slint::ComponentHandle;

use crate::{Ui, held, life, open_settings, ui};

#[derive(Debug, PartialEq, Eq)]
enum Seat {
    Resident,
    /// The channel is somebody else's and they were not told, or this copy may not hold it: the
    /// link is answered here, with no tray, no shortcut and no run of its own, and then it leaves.
    OneLink,
    /// The link went to the resident, or to a copy of this one with the desktop's own rights.
    HandedOver,
    /// This copy cannot stay, and came with no link.
    NothingToSay,
}

/// Whether this copy stays as the resident or only for its link, and nothing when it is done.
pub fn taken(link: Option<&str>, hushed: bool) -> Option<bool> {
    let seat = settle(
        link,
        || Current.started_over_on_the_desktop(),
        || Current.may_be_the_resident() && single::claim(held::handed_to_the_loop).is_some(),
        single::hand_over,
    );
    match seat {
        Seat::Resident => {
            life::settled();
            Some(true)
        }
        Seat::OneLink => Some(false),
        Seat::HandedOver => None,
        Seat::NothingToSay => {
            // A second copy at sign-in, or the one the installer relaunched before the old
            // resident had let go: nobody asked for a window.
            if !hushed {
                open_settings();
            }
            None
        }
    }
}

fn settle(
    link: Option<&str>,
    started_over: impl FnOnce() -> bool,
    claims: impl Fn() -> bool,
    hands_over: impl FnOnce(&str) -> bool,
) -> Seat {
    if started_over() {
        return Seat::HandedOver;
    }
    if claims() {
        return Seat::Resident;
    }
    let Some(link) = link else {
        return Seat::NothingToSay;
    };
    if hands_over(link) {
        return Seat::HandedOver;
    }
    // A resident that will not take the link may be one that is no longer there: the socket it
    // held is free again, and leaving here dropped a click already made.
    if claims() {
        return Seat::Resident;
    }
    Seat::OneLink
}

const LOOKS_EVERY: Duration = Duration::from_millis(200);

/// Asked for once the link is on its way, so the first look already finds what it put up.
pub fn leave_once_answered() {
    slint::Timer::single_shot(LOOKS_EVERY, || {
        if ui().is_some_and(|ui| still_answering(&ui)) {
            leave_once_answered();
        } else {
            slint::quit_event_loop().unwrap_or(());
        }
    });
}

fn still_answering(ui: &Ui) -> bool {
    ui.picker.window().is_visible()
        || ui.notice.window().is_visible()
        || ui.notice_wait.running()
        || ui.countdown.running()
        || !ui.shown.borrow().waiting.is_empty()
}

#[cfg(test)]
mod tests {
    use super::{Seat, settle, still_answering};
    use crate::tests::headless_ui;
    use slint::ComponentHandle;
    use std::cell::Cell;

    const LINK: Option<&str> = Some("https://a.test/");

    /// What `settle` answers when the name is won on the given tries, and whether the link was
    /// offered to whoever holds it.
    fn seat(link: Option<&str>, over: bool, won: [bool; 2], taken: bool) -> (Seat, bool) {
        let tries = Cell::new(0);
        let offered = Cell::new(false);
        let seat = settle(
            link,
            || over,
            || won[tries.replace(tries.get() + 1)],
            |_| {
                offered.set(true);
                taken
            },
        );
        (seat, offered.get())
    }

    #[test]
    fn the_first_copy_stays_and_the_next_hands_its_link_over() {
        assert_eq!(
            seat(LINK, false, [true, false], false),
            (Seat::Resident, false)
        );
        assert_eq!(
            seat(None, false, [true, false], false),
            (Seat::Resident, false)
        );
        assert_eq!(
            seat(LINK, false, [false, false], true),
            (Seat::HandedOver, true)
        );
        assert_eq!(
            seat(None, false, [false, false], false),
            (Seat::NothingToSay, false)
        );
    }

    #[test]
    fn a_link_nobody_takes_is_answered_by_the_copy_that_brought_it() {
        assert_eq!(
            seat(LINK, false, [false, true], false),
            (Seat::Resident, true),
            "the name was free again"
        );
        assert_eq!(
            seat(LINK, false, [false, false], false),
            (Seat::OneLink, true),
            "somebody else has it"
        );
    }

    #[test]
    fn a_copy_that_started_over_on_the_desktop_neither_claims_nor_tells() {
        for link in [LINK, None] {
            assert_eq!(
                seat(link, true, [true, true], true),
                (Seat::HandedOver, false)
            );
        }
    }

    #[test]
    fn the_one_link_is_being_answered_while_anything_of_it_is_up() {
        let ui = headless_ui();
        assert!(!still_answering(&ui));
        ui.picker.show().expect("shown");
        assert!(still_answering(&ui));
        ui.picker.hide().expect("hidden");
        ui.notice.show().expect("shown");
        assert!(still_answering(&ui));
        ui.notice.hide().expect("hidden");
        assert!(!still_answering(&ui));
    }

    #[test]
    fn a_notice_counting_down_before_its_window_is_made_is_still_an_answer() {
        let ui = headless_ui();
        ui.notice.set_left(1);
        ui.count_down();
        assert!(still_answering(&ui));
        i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_secs(1));
        assert!(!still_answering(&ui));
    }
}
