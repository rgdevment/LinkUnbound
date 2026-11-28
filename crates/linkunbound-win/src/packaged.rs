//! A packaged app's picture is a PNG in its package, not an icon in its program: the program of a
//! Store app often carries a placeholder, and the shell has no file to read for an app with none.
//! Both ways in end here: the `@{Package?ms-resource://…/Files/…}` that «Open with» names, and a
//! program under `WindowsApps`, whose manifest names the logo.

use std::fs;
use std::path::{Path, PathBuf};

const WINDOWS_APPS: &str = r"\windowsapps\";

/// The folders a package can be installed in, by its full name.
fn package_roots(full_name: &str) -> Vec<PathBuf> {
    let mut roots = Vec::new();
    for var in ["ProgramW6432", "ProgramFiles"] {
        if let Ok(base) = std::env::var(var) {
            roots.push(Path::new(&base).join("WindowsApps").join(full_name));
        }
    }
    if let Ok(windows) = std::env::var("SystemRoot") {
        roots.push(Path::new(&windows).join("SystemApps").join(full_name));
    }
    roots
}

/// `@{Package?ms-resource://Map/Files/Assets/Logo.png}` split into the package's full name and
/// the asset's path inside it.
fn reference_parts(reference: &str) -> Option<(&str, &str)> {
    let inner = reference.strip_prefix("@{")?.strip_suffix('}')?;
    let (package, resource) = inner.split_once('?')?;
    let (_, asset) = resource.split_once("/Files/")?;
    (!package.is_empty() && !asset.is_empty() && !package.contains(['\\', '/']))
        .then_some((package, asset))
}

/// The value of one attribute inside one tag of the manifest, read without an XML parser: the
/// manifest is the package's own and only a name and a path are wanted from it.
fn attribute<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let at = tag.find(&format!(" {name}=\""))? + name.len() + 3;
    let rest = &tag[at..];
    Some(&rest[..rest.find('"')?])
}

/// The logo the manifest gives the application that runs this program, or its first one.
fn manifest_logo(manifest: &str, program: &str) -> Option<String> {
    let applications: Vec<&str> = manifest
        .split("<Application ")
        .skip(1)
        .map(|part| part.split("</Application>").next().unwrap_or(part))
        .collect();
    let runs = |app: &&&str| {
        let head = app.split('>').next().unwrap_or_default();
        attribute(head, "Executable")
            .is_some_and(|exe| exe.replace('/', "\\").eq_ignore_ascii_case(program))
    };
    let chosen = applications
        .iter()
        .find(runs)
        .or_else(|| applications.first())?;
    let visuals = chosen.split_once("VisualElements")?.1;
    attribute(visuals, "Square44x44Logo").map(str::to_owned)
}

/// The side a qualified asset is drawn at: `targetsize-48` says it, `scale-200` doubles 44.
fn drawn_side(qualifiers: &str) -> u32 {
    let number = |key: &str| {
        qualifiers
            .split(['_', '.'])
            .find_map(|part| part.strip_prefix(key).and_then(|n| n.parse::<u32>().ok()))
    };
    number("targetsize-").unwrap_or_else(|| number("scale-").map_or(44, |scale| 44 * scale / 100))
}

/// Of the asset's variants beside it, the one that reads on any background (unplated, not high
/// contrast) and is the smallest at least the side asked for, or failing that the largest.
fn best_variant(asset: &Path, side: u32) -> Option<PathBuf> {
    let dir = asset.parent()?;
    let stem = asset.file_stem()?.to_str()?.to_ascii_lowercase();
    let mut found: Vec<(bool, u32, PathBuf)> = fs::read_dir(dir)
        .ok()?
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let name = entry.file_name().to_str()?.to_ascii_lowercase();
            let middle = name.strip_prefix(&stem)?.strip_suffix(".png")?;
            if !(middle.is_empty() || middle.starts_with('.'))
                || middle.contains("contrast-")
                || middle.contains("lightunplated")
            {
                return None;
            }
            Some((
                middle.contains("unplated"),
                drawn_side(middle),
                entry.path(),
            ))
        })
        .collect();
    found.sort_by_key(|(unplated, drawn, _)| {
        (
            !*unplated,
            *drawn < side,
            if *drawn < side {
                u32::MAX - drawn
            } else {
                *drawn
            },
        )
    });
    found.into_iter().next().map(|(_, _, path)| path)
}

/// The picture a reference `@{…}` names, as a PNG on disk.
fn from_reference(reference: &str, side: u32) -> Option<PathBuf> {
    let (package, asset) = reference_parts(reference)?;
    let relative: PathBuf = asset.split('/').collect();
    package_roots(package)
        .into_iter()
        .find_map(|root| best_variant(&root.join(&relative), side))
}

/// The logo of the package a program under `WindowsApps` belongs to.
fn from_program(program: &str, side: u32) -> Option<PathBuf> {
    let lower = program.to_ascii_lowercase();
    let at = lower.find(WINDOWS_APPS)? + WINDOWS_APPS.len();
    let (package, inside) = program[at..].split_once('\\')?;
    let root = Path::new(&program[..at]).join(package);
    let manifest = fs::read_to_string(root.join("AppxManifest.xml")).ok()?;
    let logo = manifest_logo(&manifest, inside)?;
    best_variant(&root.join(logo.replace('/', "\\")), side)
}

/// A PNG for this source, when it is a packaged app's: `None` sends the caller to the shell.
#[must_use]
pub fn logo(source: &str, side: u32) -> Option<PathBuf> {
    if source.starts_with("@{") {
        from_reference(source, side)
    } else {
        from_program(source, side)
    }
}

#[cfg(test)]
mod tests {
    use super::{best_variant, drawn_side, manifest_logo, reference_parts};

    #[test]
    fn a_reference_names_its_package_and_the_asset_inside() {
        assert_eq!(
            reference_parts(
                "@{Microsoft.Windows.Photos_1.0_x64__8wekyb3d8bbwe?ms-resource://Microsoft.Windows.Photos/Files/Assets/Retail/PhotosAppList.png}"
            ),
            Some((
                "Microsoft.Windows.Photos_1.0_x64__8wekyb3d8bbwe",
                "Assets/Retail/PhotosAppList.png"
            ))
        );
        assert_eq!(reference_parts(r"C:\Program Files\App\app.exe"), None);
        assert_eq!(
            reference_parts("@{..\\x?ms-resource://a/Files/b.png}"),
            None
        );
    }

    #[test]
    fn the_manifest_gives_the_logo_of_the_application_that_runs_the_program() {
        let manifest = r#"<Package><Applications>
            <Application Id="Other" Executable="tools\other.exe"><uap:VisualElements Square44x44Logo="other\small.png" /></Application>
            <Application Id="App" Executable="App/Arc.exe" EntryPoint="x"><uap:VisualElements DisplayName="Arc" Square44x44Logo="assets\AppList.png" /></Application>
        </Applications></Package>"#;
        assert_eq!(
            manifest_logo(manifest, r"App\Arc.exe").as_deref(),
            Some(r"assets\AppList.png")
        );
        assert_eq!(
            manifest_logo(manifest, "missing.exe").as_deref(),
            Some(r"other\small.png")
        );
    }

    #[test]
    fn a_variant_says_the_side_it_is_drawn_at() {
        assert_eq!(drawn_side(".targetsize-48_altform-unplated"), 48);
        assert_eq!(drawn_side(".scale-200"), 88);
        assert_eq!(drawn_side(""), 44);
    }

    #[test]
    fn the_unplated_variant_at_least_as_large_as_asked_is_chosen() {
        let dir = std::env::temp_dir().join(format!("lu-packaged-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        for name in [
            "AppList.png",
            "AppList.scale-200.png",
            "AppList.targetsize-32_altform-unplated.png",
            "AppList.targetsize-64_altform-unplated.png",
            "AppList.targetsize-256_altform-unplated.png",
            "AppList.targetsize-64_altform-lightunplated.png",
            "AppList.targetsize-64_contrast-black.png",
            "AppListWide.png",
        ] {
            std::fs::write(dir.join(name), b"").unwrap();
        }
        let chosen = |side| {
            best_variant(&dir.join("AppList.png"), side)
                .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
        };
        assert_eq!(
            chosen(48).as_deref(),
            Some("AppList.targetsize-64_altform-unplated.png")
        );
        assert_eq!(
            chosen(512).as_deref(),
            Some("AppList.targetsize-256_altform-unplated.png")
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
