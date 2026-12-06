/// What the system looks like; changing a window is `Dressing`.
pub trait Appearance {
    fn light_windows(&self) -> bool;

    /// Every Unix blends every window; only Windows can be set not to.
    fn blends(&self) -> bool {
        true
    }

    fn see_through(&self) -> bool;

    /// How much of the picker's tone is laid over the material: Acrylic comes milky, Liquid
    /// Glass and menu vibrancy let far more of the desktop through.
    fn tint(&self) -> f32;

    /// Each channel in `0.0..=1.0`; `None` keeps the picker's own blue.
    fn accent(&self) -> Option<[f32; 3]>;
}
