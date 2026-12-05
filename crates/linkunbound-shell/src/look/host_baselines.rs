//! What the host answers where no machine is asked, per system. It lives beside the look
//! so the resident's own file does not grow while the host moves out of it.

use linkunbound_shell::platform::{Current, Dressing, Keyboard};

/// What the host answers with no machine behind it, the same on every run of a system:
/// a digit is a digit under any key.
#[test]
fn the_host_answers_what_it_always_has_where_no_machine_is_asked() {
    for digit in 1..=9u32 {
        let typed = char::from_digit(digit, 10).expect("a digit");
        assert_eq!(Current.digit_behind(typed), Some(digit), "{typed}");
    }
    for typed in ['0', 'a', 'Z', ' '] {
        assert_eq!(Current.digit_behind(typed), None, "{typed}");
    }
    Current.never_activates(0);
}
