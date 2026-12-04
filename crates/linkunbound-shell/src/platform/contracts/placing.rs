pub trait Placing {
    const IN_POINTS: bool;
    const HALO: f32;

    fn cursor(&self) -> Option<(i32, i32)>;

    /// `(x, y, width, height)` of the screen under the point.
    fn work_area_at(&self, x: i32, y: i32) -> Option<(i32, i32, i32, i32)>;
}
