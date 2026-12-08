//! Slint reads the Settings portal on a connection of its own: when the two differ, the picker
//! follows this one.

use std::sync::{Condvar, Mutex, MutexGuard, OnceLock};
use std::time::Duration;

use ashpd::desktop::settings::{
    ACCENT_COLOR_SCHEME_KEY, APPEARANCE_NAMESPACE, COLOR_SCHEME_KEY, CONTRAST_KEY, ColorScheme,
    Contrast, Settings,
};
use ashpd::zbus::wire::OwnedVariant;
use futures_util::StreamExt;

const FIRST_ANSWER_WAIT: Duration = Duration::from_millis(300);
const ASKING_GIVES_UP_AFTER: Duration = Duration::from_secs(5);

pub fn windows_are_light() -> bool {
    settled()
        .scheme
        .is_some_and(|scheme| is_light(scheme, kde_window_is_light))
}

/// Whether the desktop asks for dark windows; `None` while the portal has said nothing.
pub fn prefers_dark() -> Option<bool> {
    dark_in(settled().scheme, kde_window_is_light)
}

fn dark_in(scheme: Option<ColorScheme>, kde_says: impl FnOnce() -> Option<bool>) -> Option<bool> {
    scheme.map(|scheme| !is_light(scheme, kde_says))
}

pub fn reduces_transparency() -> bool {
    settled().high_contrast
}

pub fn accent() -> Option<[f32; 3]> {
    settled().accent
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Look {
    scheme: Option<ColorScheme>,
    high_contrast: bool,
    accent: Option<[f32; 3]>,
}

struct Cell {
    look: Mutex<Look>,
    heard: Mutex<bool>,
    answered: Condvar,
}

static CELL: Cell = Cell {
    look: Mutex::new(Look {
        scheme: None,
        high_contrast: false,
        accent: None,
    }),
    heard: Mutex::new(false),
    answered: Condvar::new(),
};

fn settled() -> Look {
    static STARTED: OnceLock<()> = OnceLock::new();
    STARTED.get_or_init(|| {
        if crate::portal::run(listen) {
            let heard = lock(&CELL.heard);
            let _ = CELL
                .answered
                .wait_timeout_while(heard, FIRST_ANSWER_WAIT, |heard| !*heard);
        }
    });
    *lock(&CELL.look)
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn heard() {
    *lock(&CELL.heard) = true;
    CELL.answered.notify_all();
}

async fn listen() {
    let Some(settings) = within(async { Settings::new().await.ok() }).await else {
        heard();
        return;
    };
    let ready = within(async {
        let changes = settings.receive_setting_changed().await.ok()?;
        let all = settings.read_all(&[APPEARANCE_NAMESPACE]).await.ok()?;
        Some((changes, all))
    })
    .await;
    let Some((mut changes, mut all)) = ready else {
        heard();
        return;
    };
    {
        let mut look = lock(&CELL.look);
        for (key, value) in all.remove(APPEARANCE_NAMESPACE).unwrap_or_default() {
            apply(&mut look, &key, value);
        }
    }
    heard();
    while let Some(setting) = changes.next().await {
        if setting.namespace() != APPEARANCE_NAMESPACE {
            continue;
        }
        if let Ok(value) = setting.value().try_clone() {
            apply(&mut lock(&CELL.look), setting.key(), value);
        }
    }
}

async fn within<T>(asking: impl Future<Output = Option<T>>) -> Option<T> {
    tokio::time::timeout(ASKING_GIVES_UP_AFTER, asking)
        .await
        .ok()
        .flatten()
}

fn apply(look: &mut Look, key: &str, value: OwnedVariant) {
    match key {
        COLOR_SCHEME_KEY => {
            if let Ok(scheme) = ColorScheme::try_from(value) {
                look.scheme = Some(scheme);
            }
        }
        CONTRAST_KEY => {
            if let Ok(contrast) = Contrast::try_from(value) {
                look.high_contrast = contrast == Contrast::High;
            }
        }
        ACCENT_COLOR_SCHEME_KEY => {
            if let Ok(rgb) = <(f64, f64, f64)>::try_from(value) {
                look.accent = accent_from(rgb);
            }
        }
        _ => {}
    }
}

/// The spec marks an unset accent with values outside `0.0..=1.0`.
#[allow(clippy::cast_possible_truncation)]
fn accent_from((red, green, blue): (f64, f64, f64)) -> Option<[f32; 3]> {
    [red, green, blue]
        .iter()
        .all(|channel| (0.0..=1.0).contains(channel))
        .then_some([red as f32, green as f32, blue as f32])
}

fn is_light(scheme: ColorScheme, kde_says: impl FnOnce() -> Option<bool>) -> bool {
    match scheme {
        ColorScheme::PreferDark => false,
        ColorScheme::PreferLight => true,
        ColorScheme::NoPreference => kde_says().unwrap_or(true),
    }
}

fn kde_window_is_light() -> Option<bool> {
    let desktop = std::env::var("XDG_CURRENT_DESKTOP").ok()?;
    if !desktop
        .split(':')
        .any(|name| name.eq_ignore_ascii_case("KDE"))
    {
        return None;
    }
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|dir| !dir.is_empty())
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::home_dir().map(|home| home.join(".config")))?;
    let globals = std::fs::read_to_string(config.join("kdeglobals")).ok()?;
    window_background_is_light(&globals)
}

fn window_background_is_light(kdeglobals: &str) -> Option<bool> {
    let mut in_window = false;
    for line in kdeglobals.lines().map(str::trim) {
        if line.starts_with('[') {
            in_window = line == "[Colors:Window]";
            continue;
        }
        let Some(value) = in_window
            .then(|| line.strip_prefix("BackgroundNormal"))
            .flatten()
            .and_then(|rest| rest.trim_start().strip_prefix('='))
        else {
            continue;
        };
        let channels: Vec<f64> = value
            .split(',')
            .map(|channel| channel.trim().parse::<u8>().map(f64::from))
            .collect::<Result<_, _>>()
            .ok()?;
        let [red, green, blue] = channels[..] else {
            return None;
        };
        return Some(0.2126 * red + 0.7152 * green + 0.0722 * blue > 127.5);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use ashpd::zbus::Variant;

    fn variant(value: impl Into<Variant<'static>>) -> OwnedVariant {
        OwnedVariant::try_from(value.into()).unwrap()
    }

    fn applied(key: &str, value: OwnedVariant) -> Look {
        let mut look = Look::default();
        apply(&mut look, key, value);
        look
    }

    #[test]
    fn asking_never_hangs_whether_or_not_a_portal_is_there() {
        let _ = windows_are_light();
        let _ = prefers_dark();
        let _ = reduces_transparency();
        let _ = accent();
    }

    #[test]
    fn a_color_scheme_of_zero_one_and_two_is_no_preference_dark_and_light() {
        for (raw, scheme) in [
            (0u32, ColorScheme::NoPreference),
            (1, ColorScheme::PreferDark),
            (2, ColorScheme::PreferLight),
        ] {
            assert_eq!(applied(COLOR_SCHEME_KEY, variant(raw)).scheme, Some(scheme));
        }
    }

    #[test]
    fn a_contrast_of_one_is_high_and_zero_is_not() {
        assert!(applied(CONTRAST_KEY, variant(1u32)).high_contrast);
        assert!(!applied(CONTRAST_KEY, variant(0u32)).high_contrast);
    }

    #[test]
    fn a_contrast_back_to_zero_clears_high_contrast() {
        let mut look = Look {
            high_contrast: true,
            ..Look::default()
        };
        apply(&mut look, CONTRAST_KEY, variant(0u32));
        assert!(!look.high_contrast);
    }

    #[test]
    fn an_accent_in_range_is_stored_as_f32() {
        let look = applied(ACCENT_COLOR_SCHEME_KEY, variant((0.25f64, 0.5f64, 1.0f64)));
        assert_eq!(look.accent, Some([0.25, 0.5, 1.0]));
    }

    #[test]
    fn an_accent_out_of_range_is_none_and_clears_the_previous_one() {
        let mut look = Look {
            accent: Some([0.1, 0.2, 0.3]),
            ..Look::default()
        };
        apply(
            &mut look,
            ACCENT_COLOR_SCHEME_KEY,
            variant((-1.0f64, -1.0f64, -1.0f64)),
        );
        assert_eq!(look.accent, None);
    }

    #[test]
    fn an_unknown_key_leaves_the_look_unchanged() {
        assert_eq!(applied("something-else", variant(1u32)), Look::default());
    }

    #[test]
    fn a_value_of_the_wrong_type_leaves_the_look_unchanged() {
        for key in [COLOR_SCHEME_KEY, CONTRAST_KEY, ACCENT_COLOR_SCHEME_KEY] {
            assert_eq!(applied(key, variant("text")), Look::default());
        }
    }

    #[test]
    fn an_accent_accepts_zero_and_one_and_rejects_a_hair_above() {
        assert_eq!(accent_from((0.0, 0.0, 0.0)), Some([0.0, 0.0, 0.0]));
        assert_eq!(accent_from((1.0, 1.0, 1.0)), Some([1.0, 1.0, 1.0]));
        assert_eq!(accent_from((1.01, 0.0, 0.0)), None);
        assert_eq!(accent_from((0.0, 0.0, 1.01)), None);
        assert_eq!(accent_from((0.0, -0.01, 0.0)), None);
    }

    #[test]
    fn a_dark_or_light_preference_decides_without_asking_kde() {
        assert!(!is_light(ColorScheme::PreferDark, || panic!("asked")));
        assert!(is_light(ColorScheme::PreferLight, || panic!("asked")));
    }

    #[test]
    fn no_preference_follows_what_kde_says() {
        assert!(is_light(ColorScheme::NoPreference, || Some(true)));
        assert!(!is_light(ColorScheme::NoPreference, || Some(false)));
    }

    #[test]
    fn dark_is_the_scheme_asked_for_and_nothing_heard_says_nothing() {
        assert_eq!(dark_in(Some(ColorScheme::PreferDark), || None), Some(true));
        assert_eq!(
            dark_in(Some(ColorScheme::PreferLight), || None),
            Some(false)
        );
        assert_eq!(
            dark_in(Some(ColorScheme::NoPreference), || Some(false)),
            Some(true)
        );
        assert_eq!(dark_in(None, || panic!("asked")), None);
    }

    #[test]
    fn no_preference_without_an_answer_from_kde_is_light() {
        assert!(is_light(ColorScheme::NoPreference, || None));
    }

    #[test]
    fn a_light_kde_window_background_is_light() {
        let text = "[Colors:Window]
BackgroundNormal=239,240,241
";
        assert_eq!(window_background_is_light(text), Some(true));
    }

    #[test]
    fn a_dark_kde_window_background_is_not_light() {
        let text = "[General]
Name=Breeze
[Colors:Window]
BackgroundNormal=49,54,59
";
        assert_eq!(window_background_is_light(text), Some(false));
    }

    #[test]
    fn a_background_under_another_section_is_ignored() {
        let text = "[Colors:View]
BackgroundNormal=239,240,241
[Colors:Window]
ForegroundNormal=0,0,0
";
        assert_eq!(window_background_is_light(text), None);
    }

    #[test]
    fn malformed_kde_channels_give_no_answer() {
        for value in ["239,240", "300,0,0", "a,b,c", "1,2,3,4", ""] {
            let text = format!(
                "[Colors:Window]
BackgroundNormal={value}
"
            );
            assert_eq!(window_background_is_light(&text), None, "{value}");
        }
    }

    #[test]
    fn spaces_around_the_equals_sign_and_channels_are_accepted() {
        let text = "[Colors:Window]
  BackgroundNormal = 239, 240 ,241 
";
        assert_eq!(window_background_is_light(text), Some(true));
    }
}
