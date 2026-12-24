use std::cell::RefCell;
use std::rc::Rc;

use linkunbound_shell::Picker;
use linkunbound_shell::platform::{Current, Focus as _};

use crate::{Shown, look, next_in_line, ui};

/// Esc, Alt+F4 or a click elsewhere: the picker goes, and whatever queued behind it comes up.
pub fn dismissed(picker: &Picker, shown: &Rc<RefCell<Shown>>) {
    look::put_away(picker);
    Current.let_whoever_opens_next_come_forward();
    if let Some(ui) = ui() {
        next_in_line(picker, &ui.words.get(), shown);
    }
}

#[cfg(test)]
mod tests {
    use super::dismissed;
    use crate::{Arrival, UI, present};
    use linkunbound_shell::platform::Current;
    use slint::ComponentHandle;
    use slint::platform::{Key, WindowEvent};
    use std::rc::Rc;

    #[test]
    fn a_link_arriving_while_the_picker_is_still_opening_waits_for_the_first_one() {
        let ui = crate::tests::headless_ui();
        let show = |url: &str| {
            let arrival = Arrival {
                url: url.to_owned(),
                source: None,
            };
            present(&ui.picker, &ui.words.get(), &ui.shown, arrival)
        };
        let on_screen = || ui.shown.borrow().url.clone();

        assert!(show("https://one.test/"));
        ui.watch_focus();
        assert!(!show("https://two.test/"), "it waits its turn");
        assert_eq!(on_screen().as_deref(), Some("https://one.test/"));

        dismissed(&ui.picker, &ui.shown);
        assert!(ui.picker.window().is_visible());
        assert_eq!(on_screen().as_deref(), Some("https://two.test/"));
        assert!(ui.shown.borrow().waiting.is_empty());
    }

    #[test]
    fn a_picker_put_away_with_esc_and_then_quitting_leaves_nothing_for_the_exit() {
        let ui = crate::tests::headless_ui();
        {
            let handle = ui.picker.as_weak();
            let shown = Rc::clone(&ui.shown);
            ui.picker.on_dismissed(move || {
                if let Some(window) = handle.upgrade() {
                    dismissed(&window, &shown);
                }
            });
        }
        let arrival = Arrival {
            url: "https://esc.test/".to_owned(),
            source: None,
        };
        assert!(present(&ui.picker, &ui.words.get(), &ui.shown, arrival));
        ui.watch_focus();
        assert!(ui.picker.window().is_visible());

        for event in [
            WindowEvent::KeyPressed {
                text: Key::Escape.into(),
            },
            WindowEvent::KeyReleased {
                text: Key::Escape.into(),
            },
        ] {
            ui.picker.window().dispatch_event(event);
        }
        assert!(!ui.picker.window().is_visible(), "Esc put the picker away");

        let pump = slint::Timer::default();
        let held = Rc::clone(&ui);
        pump.start(
            slint::TimerMode::Repeated,
            std::time::Duration::from_secs(60),
            move || {
                let _ = &held;
            },
        );
        let gone = Rc::downgrade(&ui);
        drop(ui);
        linkunbound_shell::shortcut::put_down(&Current);
        linkunbound_shell::leave::put_down(&UI, pump);
        assert!(
            gone.upgrade().is_none(),
            "nothing kept the resident's windows"
        );
        assert!(UI.with_borrow(Option::is_none));
    }
}
