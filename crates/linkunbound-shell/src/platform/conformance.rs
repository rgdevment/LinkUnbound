use super::{Clipboard, Keyboard};

pub fn keyboard<S: Keyboard>(system: &S) {
    let _ = system.shift_is_down();
    for typed in ['0', 'a', 'Z', ' '] {
        assert_eq!(system.digit_behind(typed), None, "{typed:?}");
    }
    for digit in 1..=9u32 {
        let typed = char::from_digit(digit, 10).expect("a digit");
        let behind = system.digit_behind(typed);
        assert!(
            behind.is_none_or(|found| (1..=9).contains(&found)),
            "{typed:?} is behind {behind:?}"
        );
    }
}

pub fn clipboard_refuses(system: &impl Clipboard) {
    assert!(!system.copy_text("a link"));
    assert!(!system.copy_text(""));
}
