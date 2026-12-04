//! What the host answers where no machine is asked, per system. It lives beside the look
//! so the resident's own file does not grow while the host moves out of it.

use crate::host;
use linkunbound_core::Browser;
use linkunbound_shell::platform::{Current, Keyboard};

#[allow(dead_code)]
fn browser_named(id: &str) -> Browser {
    Browser {
        id: id.to_owned(),
        name: id.to_owned(),
        exe: format!("{id}.exe"),
        profiles: Vec::new(),
        extra_args: Vec::new(),
        private_flag: None,
        icon_path: None,
        custom: false,
        hidden: false,
        keys: Default::default(),
        hidden_profiles: Default::default(),
        profile_order: Default::default(),
    }
}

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
    host::never_activates(0);
}

/// A system with no host of its own answers «nothing found, nothing in front, nothing held»,
/// and the picker still opens: this is what the refactor must keep for the systems that
/// borrow the empty host.
#[cfg(not(any(windows, target_os = "macos")))]
#[test]
fn a_system_with_no_host_answers_nothing_and_never_blocks_the_picker() {
    use linkunbound_shell::platform::Clipboard;
    assert!(host::browsers().is_empty());
    let browser = browser_named("chrome");
    assert_eq!(host::icon(&browser, 24), None);
    assert_eq!(host::clicked_in(), None);
    assert!(!host::light_windows());
    assert!(!Current.shift_is_down());
    assert!(!Current.copy_text("a"));
    host::keep_off_the_taskbar(1, 14.0);
    assert_eq!(Current.digit_behind('!'), None);
}
