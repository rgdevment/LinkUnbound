use crate::platform::Placing;
use linkunbound_platform::System;

impl Placing for System {
    const IN_POINTS: bool = false;
    const SWALLOWS_THE_DRAG_RELEASE: bool = false;
    const PLACES_AGAIN_AT_A_NEW_SCALE: bool = false;
    const HALO: f32 = 18.0;

    fn cursor(&self) -> Option<(i32, i32)> {
        linkunbound_linux::cursor()
    }

    fn work_area_at(&self, x: i32, y: i32) -> Option<(i32, i32, i32, i32)> {
        linkunbound_linux::work_area_at(x, y)
    }
}

#[cfg(test)]
mod tests {
    use crate::platform::fake::{self, OtherLike};
    use crate::platform::{Current, Placing};

    #[test]
    fn past_x11_the_compositor_places_the_picker() {
        if !linkunbound_linux::session::current().x11_only_features() {
            assert_eq!(Current.cursor(), None);
            assert_eq!(Current.work_area_at(10, 10), None);
        }
    }

    #[test]
    fn past_x11_even_a_point_off_every_screen_has_no_work_area() {
        if !linkunbound_linux::session::current().x11_only_features() {
            assert_eq!(Current.work_area_at(i32::MAX, i32::MIN), None);
            assert_eq!(Current.work_area_at(-1, -1), None);
        }
    }

    #[test]
    fn places_in_pixels_and_paints_its_own_shadow_like_its_double() {
        const { assert!(!<Current as Placing>::IN_POINTS) };
        const { assert!(!<Current as Placing>::SWALLOWS_THE_DRAG_RELEASE) };
        assert_eq!(
            <Current as Placing>::SWALLOWS_THE_DRAG_RELEASE,
            <fake::System<OtherLike> as Placing>::SWALLOWS_THE_DRAG_RELEASE
        );
        const { assert!(!<Current as Placing>::PLACES_AGAIN_AT_A_NEW_SCALE) };
        assert_eq!(
            <Current as Placing>::PLACES_AGAIN_AT_A_NEW_SCALE,
            <fake::System<OtherLike> as Placing>::PLACES_AGAIN_AT_A_NEW_SCALE
        );
        assert!((<Current as Placing>::HALO - 18.0).abs() < f32::EPSILON);
        assert_eq!(
            <Current as Placing>::IN_POINTS,
            <fake::System<OtherLike> as Placing>::IN_POINTS
        );
        assert!(
            (<Current as Placing>::HALO - <fake::System<OtherLike> as Placing>::HALO).abs()
                < f32::EPSILON
        );
    }
}
