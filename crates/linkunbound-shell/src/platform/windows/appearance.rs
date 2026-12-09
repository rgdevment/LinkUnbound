use crate::platform::{Appearance, Current, Shape};

impl Appearance for Current {
    fn light_windows(&self) -> bool {
        linkunbound_win::windows_are_light()
    }

    fn blends(&self) -> bool {
        linkunbound_win::transparency_is_on() && linkunbound_win::blends_windows()
    }

    fn see_through(&self) -> bool {
        linkunbound_win::transparency_is_on()
    }

    fn tint(&self) -> f32 {
        0.8
    }

    fn accent(&self) -> Option<[f32; 3]> {
        None
    }

    fn shape(&self) -> Shape {
        Shape::WINDOWS
    }
}

#[cfg(test)]
mod tests {
    use crate::platform::fake::{Profile, WindowsLike};
    use crate::platform::{Appearance, Current, Shape};

    #[test]
    fn windows_lays_the_milky_tone_of_acrylic_like_its_double() {
        assert_eq!(Current.tint(), 0.8);
        assert_eq!(Current.tint(), WindowsLike::TINT);
    }

    #[test]
    fn windows_wears_the_corners_of_fluent_like_its_double() {
        assert_eq!(Current.shape(), Shape::WINDOWS);
        assert_eq!(Current.shape(), WindowsLike::SHAPE);
        assert!(!Current.asks_for_contrast());
    }

    /// Blending needs transparency on, and see-through is that same switch.
    #[test]
    fn windows_blends_only_what_it_lets_through() {
        if Current.blends() {
            assert!(Current.see_through());
        }
        assert_eq!(Current.see_through(), linkunbound_win::transparency_is_on());
        assert_eq!(
            Current.light_windows(),
            linkunbound_win::windows_are_light()
        );
    }

    #[test]
    fn windows_has_no_accent_of_its_own_to_lend() {
        assert_eq!(Current.accent(), None);
    }
}
