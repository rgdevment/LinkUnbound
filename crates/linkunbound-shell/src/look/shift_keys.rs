//! What Shift means to the picker's keys beside Tab, and what the side arrows put away. It lives
//! beside the look so the resident's own file does not grow.

use linkunbound_shell::{Look, Picker};
use slint::ComponentHandle;

fn picker() -> Picker {
    i_slint_backend_testing::init_no_event_loop();
    Picker::new().expect("a window")
}

/// What a key says about Shift, as the picker's own keys hear it.
fn shift_heard_with(picker: &Picker, typed: &str) -> bool {
    let heard = std::rc::Rc::new(std::cell::Cell::new(None));
    let seen = std::rc::Rc::clone(&heard);
    picker.on_typed(move |_, private, _| {
        seen.set(Some(private));
        true
    });
    press(picker, typed);
    release(picker, typed);
    heard.get().expect("the key reached the picker")
}

/// A shown, active picker whose reaches step to 7, for the keys that walk them.
fn picker_stepping_reaches() -> Picker {
    use slint::platform::WindowEvent;
    let picker = picker();
    picker.on_step_reach(|_| 7);
    picker.on_step_row(|_, _| 0);
    picker.show().expect("shown");
    picker
        .window()
        .dispatch_event(WindowEvent::WindowActiveChanged(true));
    picker
}

fn press(picker: &Picker, key: impl Into<slint::SharedString>) {
    picker
        .window()
        .dispatch_event(slint::platform::WindowEvent::KeyPressed { text: key.into() });
}

fn release(picker: &Picker, key: impl Into<slint::SharedString>) {
    picker
        .window()
        .dispatch_event(slint::platform::WindowEvent::KeyReleased { text: key.into() });
}

fn shift_and_step_back(key: slint::platform::Key) {
    use slint::platform::Key;
    let picker = picker_stepping_reaches();
    press(&picker, Key::Shift);
    assert!(picker.get_private_on(), "Shift alone lights the mask");
    press(&picker, key);
    assert_eq!(picker.get_reach_index(), 7, "the key stepped the reaches");
    assert!(
        !picker.get_private_on(),
        "Shift+Tab is not Shift to open privately"
    );
    release(&picker, key);
    assert!(!picker.get_private_on(), "Tab let go with Shift still held");
    press(&picker, Key::Shift);
    assert!(
        !picker.get_private_on(),
        "Shift's autorepeat keeps the mask dark"
    );
}

#[test]
fn shift_tab_steps_back_without_lighting_the_private_mask() {
    shift_and_step_back(slint::platform::Key::Tab);
}

#[test]
fn shift_backtab_steps_back_without_lighting_the_private_mask() {
    shift_and_step_back(slint::platform::Key::Backtab);
}

#[test]
fn shift_let_go_after_shift_tab_lights_the_mask_again() {
    use slint::platform::Key;
    let picker = picker_stepping_reaches();
    press(&picker, Key::Shift);
    press(&picker, Key::Tab);
    release(&picker, Key::Tab);
    release(&picker, Key::Shift);
    assert!(!picker.get_private_on());
    press(&picker, Key::Shift);
    assert!(picker.get_private_on(), "a new Shift lights the mask");
}

#[test]
fn moving_on_with_shift_after_shift_tab_keeps_the_mask_dark() {
    use slint::platform::Key;
    let picker = picker_stepping_reaches();
    press(&picker, Key::Shift);
    press(&picker, Key::Tab);
    for key in [Key::DownArrow, Key::LeftArrow, Key::Control, Key::Backtab] {
        press(&picker, key);
        release(&picker, key);
        assert!(!picker.get_private_on(), "{key:?} with Shift lit the mask");
    }
}

#[test]
fn a_key_typed_with_shift_after_shift_tab_still_opens_privately() {
    use slint::platform::Key;
    let picker = picker_stepping_reaches();
    press(&picker, Key::Shift);
    press(&picker, Key::Tab);
    release(&picker, Key::Tab);
    assert!(shift_heard_with(&picker, "!"), "Shift held opens privately");
}

#[test]
fn the_side_arrows_put_the_reach_menu_away_in_every_look() {
    use slint::platform::Key;
    let mut failures = Vec::new();
    let picker = picker_stepping_reaches();
    for look in [Look::Bear, Look::Tiles, Look::Compact, Look::List] {
        for (name, arrow) in [("Left", Key::LeftArrow), ("Right", Key::RightArrow)] {
            picker.set_look(look);
            picker.set_more_open(true);
            press(&picker, arrow);
            if picker.get_more_open() {
                failures.push(format!("{look:?} {name} left the reach menu open"));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn the_focus_watch_hearing_shift_held_keeps_it_spent_until_let_go() {
    use slint::platform::Key;
    let picker = picker_stepping_reaches();
    press(&picker, Key::Shift);
    press(&picker, Key::Tab);
    assert!(!picker.get_private_on());
    assert!(picker.get_shift_spent());
    picker.invoke_hear_shift(true);
    assert!(!picker.get_private_on(), "held Shift stays spent");
    assert!(picker.get_shift_spent());
    picker.invoke_hear_shift(false);
    assert!(!picker.get_shift_spent(), "letting go clears it");
    picker.invoke_hear_shift(true);
    assert!(picker.get_private_on(), "a new Shift lights the mask");
}

#[test]
fn a_pinned_mask_survives_shift_let_go() {
    let picker = picker_stepping_reaches();
    picker.set_pinned_private(true);
    picker.invoke_hear_shift(false);
    assert!(picker.get_private_on());
}
