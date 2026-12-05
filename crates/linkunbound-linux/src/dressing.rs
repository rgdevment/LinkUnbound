//! The material and the place of each window, with no compositor asked: no glass is worn.

pub fn wear_glass(_view: isize, _dark: bool, _corner: f64) -> bool {
    false
}

pub fn take_off_glass(_view: isize) {}

pub fn keep_off_the_taskbar(_view: isize, _corner: f64) {}

pub fn tuck_beside(_view: isize, _picker: isize, _under: bool) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_glass_is_worn_and_nothing_is_moved() {
        assert!(!wear_glass(1, true, 14.0));
        take_off_glass(1);
        keep_off_the_taskbar(1, 14.0);
        tuck_beside(1, 2, true);
    }
}
