use resvg::tiny_skia::{FilterQuality, Pixmap, PixmapPaint, Transform};
use resvg::usvg;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

const THEME_KEPT_FOR: Duration = Duration::from_secs(30);
static THEME: Mutex<Option<(Instant, String)>> = Mutex::new(None);

pub fn icon_for(app: &str, id: &str, dir: &Path, side: u32) -> Option<PathBuf> {
    let file = picture_of(app, side, &current_theme(), crate::launchers::icon_of)?;
    linkunbound_core::cached_icon(&file.to_string_lossy(), id, dir, side, drawn)
}

/// A name is looked up in the theme before it reaches the cache, so a new theme is a new picture.
/// A program shows the icon of the application installed to run it, or one that has its name.
pub(crate) fn picture_of(
    source: &str,
    side: u32,
    theme: &str,
    icon_of_program: impl FnOnce(&Path) -> Option<String>,
) -> Option<PathBuf> {
    let path = Path::new(source.trim());
    if path.is_absolute()
        && !is_drawable(path)
        && !has_extension(path, "xpm")
        && let Some(icon) = icon_of_program(path)
        && let Some(found) = picture_named(&icon, side, theme)
    {
        return Some(found);
    }
    picture_named(source, side, theme)
}

fn picture_named(source: &str, side: u32, theme: &str) -> Option<PathBuf> {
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

#[cfg(test)]
mod tests {
    use super::*;
    use resvg::tiny_skia::Color;

    const NO_SUCH_ICON: &str = "linkunbound-no-such-icon";
    const WIDE_SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="10"><rect width="20" height="10" fill="red"/></svg>"#;

    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("linkunbound-linux-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a scratch directory");
        dir
    }

    fn png(width: u32, height: u32) -> Vec<u8> {
        let mut pixmap = Pixmap::new(width, height).expect("a pixmap");
        pixmap.fill(Color::from_rgba8(255, 0, 0, 255));
        pixmap.encode_png().expect("an encoded png")
    }

    fn alpha_at(png: &[u8], x: u32, y: u32) -> u8 {
        Pixmap::decode_png(png)
            .expect("a decodable png")
            .pixel(x, y)
            .expect("a pixel")
            .alpha()
    }

    fn size_of(png: &[u8]) -> (u32, u32) {
        let pixmap = Pixmap::decode_png(png).expect("a decodable png");
        (pixmap.width(), pixmap.height())
    }

    fn never_asked(program: &Path) -> Option<String> {
        panic!("asked about {}", program.display());
    }

    #[test]
    fn a_program_shows_the_icon_of_its_application() {
        let dir = scratch("icons-of-program");
        let program = dir.join(NO_SUCH_ICON);
        let icon = dir.join("app.png");
        std::fs::write(&icon, png(4, 4)).expect("an icon");
        let found = picture_of(&program.to_string_lossy(), 32, "hicolor", |asked| {
            assert_eq!(asked, program);
            Some(icon.to_string_lossy().into_owned())
        });
        assert_eq!(found, Some(icon));
    }

    #[test]
    fn a_program_with_no_usable_icon_is_looked_up_as_before() {
        let dir = scratch("icons-of-program-none");
        let program = dir.join(NO_SUCH_ICON);
        let program = program.to_string_lossy();
        let gone = dir.join("gone.png").to_string_lossy().into_owned();
        for said in [None, Some(gone)] {
            assert_eq!(picture_of(&program, 32, "hicolor", |_| said.clone()), None);
        }
    }

    #[test]
    fn a_picture_chosen_by_the_person_never_asks_about_a_program() {
        let dir = scratch("icons-chosen");
        for name in ["mine.png", "mine.svg"] {
            let path = dir.join(name);
            std::fs::write(&path, png(4, 4)).expect("an icon");
            assert_eq!(
                picture_of(&path.to_string_lossy(), 32, "hicolor", never_asked),
                Some(path),
                "{name}"
            );
        }
    }

    #[test]
    fn a_name_or_an_xpm_never_asks_about_a_program() {
        let dir = scratch("icons-unasked");
        let xpm = dir.join(format!("{NO_SUCH_ICON}.xpm"));
        for source in [NO_SUCH_ICON.to_owned(), xpm.to_string_lossy().into_owned()] {
            assert_eq!(picture_of(&source, 32, "hicolor", never_asked), None);
        }
    }

    #[test]
    fn an_absolute_png_or_svg_that_exists_is_used_as_it_is() {
        let dir = scratch("icons-absolute");
        for (name, bytes) in [
            ("a.png", png(4, 4)),
            ("b.svg", WIDE_SVG.as_bytes().to_vec()),
            ("c.SVGZ", vec![0]),
        ] {
            let path = dir.join(name);
            std::fs::write(&path, bytes).expect("an icon");
            assert_eq!(
                picture_named(&path.to_string_lossy(), 32, "hicolor"),
                Some(path),
                "{name}"
            );
        }
    }

    #[test]
    fn an_absolute_image_that_does_not_exist_is_nothing() {
        let dir = scratch("icons-missing");
        let path = dir.join("gone.png");
        assert_eq!(picture_named(&path.to_string_lossy(), 32, "hicolor"), None);
    }

    #[test]
    fn the_source_is_trimmed_before_it_is_read() {
        let dir = scratch("icons-trimmed");
        let path = dir.join("a.png");
        std::fs::write(&path, png(4, 4)).expect("an icon");
        let padded = format!("  {}\n", path.display());
        assert_eq!(picture_named(&padded, 32, "hicolor"), Some(path));
    }

    #[test]
    fn an_absolute_path_that_is_not_an_image_is_looked_up_by_its_file_stem() {
        let dir = scratch("icons-stem");
        let path = dir.join(format!("{NO_SUCH_ICON}.xpm"));
        std::fs::write(&path, "/* XPM */").expect("an icon");
        assert_eq!(picture_named(&path.to_string_lossy(), 32, "hicolor"), None);
        let bare = dir.join(NO_SUCH_ICON);
        std::fs::write(&bare, "x").expect("an icon");
        assert_eq!(picture_named(&bare.to_string_lossy(), 32, "hicolor"), None);
    }

    #[test]
    fn empty_and_unusable_names_are_rejected() {
        for source in [
            "",
            "   ",
            "\n",
            "a/b",
            "sub/dir/name",
            ".hidden",
            ".hidden.png",
            "/",
        ] {
            assert_eq!(picture_named(source, 32, "hicolor"), None, "{source:?}");
        }
    }

    #[test]
    fn a_relative_name_with_an_extension_is_looked_up_without_it() {
        for source in [
            NO_SUCH_ICON.to_owned(),
            format!("{NO_SUCH_ICON}.png"),
            format!("{NO_SUCH_ICON}.svg"),
            format!("{NO_SUCH_ICON}.xpm"),
        ] {
            assert_eq!(picture_named(&source, 32, "hicolor"), None, "{source}");
        }
    }

    #[test]
    fn a_theme_that_does_not_exist_falls_back_to_hicolor() {
        let root = scratch("icons-hicolor");
        let theme = root.join("share/icons/hicolor");
        let apps = theme.join("32x32/apps");
        std::fs::create_dir_all(&apps).expect("a theme directory");
        std::fs::write(
            theme.join("index.theme"),
            "[Icon Theme]\nName=Hicolor\nDirectories=32x32/apps\n\n[32x32/apps]\nSize=32\nType=Fixed\n",
        )
        .expect("an index");
        let expected = apps.join(format!("{NO_SUCH_ICON}.png"));
        std::fs::write(&expected, png(32, 32)).expect("an icon");
        let home = root.join("home");
        let output = std::process::Command::new(std::env::current_exe().expect("the test binary"))
            .args([
                "--exact",
                "icons::tests::an_isolated_lookup_sees_only_the_fixture_theme",
                "--ignored",
                "--quiet",
            ])
            .env("XDG_DATA_DIRS", root.join("share"))
            .env("XDG_DATA_HOME", home.join(".local/share"))
            .env("HOME", &home)
            .env("LINKUNBOUND_ICONS_ISOLATED", &expected)
            .output()
            .expect("a child test process");
        let report = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(output.status.success(), "{report}");
        assert!(report.contains("1 passed"), "{report}");
    }

    #[test]
    #[ignore = "run in folders of its own by a_theme_that_does_not_exist_falls_back_to_hicolor"]
    fn an_isolated_lookup_sees_only_the_fixture_theme() {
        let Some(expected) = std::env::var_os("LINKUNBOUND_ICONS_ISOLATED") else {
            return;
        };
        assert_eq!(
            picture_named(NO_SUCH_ICON, 32, "linkunbound-no-such-theme"),
            Some(PathBuf::from(expected))
        );
        assert_eq!(
            picture_named(
                &format!("{NO_SUCH_ICON}-other"),
                32,
                "linkunbound-no-such-theme"
            ),
            None
        );
    }

    #[test]
    fn a_png_of_another_size_is_rescaled_and_centered_on_the_side() {
        let dir = scratch("icons-rescale");
        let path = dir.join("tall.png");
        std::fs::write(&path, png(10, 20)).expect("an icon");
        let drawn = drawn(&path, 32).expect("a drawn icon");
        assert_eq!(size_of(&drawn), (32, 32));
        assert_eq!(alpha_at(&drawn, 16, 16), 255);
        assert_eq!(alpha_at(&drawn, 2, 16), 0);
        assert_eq!(alpha_at(&drawn, 29, 16), 0);
    }

    #[test]
    fn a_small_png_grows_to_the_side() {
        let dir = scratch("icons-grow");
        let path = dir.join("small.png");
        std::fs::write(&path, png(2, 2)).expect("an icon");
        let drawn = drawn(&path, 24).expect("a drawn icon");
        assert_eq!(size_of(&drawn), (24, 24));
        assert_eq!(alpha_at(&drawn, 12, 12), 255);
    }

    #[test]
    fn a_png_that_already_has_the_side_comes_back_untouched() {
        let dir = scratch("icons-as-is");
        let path = dir.join("exact.png");
        let bytes = png(32, 32);
        std::fs::write(&path, &bytes).expect("an icon");
        assert_eq!(drawn(&path, 32), Some(bytes));
    }

    #[test]
    fn an_svg_is_rendered_to_the_side_and_centered() {
        let dir = scratch("icons-svg");
        let path = dir.join("wide.svg");
        std::fs::write(&path, WIDE_SVG).expect("an icon");
        let drawn = drawn(&path, 24).expect("a drawn icon");
        assert_eq!(size_of(&drawn), (24, 24));
        assert_eq!(alpha_at(&drawn, 12, 12), 255);
        assert_eq!(alpha_at(&drawn, 12, 2), 0);
        assert_eq!(alpha_at(&drawn, 12, 21), 0);
    }

    #[test]
    fn a_broken_missing_or_zero_sized_picture_draws_nothing() {
        let dir = scratch("icons-broken");
        let bad_png = dir.join("bad.png");
        let bad_svg = dir.join("bad.svg");
        let good = dir.join("good.png");
        std::fs::write(&bad_png, "not a png").expect("a file");
        std::fs::write(&bad_svg, "not an svg").expect("a file");
        std::fs::write(&good, png(4, 4)).expect("a file");
        assert_eq!(drawn(&bad_png, 32), None);
        assert_eq!(drawn(&bad_svg, 32), None);
        assert_eq!(drawn(&dir.join("gone.png"), 32), None);
        assert_eq!(drawn(&good, 0), None);
    }

    #[test]
    fn the_icon_for_a_path_is_cached_as_a_png_of_the_side() {
        let dir = scratch("icons-for");
        let source = dir.join("wide.svg");
        std::fs::write(&source, WIDE_SVG).expect("an icon");
        let cache = dir.join("cache");
        let made = icon_for(&source.to_string_lossy(), "wide", &cache, 40).expect("a cached icon");
        assert!(made.starts_with(&cache));
        assert_eq!(
            size_of(&std::fs::read(made).expect("the cached file")),
            (40, 40)
        );
        assert_eq!(icon_for(NO_SUCH_ICON, "none", &cache, 40), None);
    }

    #[test]
    fn the_kde_theme_is_the_theme_key_of_the_icons_section() {
        let text = "[General]\nColorScheme=Breeze\n\n[Icons]\nTheme=breeze-dark\n\n[KDE]\nWidgetStyle=Breeze\n";
        assert_eq!(kde_theme_in(text), Some("breeze-dark".to_owned()));
    }

    #[test]
    fn the_kde_theme_tolerates_spaces_around_the_key_and_value() {
        assert_eq!(
            kde_theme_in("  [Icons]  \n  Theme = Papirus  \n"),
            Some("Papirus".to_owned())
        );
    }

    #[test]
    fn a_theme_key_in_another_section_is_ignored() {
        assert_eq!(
            kde_theme_in("[General]\nTheme=wrong\n[Icons]\nSize=16\n"),
            None
        );
        assert_eq!(
            kde_theme_in("[Icons]\nSize=16\n[Other]\nTheme=wrong\n"),
            None
        );
    }

    #[test]
    fn the_kde_theme_is_nothing_when_missing_empty_or_a_path() {
        assert_eq!(kde_theme_in(""), None);
        assert_eq!(kde_theme_in("Theme=loose\n"), None);
        assert_eq!(kde_theme_in("[Icons]\nTheme=\n"), None);
        assert_eq!(kde_theme_in("[Icons]\nTheme=../escape\n"), None);
    }
}
