use crate::platform::Placing;
use linkunbound_platform::System;

impl Placing for System {
    const IN_POINTS: bool = true;
    const SWALLOWS_THE_DRAG_RELEASE: bool = true;
    const PLACES_AGAIN_AT_A_NEW_SCALE: bool = false;
    const HALO: f32 = 0.0;

    fn cursor(&self) -> Option<(i32, i32)> {
        linkunbound_mac::cursor()
    }

    fn work_area_at(&self, x: i32, y: i32) -> Option<(i32, i32, i32, i32)> {
        linkunbound_mac::work_area_at(x, y)
    }
}

#[cfg(test)]
mod tests {
    use crate::platform::fake::{self, MacLike};
    use crate::platform::{Current, Placing};

    #[test]
    fn macos_places_in_points_and_leaves_the_shadow_to_the_system_like_its_double() {
        const { assert!(<Current as Placing>::IN_POINTS) };
        const { assert!(<Current as Placing>::SWALLOWS_THE_DRAG_RELEASE) };
        assert_eq!(
            <Current as Placing>::SWALLOWS_THE_DRAG_RELEASE,
            <fake::System<MacLike> as Placing>::SWALLOWS_THE_DRAG_RELEASE
        );
        const { assert!(!<Current as Placing>::PLACES_AGAIN_AT_A_NEW_SCALE) };
        assert_eq!(
            <Current as Placing>::PLACES_AGAIN_AT_A_NEW_SCALE,
            <fake::System<MacLike> as Placing>::PLACES_AGAIN_AT_A_NEW_SCALE
        );
        assert!((<Current as Placing>::HALO - 0.0).abs() < f32::EPSILON);
        assert_eq!(
            <Current as Placing>::IN_POINTS,
            <fake::System<MacLike> as Placing>::IN_POINTS
        );
        assert!(
            (<Current as Placing>::HALO - <fake::System<MacLike> as Placing>::HALO).abs()
                < f32::EPSILON
        );
    }
}
