use std::io::Read;
use std::path::{Path, PathBuf};

use linkunbound_core::{
    GeckoProfile, Guarded, Profile, chromium_home_for_bundle_id, chromium_home_on_mac,
    chromium_profiles_at, gecko_profiles,
};

#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Found {
    pub profiles: Vec<Profile>,
    pub sources: Vec<PathBuf>,
    pub guarded: Option<Guarded>,
}

impl Found {
    pub fn unread(guarded: Guarded) -> Self {
        Self {
            guarded: Some(guarded),
            ..Self::default()
        }
    }

    /// A seed kept once: after that the person's order rules.
    pub fn order(&self) -> Vec<String> {
        self.profiles.iter().map(|p| p.id.clone()).collect()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Family {
    Chromium(&'static str),
    Gecko(&'static str),
}

/// Every Firefox channel shares one `profiles.ini`; its own `[Install…]` section tells them apart.
const GECKO_BY_BUNDLE_ID: [(&str, &str); 9] = [
    ("org.mozilla.firefox", "Firefox"),
    ("org.mozilla.firefoxdeveloperedition", "Firefox"),
    ("org.mozilla.nightly", "Firefox"),
    ("app.zen-browser.zen", "zen"),
    ("io.gitlab.librewolf-community", "librewolf"),
    ("io.gitlab.librewolf-community.librewolf", "librewolf"),
    ("org.mozilla.librewolf", "librewolf"),
    ("net.waterfox.waterfox", "Waterfox"),
    ("one.ablaze.floorp", "Floorp"),
];

/// Whole names only: a word inside a longer name is somebody else's app.
const GECKO_BY_NAME: [(&str, &str); 9] = [
    ("firefox", "Firefox"),
    ("firefox developer edition", "Firefox"),
    ("firefox nightly", "Firefox"),
    ("zen", "zen"),
    ("zen browser", "zen"),
    ("librewolf", "librewolf"),
    ("waterfox", "Waterfox"),
    ("floorp", "Floorp"),
    ("noraneko", "Noraneko"),
];

/// The bundle id first, so an app renamed in Finder keeps its profiles.
pub(crate) fn family(bundle_id: &str, app: &Path) -> Option<Family> {
    let gecko_by_id = || {
        GECKO_BY_BUNDLE_ID
            .iter()
            .find(|(id, _)| id.eq_ignore_ascii_case(bundle_id.trim()))
            .map(|(_, root)| Family::Gecko(root))
    };
    let stem = app
        .file_name()
        .map(|name| name.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let stem = stem.strip_suffix(".app").unwrap_or(&stem).trim().to_owned();
    let gecko_by_name = || {
        GECKO_BY_NAME
            .iter()
            .find(|(name, _)| *name == stem)
            .map(|(_, root)| Family::Gecko(root))
    };
    chromium_home_for_bundle_id(bundle_id)
        .map(Family::Chromium)
        .or_else(gecko_by_id)
        .or_else(|| chromium_home_on_mac(&stem).map(Family::Chromium))
        .or_else(gecko_by_name)
}

fn support(home: &Path) -> PathBuf {
    home.join("Library").join("Application Support")
}

pub(crate) fn folder_of(bundle_id: &str, app: &Path) -> Option<&'static str> {
    match family(bundle_id, app)? {
        Family::Chromium(below) | Family::Gecko(below) => Some(below),
    }
}

fn refused(path: &Path) -> bool {
    std::fs::File::open(path).is_err_and(|e| e.kind() == std::io::ErrorKind::PermissionDenied)
}

pub(crate) fn profiles_for(bundle_id: &str, app: &Path, home: &Path) -> Found {
    match family(bundle_id, app) {
        Some(Family::Chromium(below)) => {
            let user_data = support(home).join(below);
            if refused(&user_data.join("Local State")) {
                return Found::unread(Guarded::Refused);
            }
            let read = chromium_profiles_at(&user_data);
            Found {
                profiles: read.profiles,
                sources: read.sources,
                guarded: None,
            }
        }
        Some(Family::Gecko(below)) => {
            let root = support(home).join(below);
            if refused(&root.join("profiles.ini")) {
                return Found::unread(Guarded::Refused);
            }
            gecko_found(&root, app)
        }
        None => Found::default(),
    }
}

fn gecko_found(root: &Path, app: &Path) -> Found {
    let hash = install_of(root, app);
    let read = gecko_profiles(root, hash.as_deref());
    let mut profiles: Vec<Profile> = read.profiles.into_iter().map(profile_of).collect();
    profiles.sort_by_key(|p| !p.is_default);
    Found {
        profiles,
        sources: read.sources,
        guarded: None,
    }
}

fn profile_of(found: GeckoProfile) -> Profile {
    Profile {
        id: found.id,
        name: found.name,
        args: found.args,
        color: found.color,
        picture: found
            .picture
            .and_then(|path| path.to_str().map(str::to_owned)),
        is_default: found.is_default,
    }
}

const INI_LIMIT: u64 = 1024 * 1024;

fn read_small(path: &Path) -> Option<String> {
    let file = std::fs::File::open(path).ok()?;
    let mut bytes = Vec::new();
    file.take(INI_LIMIT).read_to_end(&mut bytes).ok()?;
    let text = String::from_utf8_lossy(&bytes).into_owned();
    Some(text.trim_start_matches('\u{feff}').to_owned())
}

fn ini_entries(text: &str) -> Vec<(String, String, String)> {
    let mut section = String::new();
    let mut entries = Vec::new();
    for line in text.lines().map(str::trim) {
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            name.trim().clone_into(&mut section);
        } else if let Some((key, value)) = line.split_once('=') {
            entries.push((
                section.clone(),
                key.trim().to_owned(),
                value.trim().to_owned(),
            ));
        }
    }
    entries
}

/// An install's own default was last run by it (`LastPlatformDir`), so no hash is computed.
pub(crate) fn install_of(root: &Path, app: &Path) -> Option<String> {
    let ini = read_small(&root.join("profiles.ini"))?;
    ini_entries(&ini)
        .into_iter()
        .filter(|(_, key, _)| key.eq_ignore_ascii_case("Default"))
        .filter_map(|(section, _, path)| {
            let hash = section.strip_prefix("Install")?.trim();
            (!hash.is_empty() && !path.is_empty()).then(|| (hash.to_owned(), path))
        })
        .find(|(_, path)| {
            last_run_from(&profile_folder(root, path)).is_some_and(|dir| ran_from(&dir, app))
        })
        .map(|(hash, _)| hash)
}

fn profile_folder(root: &Path, path: &str) -> PathBuf {
    let written = Path::new(path);
    if written.is_absolute() {
        written.to_path_buf()
    } else {
        root.join(written)
    }
}

fn last_run_from(profile: &Path) -> Option<String> {
    let text = read_small(&profile.join("compatibility.ini"))?;
    ini_entries(&text)
        .into_iter()
        .find(|(section, key, _)| {
            section.eq_ignore_ascii_case("Compatibility") && key == "LastPlatformDir"
        })
        .map(|(_, _, dir)| dir)
        .filter(|dir| !dir.is_empty())
}

/// Either side may be spelled through a firmlink or a link; the resolved paths answer too.
fn ran_from(dir: &str, app: &Path) -> bool {
    let resolved = |path: &Path| std::fs::canonicalize(path).ok();
    let apps = [Some(app.to_path_buf()), resolved(app)];
    let dirs = [Some(PathBuf::from(dir)), resolved(Path::new(dir))];
    dirs.iter().flatten().any(|dir| {
        apps.iter()
            .flatten()
            .any(|app| inside(&dir.to_string_lossy(), app))
    })
}

/// Without case, as the volumes apps live on compare names.
fn inside(dir: &str, app: &Path) -> bool {
    let app = app.to_string_lossy().trim_end_matches('/').to_lowercase();
    if app.is_empty() {
        return false;
    }
    let dir = dir.trim_end_matches('/').to_lowercase();
    dir == app || dir.starts_with(&format!("{app}/"))
}

#[cfg(test)]
mod tests {
    use super::{Family, Found, family, ini_entries, inside, install_of, profiles_for};
    use std::path::{Path, PathBuf};

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "linkunbound-profiles-{}-{name}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a scratch directory");
        dir
    }

    fn app(name: &str) -> PathBuf {
        std::env::temp_dir()
            .join("linkunbound-fake-apps")
            .join(name)
    }

    fn of(bundle_id: &str, name: &str) -> Option<Family> {
        family(bundle_id, &app(name))
    }

    fn support(home: &Path) -> PathBuf {
        home.join("Library").join("Application Support")
    }

    fn write(path: &Path, text: &str) {
        std::fs::create_dir_all(path.parent().expect("a parent")).expect("a folder");
        std::fs::write(path, text).expect("a file");
    }

    #[test]
    fn the_bundle_id_wins_over_the_name_of_a_renamed_app() {
        assert_eq!(
            of("com.google.Chrome", "Work.app"),
            Some(Family::Chromium("Google/Chrome"))
        );
        assert_eq!(
            of("org.mozilla.firefox", "Trabajo.app"),
            Some(Family::Gecko("Firefox"))
        );
    }

    #[test]
    fn an_unknown_bundle_id_falls_back_to_the_name_of_the_app() {
        assert_eq!(
            of("dev.example.unknown", "Google Chrome.app"),
            Some(Family::Chromium("Google/Chrome"))
        );
        assert_eq!(
            of("dev.example.unknown", "Firefox.app"),
            Some(Family::Gecko("Firefox"))
        );
        assert_eq!(of("dev.example.unknown", "Safari.app"), None);
        assert_eq!(family("", Path::new("")), None);
    }

    #[test]
    fn each_firefox_channel_shares_the_firefox_directory() {
        for id in [
            "org.mozilla.firefox",
            "org.mozilla.firefoxdeveloperedition",
            "org.mozilla.nightly",
        ] {
            assert_eq!(of(id, "Any.app"), Some(Family::Gecko("Firefox")), "{id}");
        }
    }

    #[test]
    fn tor_browser_is_not_a_family_of_its_own() {
        assert_eq!(of("org.torproject.torbrowser", "Tor Browser.app"), None);
    }

    #[test]
    fn zen_is_matched_as_a_whole_name_only() {
        assert_eq!(
            of("dev.example.unknown", "Zen.app"),
            Some(Family::Gecko("zen"))
        );
        assert_eq!(of("dev.example.unknown", "Frozen.app"), None);
        assert_eq!(of("dev.example.unknown", "Zenith.app"), None);
    }

    #[test]
    fn each_chrome_channel_keeps_its_own_profiles() {
        let chromium = |name: &str| match of("dev.example.unknown", name) {
            Some(Family::Chromium(home)) => home,
            other => panic!("{name}: {other:?}"),
        };
        assert_eq!(chromium("Google Chrome Canary.app"), "Google/Chrome Canary");
        assert_eq!(chromium("Google Chrome Beta.app"), "Google/Chrome Beta");
        assert_eq!(chromium("Google Chrome Dev.app"), "Google/Chrome Dev");
        assert_eq!(chromium("Google Chrome.app"), "Google/Chrome");
    }

    #[test]
    fn edge_is_not_sent_to_the_directory_chrome_keeps() {
        assert_eq!(
            of("dev.example.unknown", "Microsoft Edge.app"),
            Some(Family::Chromium("Microsoft Edge"))
        );
        assert_eq!(
            of("com.microsoft.edgemac", "Edge.app"),
            Some(Family::Chromium("Microsoft Edge"))
        );
    }

    #[test]
    fn the_other_chromium_families_keep_their_profiles_where_they_do() {
        let home = |name: &str| match of("dev.example.unknown", name) {
            Some(Family::Chromium(home)) => home,
            other => panic!("{name}: {other:?}"),
        };
        assert_eq!(home("Chromium.app"), "Chromium");
        assert_eq!(of("company.thebrowser.Browser", "Arc.app"), None);
        assert_eq!(home("Opera.app"), "com.operasoftware.Opera");
        assert_eq!(home("Opera GX.app"), "com.operasoftware.OperaGX");
        assert_eq!(home("Brave Browser.app"), "BraveSoftware/Brave-Browser");
        assert_eq!(home("Vivaldi.app"), "Vivaldi");
    }

    #[test]
    fn a_folder_name_is_not_a_browser_name() {
        let inside = |path: &str| family("dev.example.unknown", Path::new(path));
        assert_eq!(inside("/Users/marc/Applications/Safari.app"), None);
        assert_eq!(inside("/Users/operations/Applications/Safari.app"), None);
        assert_eq!(inside("/Users/ana/chrome-downloads/Safari.app"), None);
        assert_eq!(inside("/Applications"), None);
    }

    #[test]
    fn a_chromium_browser_lists_its_profiles_and_names_local_state_as_a_source() {
        let home = scratch("chromium");
        let chrome = support(&home).join("Google").join("Chrome");
        write(
            &chrome.join("Local State"),
            r#"{"profile":{"info_cache":{"Default":{"name":"Personal"},"Profile 1":{"name":"Work"}}}}"#,
        );

        let found = profiles_for("com.google.Chrome", &app("Trabajo.app"), &home);

        let mut named: Vec<(&str, &str)> = found
            .profiles
            .iter()
            .map(|p| (p.id.as_str(), p.name.as_str()))
            .collect();
        named.sort_unstable();
        assert_eq!(named, [("Default", "Personal"), ("Profile 1", "Work")]);
        assert!(found.profiles.iter().all(|p| p.args
            == [
                format!("--profile-directory={}", p.id),
                "--ignore-profile-directory-if-not-exists".to_owned(),
            ]));
        assert_eq!(found.sources, [chrome.join("Local State")]);
        assert_eq!(found.order().len(), 2);
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn a_missing_local_state_is_still_a_source_to_watch() {
        let home = scratch("chromium-empty");

        let found = profiles_for("dev.example.unknown", &app("Vivaldi.app"), &home);

        assert!(found.profiles.is_empty());
        assert_eq!(
            found.sources,
            [support(&home).join("Vivaldi").join("Local State")]
        );
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn a_browser_outside_both_families_has_nothing() {
        let home = scratch("none");
        assert_eq!(
            profiles_for("com.apple.Safari", &app("Safari.app"), &home),
            Found::default()
        );
        assert_eq!(
            profiles_for("org.torproject.torbrowser", &app("Tor Browser.app"), &home),
            Found::default()
        );
        let _ = std::fs::remove_dir_all(&home);
    }

    const PROFILES: &str = "[Profile0]\nName=Alpha\nIsRelative=1\nPath=Profiles/a.one\n\n\
        [Profile1]\nName=Beta\nIsRelative=1\nPath=Profiles/b.two\n\n\
        [InstallAAAA1111]\nDefault=Profiles/b.two\n\n\
        [InstallBBBB2222]\nDefault=Profiles/a.one\n";

    fn firefox_home(name: &str, one: &Path, two: &Path) -> (PathBuf, PathBuf) {
        let home = scratch(name);
        let root = support(&home).join("Firefox");
        write(&root.join("profiles.ini"), PROFILES);
        for (folder, bundle) in [("a.one", one), ("b.two", two)] {
            let dir = root.join("Profiles").join(folder);
            write(
                &dir.join("compatibility.ini"),
                &format!(
                    "[Compatibility]\nLastVersion=1.0\nLastPlatformDir={}/Contents/Resources\n",
                    bundle.display()
                ),
            );
        }
        (home, root)
    }

    #[test]
    fn two_firefox_copies_each_get_the_default_of_their_own_install() {
        let release = app("Firefox.app");
        let nightly = app("Firefox Nightly.app");
        let (home, root) = firefox_home("gecko-two", &nightly, &release);

        assert_eq!(install_of(&root, &release).as_deref(), Some("AAAA1111"));
        assert_eq!(install_of(&root, &nightly).as_deref(), Some("BBBB2222"));

        let first = |bundle: &str, app: &Path| {
            let found = profiles_for(bundle, app, &home);
            let ids: Vec<String> = found.order();
            (
                ids,
                found
                    .profiles
                    .iter()
                    .map(|p| p.is_default)
                    .collect::<Vec<_>>(),
            )
        };
        let (ids, defaults) = first("org.mozilla.firefox", &release);
        assert_eq!(ids, ["Profiles/b.two", "Profiles/a.one"]);
        assert_eq!(defaults, [true, false]);
        let (ids, defaults) = first("org.mozilla.nightly", &nightly);
        assert_eq!(ids, ["Profiles/a.one", "Profiles/b.two"]);
        assert_eq!(defaults, [true, false]);
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn gecko_profiles_open_by_name() {
        let release = app("Firefox.app");
        let (home, _) = firefox_home("gecko-args", &release, &release);

        let found = profiles_for("org.mozilla.firefox", &release, &home);

        assert!(
            found
                .profiles
                .iter()
                .any(|p| p.name == "Alpha" && p.args == ["-P", "Alpha"])
        );
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn an_app_no_install_ran_from_matches_none() {
        let (home, root) = firefox_home(
            "gecko-none",
            &app("Firefox Nightly.app"),
            &app("Firefox Nightly.app"),
        );
        assert_eq!(install_of(&root, &app("Firefox.app")), None);
        assert_eq!(install_of(&root, Path::new("")), None);
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn a_bundle_path_is_not_matched_by_a_longer_name_that_starts_with_it() {
        let release = app("Firefox.app");
        let longer = app("Firefox.app2");
        let (home, root) = firefox_home("gecko-prefix", &longer, &longer);

        assert_eq!(install_of(&root, &release), None);
        assert!(install_of(&root, &longer).is_some());
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn inside_ignores_case_and_a_trailing_slash() {
        assert!(inside(
            "/APPLICATIONS/FIREFOX.APP/Contents",
            Path::new("/Applications/Firefox.app/")
        ));
        assert!(inside(
            "/Applications/Firefox.app",
            Path::new("/Applications/Firefox.app")
        ));
        assert!(!inside(
            "/Applications/Firefox.app2",
            Path::new("/Applications/Firefox.app")
        ));
        assert!(!inside("/Applications/Firefox.app", Path::new("")));
    }

    #[test]
    fn a_missing_profiles_ini_has_no_profiles_but_is_still_a_source() {
        let home = scratch("gecko-missing");

        let found = profiles_for("org.mozilla.firefox", &app("Firefox.app"), &home);

        assert!(found.profiles.is_empty());
        assert_eq!(
            found.sources,
            [support(&home).join("Firefox").join("profiles.ini")]
        );
        assert_eq!(
            install_of(&support(&home).join("Firefox"), &app("Firefox.app")),
            None
        );
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn a_profile_whose_folder_is_gone_is_not_offered() {
        let home = scratch("gecko-gone");
        let root = support(&home).join("Firefox");
        write(&root.join("profiles.ini"), PROFILES);
        std::fs::create_dir_all(root.join("Profiles").join("a.one")).expect("a folder");

        let found = profiles_for("org.mozilla.firefox", &app("Firefox.app"), &home);

        assert_eq!(found.order(), ["Profiles/a.one"]);
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn ini_entries_read_past_crlf_comments_and_spaces() {
        let text = "; a comment\r\n# another\r\n[Install ABC]\r\n Default = Profiles/x \r\n\r\n[Compatibility]\r\nLastPlatformDir=/a b=c\r\nstray line\r\n";
        let got = ini_entries(text);
        assert_eq!(
            got,
            [
                (
                    "Install ABC".to_owned(),
                    "Default".to_owned(),
                    "Profiles/x".to_owned()
                ),
                (
                    "Compatibility".to_owned(),
                    "LastPlatformDir".to_owned(),
                    "/a b=c".to_owned()
                ),
            ]
        );
    }

    #[test]
    fn a_bom_in_a_file_on_disk_does_not_hide_its_first_section() {
        let release = app("Firefox.app");
        let (home, root) = firefox_home("gecko-bom", &release, &release);
        write(
            &root.join("profiles.ini"),
            &format!("\u{feff}{}", PROFILES.replace('\n', "\r\n")),
        );
        assert_eq!(install_of(&root, &release).as_deref(), Some("AAAA1111"));
        let _ = std::fs::remove_dir_all(&home);
    }
}
