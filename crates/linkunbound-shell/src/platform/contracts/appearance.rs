/// What the system looks like; changing a window is `Dressing`.
pub trait Appearance {
    fn light_windows(&self) -> bool;

    fn blends(&self) -> bool;

    fn see_through(&self) -> bool;

    fn tint(&self) -> f32;
}
