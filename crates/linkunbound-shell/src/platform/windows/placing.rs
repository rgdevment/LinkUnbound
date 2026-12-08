use crate::platform::Placing;
use linkunbound_platform::System;

impl Placing for System {
    const IN_POINTS: bool = false;
    const SWALLOWS_THE_DRAG_RELEASE: bool = false;
    const PLACES_AGAIN_AT_A_NEW_SCALE: bool = true;
    const HALO: f32 = 18.0;

    fn cursor(&self) -> Option<(i32, i32)> {
        linkunbound_win::cursor()
    }

    fn work_area_at(&self, x: i32, y: i32) -> Option<(i32, i32, i32, i32)> {
        linkunbound_win::work_area_at(x, y)
    }
}

#[cfg(test)]
mod tests {
    use crate::platform::fake::{self, WindowsLike};
    use crate::platform::{Current, Placing};

    #[test]
    fn windows_places_in_pixels_and_paints_its_own_shadow_like_its_double() {
        const { assert!(!<Current as Placing>::IN_POINTS) };
        const { assert!(!<Current as Placing>::SWALLOWS_THE_DRAG_RELEASE) };
        assert_eq!(
            <Current as Placing>::SWALLOWS_THE_DRAG_RELEASE,
            <fake::System<WindowsLike> as Placing>::SWALLOWS_THE_DRAG_RELEASE
        );
        const { assert!(<Current as Placing>::PLACES_AGAIN_AT_A_NEW_SCALE) };
        assert_eq!(
            <Current as Placing>::PLACES_AGAIN_AT_A_NEW_SCALE,
            <fake::System<WindowsLike> as Placing>::PLACES_AGAIN_AT_A_NEW_SCALE
        );
        assert!((<Current as Placing>::HALO - 18.0).abs() < f32::EPSILON);
        assert_eq!(
            <Current as Placing>::IN_POINTS,
            <fake::System<WindowsLike> as Placing>::IN_POINTS
        );
        assert!(
            (<Current as Placing>::HALO - <fake::System<WindowsLike> as Placing>::HALO).abs()
                < f32::EPSILON
        );
    }
}
