use crate::platform::{Appearance, Current};

/// The portal's scheme, contrast and accent, blended, with the tone laid as milky as over Acrylic.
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

    fn accent(&self) -> Option<[f32; 3]> {
        linkunbound_linux::appearance::accent()
    }
}

#[cfg(test)]
mod tests {
    use crate::platform::fake::{OtherLike, Profile};
    use crate::platform::{Appearance, Current};

    #[test]
    fn linux_blends_and_lays_the_tone_of_every_other_unix() {
        assert!(Current.blends());
        assert_eq!(Current.tint(), 0.77);
        assert_eq!(Current.tint(), OtherLike::TINT);
    }

    #[test]
    fn linux_looks_as_the_portal_says() {
        assert_eq!(
            Current.light_windows(),
            linkunbound_linux::windows_are_light()
        );
        assert_eq!(
            Current.see_through(),
            !linkunbound_linux::reduces_transparency()
        );
    }

    #[test]
    fn linux_lends_the_accent_the_portal_says() {
        assert_eq!(Current.accent(), linkunbound_linux::appearance::accent());
    }
}
