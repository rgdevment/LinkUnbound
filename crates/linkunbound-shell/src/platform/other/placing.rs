use crate::platform::Placing;
use linkunbound_platform::System;

impl Placing for System {
    const IN_POINTS: bool = false;
    const SWALLOWS_THE_DRAG_RELEASE: bool = false;
    const PLACES_AGAIN_AT_A_NEW_SCALE: bool = false;
    const HALO: f32 = 18.0;

    fn cursor(&self) -> Option<(i32, i32)> {
        None
    }

    fn work_area_at(&self, _x: i32, _y: i32) -> Option<(i32, i32, i32, i32)> {
        None
    }
}
