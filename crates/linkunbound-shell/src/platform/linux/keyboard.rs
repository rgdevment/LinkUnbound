use crate::platform::Keyboard;
use linkunbound_linux::keyboard;
use linkunbound_platform::System;
use slint::winit_030::winit::event::{ElementState, WindowEvent};
use slint::winit_030::winit::keyboard::{KeyCode, PhysicalKey};

/// Heard before Slint handles the same event, so the key is known when the character arrives.
pub(super) fn heard(event: &WindowEvent) {
    match event {
        WindowEvent::ModifiersChanged(modifiers) => {
            keyboard::shift_changed(modifiers.state().shift_key());
        }
        WindowEvent::KeyboardInput {
            event,
            is_synthetic: false,
            ..
        } => match event.state {
            ElementState::Pressed => keyboard::key_pressed(digit_of(event.physical_key)),
            ElementState::Released => keyboard::key_released(digit_of(event.physical_key)),
        },
        WindowEvent::Focused(false) => keyboard::keyboard_lost(),
        _ => {}
    }
}

fn digit_of(key: PhysicalKey) -> Option<u32> {
    let PhysicalKey::Code(code) = key else {
        return None;
    };
    [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
        KeyCode::Digit6,
        KeyCode::Digit7,
        KeyCode::Digit8,
        KeyCode::Digit9,
    ]
    .iter()
    .position(|digit| *digit == code)
    .and_then(|at| u32::try_from(at + 1).ok())
}

impl Keyboard for System {
    const COMMAND_IS_META: bool = false;

    fn shift_is_down(&self) -> bool {
        linkunbound_linux::shift_is_down()
    }

    fn digit_behind(&self, typed: char) -> Option<u32> {
        linkunbound_linux::digit_behind(typed)
    }

    fn keys_let_go(&self) {
        keyboard::keyboard_lost();
    }
}

#[cfg(test)]
mod tests {
    use super::{digit_of, heard};
    use crate::platform::{Keyboard, conformance};
    use linkunbound_platform::System;
    use slint::winit_030::winit::event::{Modifiers, WindowEvent};
    use slint::winit_030::winit::keyboard::{KeyCode, ModifiersState, NativeKeyCode, PhysicalKey};

    #[test]
    fn no_shift_and_a_plain_digit_until_a_key_is_heard() {
        conformance::keyboard(&System);
        const { assert!(!<System as Keyboard>::COMMAND_IS_META) };
        assert!(!System.shift_is_down());
        assert_eq!(System.digit_behind('!'), None);
        for digit in 1..=9u32 {
            let typed = char::from_digit(digit, 10).expect("a digit");
            assert_eq!(System.digit_behind(typed), Some(digit));
        }
    }

    #[test]
    fn shift_follows_the_modifiers_until_the_keyboard_is_lost() {
        heard(&WindowEvent::ModifiersChanged(Modifiers::from(
            ModifiersState::SHIFT,
        )));
        assert!(System.shift_is_down());
        heard(&WindowEvent::ModifiersChanged(Modifiers::from(
            ModifiersState::CONTROL,
        )));
        assert!(!System.shift_is_down());
        heard(&WindowEvent::ModifiersChanged(Modifiers::from(
            ModifiersState::SHIFT,
        )));
        heard(&WindowEvent::Focused(false));
        assert!(!System.shift_is_down());
    }

    #[test]
    fn shift_is_forgotten_once_the_picker_goes_away() {
        heard(&WindowEvent::ModifiersChanged(Modifiers::from(
            ModifiersState::SHIFT,
        )));
        assert!(System.shift_is_down());
        System.keys_let_go();
        assert!(!System.shift_is_down());
        assert_eq!(System.digit_behind('!'), None);
    }

    #[test]
    fn only_the_digit_row_names_a_digit() {
        assert_eq!(digit_of(PhysicalKey::Code(KeyCode::Digit1)), Some(1));
        assert_eq!(digit_of(PhysicalKey::Code(KeyCode::Digit9)), Some(9));
        for other in [KeyCode::Digit0, KeyCode::Numpad1, KeyCode::KeyQ] {
            assert_eq!(digit_of(PhysicalKey::Code(other)), None, "{other:?}");
        }
        assert_eq!(
            digit_of(PhysicalKey::Unidentified(NativeKeyCode::Xkb(10))),
            None
        );
    }

    #[test]
    fn gaining_focus_keeps_shift_and_other_events_are_ignored() {
        heard(&WindowEvent::ModifiersChanged(Modifiers::from(
            ModifiersState::SHIFT,
        )));
        heard(&WindowEvent::Focused(true));
        heard(&WindowEvent::CloseRequested);
        assert!(System.shift_is_down());
    }

    #[test]
    fn shift_with_other_modifiers_still_counts() {
        heard(&WindowEvent::ModifiersChanged(Modifiers::from(
            ModifiersState::SHIFT | ModifiersState::CONTROL,
        )));
        assert!(System.shift_is_down());
        heard(&WindowEvent::ModifiersChanged(Modifiers::from(
            ModifiersState::empty(),
        )));
        assert!(!System.shift_is_down());
    }
}
