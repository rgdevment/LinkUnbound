use resvg::tiny_skia::{FilterQuality, Pixmap, PixmapPaint, Transform};
use resvg::usvg;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

const THEME_KEPT_FOR: Duration = Duration::from_secs(30);
static THEME: Mutex<Option<(Instant, String)>> = Mutex::new(None);

pub fn icon_for(app: &str, id: &str, dir: &Path, side: u32) -> Option<PathBuf> {
    let file = picture_of(app, side, &current_theme())?;
    linkunbound_core::cached_icon(&file.to_string_lossy(), id, dir, side, drawn)
}

/// A name is looked up in the theme before it reaches the cache, so a new theme is a new picture.
pub(crate) fn picture_of(source: &str, side: u32, theme: &str) -> Option<PathBuf> {
    let source = source.trim();
    if source.is_empty() {
        return None;
    }
    let path = Path::new(source);
    if path.is_absolute() {
        if is_drawable(path) {
            return path.is_file().then(|| path.to_path_buf());
        }
        let stem = path.file_stem()?.to_str()?;
        return looked_up(stem, side, theme);
    }
    let name = if is_drawable(path) || has_extension(path, "xpm") {
        path.file_stem()?.to_str()?
    } else {
        source
    };
    looked_up(name, side, theme)
}

fn looked_up(name: &str, side: u32, theme: &str) -> Option<PathBuf> {
    if name.is_empty() || name.contains('/') || name.starts_with('.') {
        return None;
    }
    let size = u16::try_from(side).unwrap_or(u16::MAX);
    freedesktop_icons::lookup(name)
        .with_size(size)
        .with_scale(1)
        .with_theme(theme)
        .find()
        .filter(|found| found.is_absolute() && is_drawable(found))
}

fn has_extension(path: &Path, wanted: &str) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case(wanted))
}

fn is_drawable(path: &Path) -> bool {
    ["png", "svg", "svgz"]
        .iter()
        .any(|ext| has_extension(path, ext))
}

pub(crate) fn drawn(path: &Path, side: u32) -> Option<Vec<u8>> {
    let data = std::fs::read(path).ok()?;
    let mut canvas = Pixmap::new(side, side)?;
    let side = side as f32;
    if has_extension(path, "png") {
        let picture = Pixmap::decode_png(&data).ok()?;
        let (width, height) = (picture.width() as f32, picture.height() as f32);
        if picture.width() == canvas.width() && picture.height() == canvas.height() {
            return Some(data);
        }
        let scale = side / width.max(height);
        let paint = PixmapPaint {
            quality: FilterQuality::Bicubic,
            ..PixmapPaint::default()
        };
        let placed = Transform::from_scale(scale, scale)
            .post_translate((side - width * scale) / 2.0, (side - height * scale) / 2.0);
        canvas.draw_pixmap(0, 0, picture.as_ref(), &paint, placed, None);
    } else {
        let tree = usvg::Tree::from_data(&data, &usvg::Options::default()).ok()?;
        let size = tree.size();
        let scale = side / size.width().max(size.height());
        let placed = Transform::from_scale(scale, scale).post_translate(
            (side - size.width() * scale) / 2.0,
            (side - size.height() * scale) / 2.0,
        );
        resvg::render(&tree, placed, &mut canvas.as_mut());
    }
    canvas.encode_png().ok()
}

fn current_theme() -> String {
    let Ok(mut kept) = THEME.lock() else {
        return theme_from_desktop();
    };
    if let Some((asked, theme)) = kept.as_ref()
        && asked.elapsed() < THEME_KEPT_FOR
    {
        return theme.clone();
    }
    let theme = theme_from_desktop();
    *kept = Some((Instant::now(), theme.clone()));
    theme
}

fn theme_from_desktop() -> String {
    let desktop = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
    if desktop.split(':').any(|d| d.eq_ignore_ascii_case("KDE")) {
        return kde_theme().unwrap_or_else(|| "breeze".to_owned());
    }
    gnome_theme().unwrap_or_else(|| "hicolor".to_owned())
}

fn gnome_theme() -> Option<String> {
    let asked = std::process::Command::new("gsettings")
        .args(["get", "org.gnome.desktop.interface", "icon-theme"])
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .output()
        .ok()
        .filter(|out| out.status.success())?;
    theme_named(
        String::from_utf8_lossy(&asked.stdout)
            .trim()
            .trim_matches('\''),
    )
}

fn kde_theme() -> Option<String> {
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
    kde_theme_in(&std::fs::read_to_string(config.join("kdeglobals")).ok()?)
}

pub(crate) fn kde_theme_in(kdeglobals: &str) -> Option<String> {
    let mut in_icons = false;
    for line in kdeglobals.lines().map(str::trim) {
        if line.starts_with('[') {
            in_icons = line == "[Icons]";
        } else if in_icons
            && let Some((key, value)) = line.split_once('=')
            && key.trim() == "Theme"
        {
            return theme_named(value.trim());
        }
    }
    None
}

fn theme_named(name: &str) -> Option<String> {
    (!name.is_empty() && !name.contains('/')).then(|| name.to_owned())
}
