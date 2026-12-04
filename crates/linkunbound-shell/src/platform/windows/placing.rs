use crate::platform::Placing;
use linkunbound_platform::System;

impl Placing for System {
    const IN_POINTS: bool = false;
    const HALO: f32 = 18.0;

    fn cursor(&self) -> Option<(i32, i32)> {
        linkunbound_win::cursor()
    }

    fn work_area_at(&self, x: i32, y: i32) -> Option<(i32, i32, i32, i32)> {
        linkunbound_win::work_area_at(x, y)
    }
}
