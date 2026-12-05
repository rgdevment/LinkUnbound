//! What every Unix but macOS gets today, branch by branch, arrives here with each capability.

mod appearance;
mod arrival;
mod browsers;
mod clipboard;
mod dressing;
mod focus;
mod fonts;
mod icons;
mod keyboard;
mod link_source;
mod placing;
mod tray;

#[cfg(test)]
mod tests {
    use crate::platform::{Clipboard, Current, Dressing, Keyboard};

    #[test]
    fn a_system_with_no_host_answers_nothing_and_never_blocks_the_picker() {
        assert!(!Current.shift_is_down());
        assert!(!Current.copy_text("a"));
        Current.keep_off_the_taskbar(1, 14.0);
        assert_eq!(Current.digit_behind('!'), None);
    }
}
