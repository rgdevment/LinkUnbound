//! How the system looks, with no portal asked yet: dark and see-through.

pub fn windows_are_light() -> bool {
    false
}

pub fn reduces_transparency() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_look_is_dark_and_see_through() {
        assert!(!windows_are_light());
        assert!(!reduces_transparency());
    }
}
