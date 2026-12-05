use crate::platform::{Appearance, Current};

/// Dark, blended and see-through, with the tone laid as milky as over Acrylic.
impl Appearance for Current {
    fn light_windows(&self) -> bool {
        linkunbound_linux::windows_are_light()
    }

    fn see_through(&self) -> bool {
        !linkunbound_linux::reduces_transparency()
    }

    fn tint(&self) -> f32 {
        0.77
    }
}

#[cfg(test)]
mod tests {
    use crate::platform::fake::{OtherLike, Profile};
    use crate::platform::{Appearance, Current};

    #[test]
    fn a_system_with_no_look_of_its_own_is_dark_blended_and_see_through() {
        assert!(!Current.light_windows());
        assert!(Current.blends());
        assert!(Current.see_through());
        assert_eq!(Current.tint(), 0.77);
        assert_eq!(Current.tint(), OtherLike::TINT);
    }
}
