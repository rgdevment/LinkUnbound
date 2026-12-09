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

    /// The corners the system draws its own windows and controls with.
    fn shape(&self) -> Shape;

    /// Whether the system asks every window for more contrast; the person can ask for it too.
    fn asks_for_contrast(&self) -> bool {
        false
    }
}

/// The corners of the sheet, a card, a control and a key, in logical pixels: the redesign's
/// `r-win`, `r-card`, `r-ctl` and `r-key`, the same numbers settings wears on each system.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shape {
    pub win: f32,
    pub card: f32,
    pub ctl: f32,
    pub key: f32,
}

impl Shape {
    pub const WINDOWS: Self = Self {
        win: 8.0,
        card: 8.0,
        ctl: 5.0,
        key: 4.0,
    };
    pub const MACOS: Self = Self {
        win: 22.0,
        card: 13.0,
        ctl: 9.0,
        key: 6.0,
    };
    pub const GNOME: Self = Self {
        win: 15.0,
        card: 12.0,
        ctl: 9.0,
        key: 6.0,
    };
    pub const KDE: Self = Self {
        win: 6.0,
        card: 5.0,
        ctl: 4.0,
        key: 3.0,
    };

    /// KDE squares its corners where GNOME rounds them; any other desktop takes GNOME's.
    /// `desktops` is `XDG_CURRENT_DESKTOP`, names joined by colons.
    #[must_use]
    pub fn of_desktop(desktops: &str) -> Self {
        if desktops
            .split(':')
            .any(|name| name.trim().eq_ignore_ascii_case("KDE"))
        {
            Self::KDE
        } else {
            Self::GNOME
        }
    }

    /// The desktop this session runs in, as its environment names it.
    #[must_use]
    pub fn of_this_desktop() -> Self {
        Self::of_desktop(&std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default())
    }
}

#[cfg(test)]
mod tests {
    use super::Shape;

    #[test]
    fn kde_is_told_apart_by_any_of_its_desktop_names() {
        for kde in ["KDE", "kde", "KDE:Plasma", "ubuntu:KDE", " KDE "] {
            assert_eq!(Shape::of_desktop(kde), Shape::KDE, "{kde}");
        }
        for other in ["GNOME", "ubuntu:GNOME", "X-Cinnamon", "XFCE", "", "KDEnot"] {
            assert_eq!(Shape::of_desktop(other), Shape::GNOME, "{other}");
        }
    }

    /// The numbers of the design, the same ones settings wears.
    #[test]
    fn each_system_has_the_corners_of_the_design() {
        let corners = |shape: Shape| (shape.win, shape.card, shape.ctl, shape.key);
        assert_eq!(corners(Shape::WINDOWS), (8.0, 8.0, 5.0, 4.0));
        assert_eq!(corners(Shape::MACOS), (22.0, 13.0, 9.0, 6.0));
        assert_eq!(corners(Shape::GNOME), (15.0, 12.0, 9.0, 6.0));
        assert_eq!(corners(Shape::KDE), (6.0, 5.0, 4.0, 3.0));
    }

    /// From the sheet down, no corner is rounder than the one it sits in.
    #[test]
    fn every_corner_nests_inside_the_one_around_it() {
        for shape in [Shape::WINDOWS, Shape::MACOS, Shape::GNOME, Shape::KDE] {
            assert!(shape.win >= shape.card, "{shape:?}");
            assert!(shape.card >= shape.ctl, "{shape:?}");
            assert!(shape.ctl >= shape.key, "{shape:?}");
        }
    }
}
