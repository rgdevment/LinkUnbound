//! Slint reads the portal's Settings on its own connection: if the two differ, the picker follows this one.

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
        look.scheme = Some(ColorScheme::NoPreference);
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

    #[test]
    fn asking_never_hangs_whether_or_not_a_portal_is_there() {
        let _ = windows_are_light();
        let _ = reduces_transparency();
        let _ = accent();
    }
}
