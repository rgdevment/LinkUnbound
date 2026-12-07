//! A packaged app's picture is a PNG in its package, not an icon in its program: the program of a
//! Store app often carries a placeholder, and the shell has no file to read for an app with none.
//! Both ways in end here: the `@{Package?ms-resource://…/Files/…}` that «Open with» names, and a
//! program under `WindowsApps`, whose manifest names the logo, or the alias a package leaves under
//! the user's own `WindowsApps`, which names only its family.

use std::fs;
use std::path::{Path, PathBuf};

use winreg::RegKey;
use winreg::enums::HKEY_CURRENT_USER;

const WINDOWS_APPS: &str = r"\windowsapps\";
const MANIFEST: &str = "AppxManifest.xml";

/// Where Windows keeps, for each user, the packages it installed: their folder and their names.
pub(crate) const REPOSITORY: &str = r"Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\Repository\Packages";

/// `Name_Version_Arch_Resource_Publisher` as its family, `Name_Publisher`, which an update keeps.
pub(crate) fn family_of(full_name: &str) -> Option<String> {
    let (name, rest) = full_name.split_once('_')?;
    let (_, publisher) = rest.rsplit_once('_')?;
    (!name.is_empty() && !publisher.is_empty() && rest.matches('_').count() == 3)
        .then(|| format!("{name}_{publisher}"))
}

/// The family of a package's own folder, `Name_Version_Arch_Resource_Publisher`, which an update
/// renames: only when its version reads as one, so a folder of somebody's that happens to hold
/// four underscores is left as it is.
pub(crate) fn family_of_folder(folder: &str) -> Option<String> {
    let version = folder.split('_').nth(1)?;
    let is_version = version
        .split('.')
        .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()));
    family_of(folder).filter(|_| is_version)
}

/// `Name_Publisher!App`, the id «Open with» gives a packaged app it has no program for.
fn family_of_aumid(aumid: &str) -> Option<String> {
    let (family, app) = aumid.split_once('!')?;
    let (name, publisher) = family.split_once('_')?;
    let plain = |part: &str| !part.is_empty() && !part.contains(['\\', '/', '_', '!']);
    (plain(name) && plain(publisher) && plain(app)).then(|| family.to_lowercase())
}

/// The family a Store program shares with the alias under `Microsoft\WindowsApps\<family>`, or
/// the one a packaged app's own id names.
#[must_use]
pub fn package_of(program: &str) -> Option<String> {
    if let Some(family) = family_of_aumid(program) {
        return Some(family);
    }
    let steps: Vec<&str> = program.split('\\').collect();
    if steps.last().is_none_or(|file| file.is_empty()) {
        return None;
    }
    let at = steps
        .iter()
        .position(|step| step.eq_ignore_ascii_case("WindowsApps"))?;
    let folder = *steps.get(at + 1).filter(|_| at + 2 < steps.len())?;
    let is_alias = at > 0
        && steps[at - 1].eq_ignore_ascii_case("Microsoft")
        && at + 3 == steps.len()
        && !folder.is_empty();
    family_of(folder)
        .or_else(|| is_alias.then(|| folder.to_owned()))
        .map(|family| family.to_lowercase())
}

fn version_of(full_name: &str) -> Vec<u32> {
    full_name
        .split('_')
        .nth(1)
        .unwrap_or_default()
        .split('.')
        .map(|part| part.parse().unwrap_or(0))
        .collect()
}

/// The folder of this version, while it still holds its manifest: an update or a removal leaves
/// the old version's keys behind for a while, pointing at a folder that is gone.
pub(crate) fn root_of(repository: &RegKey, full_name: &str) -> Option<PathBuf> {
    let root: String = repository
        .open_subkey(full_name)
        .ok()?
        .get_value("PackageRootFolder")
        .ok()?;
    let root = PathBuf::from(root);
    root.join(MANIFEST).is_file().then_some(root)
}

/// The folder of the newest version of a family that is still installed.
pub(crate) fn installed_root(repository: &RegKey, family: &str) -> Option<PathBuf> {
    repository
        .enum_keys()
        .flatten()
        .filter(|full| family_of(full).is_some_and(|f| f.eq_ignore_ascii_case(family)))
        .filter_map(|full| Some((version_of(&full), root_of(repository, &full)?)))
        .max_by(|a, b| a.0.cmp(&b.0))
        .map(|(_, root)| root)
}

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

fn applications(manifest: &str) -> Vec<&str> {
    manifest
        .split("<Application ")
        .skip(1)
        .map(|part| part.split("</Application>").next().unwrap_or(part))
        .collect()
}

/// The names an application can be started by from the user's `WindowsApps`.
fn aliases(application: &str) -> impl Iterator<Item = &str> {
    application
        .split("ExecutionAlias")
        .skip(1)
        .filter_map(|part| attribute(part.split('>').next().unwrap_or_default(), "Alias"))
}

/// The alias that starts the application with this id, when its package declares one.
pub(crate) fn alias_of(manifest: &str, application_id: &str) -> Option<String> {
    let chosen = applications(manifest).into_iter().find(|app| {
        let head = app.split('>').next().unwrap_or_default();
        attribute(&format!(" {head}"), "Id")
            .is_some_and(|id| id.eq_ignore_ascii_case(application_id))
    })?;
    let alias = aliases(chosen).next()?;
    (!alias.is_empty() && !alias.contains(['\\', '/']) && alias != "..").then(|| alias.to_owned())
}

/// The logo the manifest gives the application that runs this program, or is started by it as an
/// alias, or its first one.
fn manifest_logo(manifest: &str, program: &str) -> Option<String> {
    let applications = applications(manifest);
    let runs = |app: &&&str| {
        let head = app.split('>').next().unwrap_or_default();
        attribute(head, "Executable")
            .is_some_and(|exe| exe.replace('/', "\\").eq_ignore_ascii_case(program))
            || aliases(app).any(|alias| alias.eq_ignore_ascii_case(program))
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
    let mut root = Path::new(&program[..at]).join(package);
    if !root.join(MANIFEST).is_file() {
        let repository = RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey(REPOSITORY)
            .ok()?;
        root = installed_root(&repository, package)?;
    }
    let manifest = fs::read_to_string(root.join(MANIFEST)).ok()?;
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
    use super::*;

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

    const FIREFOX: &str = r#"<Package><Applications>
        <Application Id="Other" Executable="VFS\other.exe"><uap:VisualElements Square44x44Logo="Assets\Other.png" /></Application>
        <Application Id="App" Executable="VFS\ProgramFiles\MozillaFirefox Package Root\firefox.exe" EntryPoint="Windows.FullTrustApplication"><uap:VisualElements DisplayName="MozillaFirefox" Square44x44Logo="Assets\Square44x44Logo.png" />
        <Extensions><uap3:Extension Category="windows.appExecutionAlias" Executable="VFS\ProgramFiles\MozillaFirefox Package Root\firefox.exe"><uap3:AppExecutionAlias><desktop:ExecutionAlias Alias="firefox.exe" /></uap3:AppExecutionAlias></uap3:Extension></Extensions>
        </Application></Applications></Package>"#;

    #[test]
    fn a_full_name_gives_its_family() {
        assert_eq!(
            family_of("Mozilla.MozillaFirefox_161.0.1.0_x64__jag0gd4e3s9p2").as_deref(),
            Some("Mozilla.MozillaFirefox_jag0gd4e3s9p2")
        );
        assert_eq!(
            family_of("Microsoft.Photos_1.0_neutral_~_8wekyb3d8bbwe").as_deref(),
            Some("Microsoft.Photos_8wekyb3d8bbwe")
        );
    }

    const DUCK_PROGRAM: &str = r"C:\Program Files\WindowsApps\63909DuckDuckGoInc.DuckDuckGoPrivateBrowser_0.182.0.0_x64__qzdjx70tn762j\WindowsBrowser\DuckDuckGo.exe";
    const DUCK_ALIAS: &str = r"C:\Users\someone\AppData\Local\Microsoft\WindowsApps\63909DuckDuckGoInc.DuckDuckGoPrivateBrowser_qzdjx70tn762j\DuckDuckGoBrowser.exe";
    const ARC_PROGRAM: &str = r"C:\Program Files\WindowsApps\TheBrowserCompany.Arc_1.128.0.436_x64__ttt1ap7aakyb4\Arc.exe";
    const ARC_ALIAS: &str = r"C:\Users\someone\AppData\Local\Microsoft\WindowsApps\TheBrowserCompany.Arc_ttt1ap7aakyb4\Arc.exe";

    #[test]
    fn a_store_program_and_its_alias_share_their_package() {
        assert_eq!(
            package_of(DUCK_PROGRAM).as_deref(),
            Some("63909duckduckgoinc.duckduckgoprivatebrowser_qzdjx70tn762j")
        );
        assert_eq!(package_of(DUCK_PROGRAM), package_of(DUCK_ALIAS));
        assert_eq!(
            package_of(ARC_PROGRAM).as_deref(),
            Some("thebrowsercompany.arc_ttt1ap7aakyb4")
        );
        assert_eq!(package_of(ARC_PROGRAM), package_of(ARC_ALIAS));
        assert_ne!(package_of(DUCK_PROGRAM), package_of(ARC_PROGRAM));
    }

    #[test]
    fn a_package_is_the_same_whatever_the_case_of_the_path() {
        assert_eq!(
            package_of(&DUCK_PROGRAM.to_uppercase()),
            package_of(DUCK_PROGRAM)
        );
        assert_eq!(
            package_of(&ARC_ALIAS.to_uppercase()),
            package_of(ARC_PROGRAM)
        );
    }

    #[test]
    fn a_program_outside_a_package_has_none() {
        for program in [
            r"C:\Program Files\Google\Chrome\Application\chrome.exe",
            r"C:\Apps\My_Browser\browser.exe",
            r"C:\Users\someone\AppData\Local\Microsoft\WindowsApps\python.exe",
            r"C:\Other\WindowsApps\Name_pubid\app.exe",
            r"C:\Users\someone\AppData\Local\Microsoft\WindowsApps\Name_pubid\deeper\app.exe",
            r"C:\Program Files\WindowsApps\Name_1.0_x64__pubid",
            r"C:\Program Files\WindowsApps\Name_1.0_x64__pubid\",
            "",
        ] {
            assert_eq!(package_of(program), None, "{program}");
        }
    }

    #[test]
    fn a_packaged_app_named_by_its_id_has_its_family() {
        assert_eq!(
            package_of("Microsoft.Windows.Photos_8wekyb3d8bbwe!App").as_deref(),
            Some("microsoft.windows.photos_8wekyb3d8bbwe")
        );
        assert_eq!(
            package_of("TheBrowserCompany.Arc_ttt1ap7aakyb4!Arc"),
            package_of(ARC_PROGRAM)
        );
    }

    #[test]
    fn an_id_that_is_not_a_family_and_an_app_has_no_package() {
        for named in [
            "Photos!App",
            "Name_Pub!",
            "_Pub!App",
            "Name_!App",
            "Name_1.0_x64__pub!App",
            r"C:\Apps\Name_Pub!App",
            "Name_Pub!App!More",
            "Fotos",
        ] {
            assert_eq!(package_of(named), None, "{named}");
        }
    }

    #[test]
    fn a_package_folder_is_known_only_by_a_version_that_reads_as_one() {
        assert_eq!(
            family_of_folder("thebrowsercompany.arc_1.128.0.436_x64__ttt1ap7aakyb4").as_deref(),
            Some("thebrowsercompany.arc_ttt1ap7aakyb4")
        );
        for folder in [
            "my_tools_v2__beta",
            "name__x64__pub",
            "name_1..0_x64__pub",
            "name_1.0._x64__pub",
            "thebrowsercompany.arc_ttt1ap7aakyb4",
        ] {
            assert_eq!(family_of_folder(folder), None, "{folder}");
        }
    }

    #[test]
    fn a_malformed_full_name_has_no_family() {
        for name in [
            "",
            "NoUnderscores",
            "Name_Publisher",
            "Name_1.0_x64_pub",
            "Name_1.0_x64__pub_extra",
            "_1.0_x64__pub",
            "Name_1.0_x64__",
        ] {
            assert_eq!(family_of(name), None, "{name}");
        }
    }

    #[test]
    fn the_alias_is_found_by_the_application_id_in_any_case() {
        assert_eq!(alias_of(FIREFOX, "App").as_deref(), Some("firefox.exe"));
        assert_eq!(alias_of(FIREFOX, "APP").as_deref(), Some("firefox.exe"));
        assert_eq!(alias_of(FIREFOX, "app").as_deref(), Some("firefox.exe"));
    }

    #[test]
    fn an_unknown_application_or_one_without_an_alias_has_none() {
        assert_eq!(alias_of(FIREFOX, "Missing"), None);
        assert_eq!(alias_of(FIREFOX, "Other"), None);
        assert_eq!(alias_of("<Package />", "App"), None);
    }

    #[test]
    fn an_alias_that_could_leave_its_folder_is_refused() {
        for alias in [r"..\evil.exe", "a/b.exe", "..", ""] {
            let manifest = format!(
                r#"<Application Id="App" Executable="x.exe"><desktop:ExecutionAlias Alias="{alias}" /></Application>"#
            );
            assert_eq!(alias_of(&manifest, "App"), None, "{alias:?}");
        }
    }

    #[test]
    fn the_logo_follows_the_alias_when_the_executable_is_a_vfs_path() {
        assert_eq!(
            manifest_logo(FIREFOX, "firefox.exe").as_deref(),
            Some(r"Assets\Square44x44Logo.png"),
            "the first application would give Other.png"
        );
        assert_eq!(
            manifest_logo(FIREFOX, "FireFox.exe").as_deref(),
            Some(r"Assets\Square44x44Logo.png")
        );
    }

    #[test]
    fn the_newest_installed_version_of_a_family_is_its_root() {
        let path = r"Software\LinkUnbound-test\installed-root";
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let _ = hkcu.delete_subkey_all(path);
        let (repository, _) = hkcu.create_subkey(path).expect("a place to write");
        let dir = std::env::temp_dir().join(format!("lu-installed-root-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);

        let install = |full: &str, manifest: bool| {
            let folder = dir.join(full);
            fs::create_dir_all(&folder).unwrap();
            if manifest {
                fs::write(folder.join(MANIFEST), "<Package />").unwrap();
            }
            let (key, _) = repository.create_subkey(full).expect("the package");
            key.set_value("PackageRootFolder", &folder.to_str().unwrap())
                .expect("its folder");
            folder
        };
        let nine = install("Pkg.App_9.0.0.0_x64__abc", true);
        let ten = install("Pkg.App_10.0.0.0_x64__abc", true);
        install("Pkg.App_11.0.0.0_x64__abc", false);
        install("Pkg.Other_99.0.0.0_x64__abc", true);

        assert_eq!(
            installed_root(&repository, "Pkg.App_abc"),
            Some(ten.clone())
        );
        assert_eq!(installed_root(&repository, "pkg.app_ABC"), Some(ten));
        assert_eq!(
            root_of(&repository, "Pkg.App_9.0.0.0_x64__abc"),
            Some(nine),
            "an older version is still a root of its own"
        );
        assert_eq!(
            root_of(&repository, "Pkg.App_11.0.0.0_x64__abc"),
            None,
            "a folder without its manifest is gone"
        );
        assert_eq!(root_of(&repository, "Pkg.App_8.0.0.0_x64__abc"), None);
        assert_eq!(installed_root(&repository, "Pkg.Missing_abc"), None);

        let _ = fs::remove_dir_all(&dir);
        let _ = hkcu.delete_subkey_all(path);
    }
}
