use linkunbound_shell::Palette;
use slint::Color;

/// The light sheet's darkest tone and the dark sheet's lightest: the ground closest to the accent.
const LIGHT_GROUND: [f32; 3] = rgb(0xF3, 0xF5, 0xF9);
const DARK_GROUND: [f32; 3] = rgb(0x28, 0x2B, 0x36);

pub const LEGIBLE: f32 = 4.5;

const STEPS: u8 = 20;

const DARK_INK: [f32; 3] = rgb(0x12, 0x14, 0x1B);

pub fn wear(palette: &Palette<'_>, accent: Option<[f32; 3]>) {
    palette.set_has_accent(accent.is_some());
    if let Some(accent) = accent {
        let (light, dark) = (on_light(accent), on_dark(accent));
        palette.set_accent_on_light(color(light));
        palette.set_accent_on_dark(color(dark));
        palette.set_ink_on_accent_light(color(ink_on(light)));
        palette.set_ink_on_accent_dark(color(ink_on(dark)));
    }
}

pub fn on_light(accent: [f32; 3]) -> [f32; 3] {
    legible(accent, [0.0; 3], LIGHT_GROUND)
}

pub fn on_dark(accent: [f32; 3]) -> [f32; 3] {
    legible(accent, [1.0; 3], DARK_GROUND)
}

pub fn ink_on(tone: [f32; 3]) -> [f32; 3] {
    if contrast([1.0; 3], tone) >= contrast(DARK_INK, tone) {
        [1.0; 3]
    } else {
        DARK_INK
    }
}

fn legible(accent: [f32; 3], away: [f32; 3], ground: [f32; 3]) -> [f32; 3] {
    (0..=STEPS)
        .map(|step| mix(accent, away, f32::from(step) / f32::from(STEPS)))
        .find(|tone| contrast(*tone, ground) >= LEGIBLE)
        .unwrap_or(away)
}

fn mix(from: [f32; 3], to: [f32; 3], share: f32) -> [f32; 3] {
    std::array::from_fn(|i| from[i] + (to[i] - from[i]) * share)
}

pub fn contrast(one: [f32; 3], other: [f32; 3]) -> f32 {
    let (one, other) = (luminance(one), luminance(other));
    (one.max(other) + 0.05) / (one.min(other) + 0.05)
}

fn luminance([red, green, blue]: [f32; 3]) -> f32 {
    let linear = |channel: f32| {
        if channel <= 0.040_45 {
            channel / 12.92
        } else {
            ((channel + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(red) + 0.7152 * linear(green) + 0.0722 * linear(blue)
}

const fn rgb(red: u8, green: u8, blue: u8) -> [f32; 3] {
    [
        red as f32 / 255.0,
        green as f32 / 255.0,
        blue as f32 / 255.0,
    ]
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn color(tone: [f32; 3]) -> Color {
    let byte = |channel: f32| (channel.clamp(0.0, 1.0) * 255.0).round() as u8;
    Color::from_rgb_u8(byte(tone[0]), byte(tone[1]), byte(tone[2]))
}

#[cfg(test)]
mod tests {
    use super::{
        DARK_GROUND, DARK_INK, LEGIBLE, LIGHT_GROUND, color, contrast, ink_on, on_dark, on_light,
    };
    use crate::look::dress_for;
    use linkunbound_shell::platform::fake::{OtherLike, System};
    use linkunbound_shell::{Palette, Picker};
    use slint::{Color, ComponentHandle};

    const ACCENTS: [[f32; 3]; 6] = [
        [1.0, 1.0, 0.0],
        [1.0, 1.0, 1.0],
        [0.0, 0.0, 0.0],
        [0.21, 0.52, 0.89],
        [0.5, 0.5, 0.5],
        [0.9, 0.9, 0.2],
    ];

    fn picker() -> Picker {
        i_slint_backend_testing::init_no_event_loop();
        Picker::new().expect("a window")
    }

    fn bare() -> System<OtherLike> {
        System::<OtherLike>::new().with_accent(None)
    }

    fn blue() -> System<OtherLike> {
        System::<OtherLike>::new().with_accent(Some([0.21, 0.52, 0.89]))
    }

    #[test]
    fn the_accent_on_the_light_sheet_always_reads() {
        for accent in ACCENTS {
            assert!(
                contrast(on_light(accent), LIGHT_GROUND) >= LEGIBLE,
                "{accent:?}"
            );
        }
    }

    #[test]
    fn the_accent_on_the_dark_sheet_always_reads() {
        for accent in ACCENTS {
            assert!(
                contrast(on_dark(accent), DARK_GROUND) >= LEGIBLE,
                "{accent:?}"
            );
        }
    }

    #[test]
    fn an_accent_that_already_reads_is_left_unchanged() {
        let deep = [0.0, 0.0, 0.5];
        assert!(contrast(deep, LIGHT_GROUND) >= LEGIBLE);
        assert_eq!(on_light(deep), deep);
        let pale = [0.8, 0.9, 1.0];
        assert!(contrast(pale, DARK_GROUND) >= LEGIBLE);
        assert_eq!(on_dark(pale), pale);
    }

    #[test]
    fn an_accent_that_does_not_read_moves_away_from_the_ground() {
        let yellow = [1.0, 1.0, 0.0];
        assert!(contrast(yellow, LIGHT_GROUND) < LEGIBLE);
        assert_ne!(on_light(yellow), yellow);
        let navy = [0.0, 0.0, 0.3];
        assert!(contrast(navy, DARK_GROUND) < LEGIBLE);
        assert_ne!(on_dark(navy), navy);
    }

    #[test]
    fn without_an_accent_the_brand_keeps_its_own_blue() {
        let picker = picker();
        let palette = picker.global::<Palette>();
        dress_for(&picker, &bare(), false);
        palette.set_light(true);
        assert_eq!(
            palette.get_brand().color(),
            Color::from_rgb_u8(0x3E, 0x6B, 0xE0)
        );
        assert_eq!(
            palette.get_brand_soft().color(),
            Color::from_argb_u8(0x1f, 0x3E, 0x6B, 0xE0)
        );
        palette.set_light(false);
        assert_eq!(
            palette.get_brand().color(),
            Color::from_rgb_u8(0x7F, 0xA2, 0xFF)
        );
        assert_eq!(
            palette.get_brand_soft().color(),
            Color::from_argb_u8(0x24, 0x7F, 0xA2, 0xFF)
        );
    }

    #[test]
    fn with_an_accent_the_brand_follows_it_on_both_sheets() {
        let picker = picker();
        let palette = picker.global::<Palette>();
        let accent = [0.21, 0.52, 0.89];
        dress_for(&picker, &blue(), false);
        palette.set_light(true);
        let light = color(on_light(accent));
        assert_eq!(palette.get_brand().color(), light);
        assert_eq!(
            palette.get_brand_soft().color(),
            light.with_alpha(31.0 / 255.0)
        );
        assert_ne!(
            palette.get_brand().color(),
            Color::from_rgb_u8(0x3E, 0x6B, 0xE0)
        );
        palette.set_light(false);
        let dark = color(on_dark(accent));
        assert_eq!(palette.get_brand().color(), dark);
        assert_eq!(
            palette.get_brand_soft().color(),
            dark.with_alpha(36.0 / 255.0)
        );
        assert_ne!(
            palette.get_brand().color(),
            Color::from_rgb_u8(0x7F, 0xA2, 0xFF)
        );
    }

    #[test]
    fn losing_the_accent_brings_the_brand_back() {
        let picker = picker();
        let palette = picker.global::<Palette>();
        palette.set_light(true);
        dress_for(&picker, &blue(), false);
        assert_ne!(
            palette.get_brand().color(),
            Color::from_rgb_u8(0x3E, 0x6B, 0xE0)
        );
        dress_for(&picker, &bare(), false);
        assert_eq!(
            palette.get_brand().color(),
            Color::from_rgb_u8(0x3E, 0x6B, 0xE0)
        );
        assert_eq!(
            palette.get_brand_soft().color(),
            Color::from_argb_u8(0x1f, 0x3E, 0x6B, 0xE0)
        );
    }

    #[test]
    fn high_contrast_ignores_the_accent() {
        let picker = picker();
        let palette = picker.global::<Palette>();
        dress_for(&picker, &blue(), false);
        palette.set_contrast(true);
        palette.set_light(true);
        assert_eq!(
            palette.get_brand().color(),
            Color::from_rgb_u8(0x3E, 0x6B, 0xE0)
        );
        palette.set_light(false);
        assert_eq!(
            palette.get_brand().color(),
            Color::from_rgb_u8(0x7F, 0xA2, 0xFF)
        );
    }

    #[test]
    fn a_lit_key_takes_whichever_ink_reads_on_the_accent() {
        assert_eq!(ink_on(on_dark([1.0, 1.0, 0.0])), DARK_INK);
        assert_eq!(ink_on(on_light([0.21, 0.52, 0.89])), [1.0; 3]);
    }

    #[test]
    fn a_lit_key_stays_white_without_an_accent_and_turns_dark_on_a_pale_one() {
        let picker = picker();
        let palette = picker.global::<Palette>();
        palette.set_light(false);
        dress_for(&picker, &bare(), false);
        assert_eq!(
            palette.get_brand_ink().color(),
            Color::from_rgb_u8(0xFF, 0xFF, 0xFF)
        );
        dress_for(
            &picker,
            &System::<OtherLike>::new().with_accent(Some([1.0, 1.0, 0.0])),
            false,
        );
        assert_eq!(palette.get_brand_ink().color(), color(DARK_INK));
    }
}
