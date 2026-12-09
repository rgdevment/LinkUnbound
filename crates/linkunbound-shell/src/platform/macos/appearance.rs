use crate::platform::{Appearance, Current, Shape};

impl Appearance for Current {
    fn light_windows(&self) -> bool {
        linkunbound_mac::windows_are_light()
    }

    fn see_through(&self) -> bool {
        !linkunbound_mac::reduces_transparency()
    }

    fn tint(&self) -> f32 {
        if linkunbound_mac::liquid_glass() {
            0.6
        } else {
            0.5
        }
    }

    fn accent(&self) -> Option<[f32; 3]> {
        None
    }

    fn shape(&self) -> Shape {
        Shape::MACOS
    }
}

#[cfg(test)]
mod tests {
    use crate::platform::fake::{MacLike, Profile};
    use crate::platform::{Appearance, Current, Shape};

    /// macOS blends every window; only asking for less transparency takes the see-through away.
    #[test]
    fn macos_blends_every_window_and_lays_a_thin_tone_over_its_glass() {
        assert!(Current.blends());
        assert_eq!(
            Current.see_through(),
            !linkunbound_mac::reduces_transparency()
        );
        assert!([0.5, 0.6].contains(&Current.tint()));
        assert!([0.5, 0.6].contains(&MacLike::TINT));
        let _ = Current.light_windows();
    }

    #[test]
    fn macos_wears_its_own_rounder_corners_like_its_double() {
        assert_eq!(Current.shape(), Shape::MACOS);
        assert_eq!(Current.shape(), MacLike::SHAPE);
        assert!(!Current.asks_for_contrast());
    }

    #[test]
    fn macos_has_no_accent_of_its_own_to_lend() {
        assert_eq!(Current.accent(), None);
    }
}
