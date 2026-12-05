//! Who holds the keyboard and who is in front, with no compositor asked.

pub fn take_the_keyboard(_view: isize) {}

/// Always in front: a picker is never dismissed for a focus loss nobody reports.
pub fn is_in_front(_view: isize) -> bool {
    true
}

pub fn front_is_ours() -> bool {
    true
}

pub fn front_application() -> isize {
    0
}

pub fn let_whoever_opens_next_come_forward() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_picker_holds_the_front_over_no_application() {
        take_the_keyboard(1);
        let_whoever_opens_next_come_forward();
        for view in [0, 1, 7] {
            assert!(is_in_front(view));
        }
        assert!(front_is_ours());
        assert_eq!(front_application(), 0);
    }
}
