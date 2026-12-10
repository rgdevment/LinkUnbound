use std::path::{Path, PathBuf};

use crate::browser::Profile;
use crate::gecko::{is_plain_file_name, read_capped};
use crate::hostile::is_remote;

/// The 1.x identifier scheme, kept byte for byte: rules migrated from it store
/// this string, and an id that does not match points a rule at nothing.
#[must_use]
pub fn id_for(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for ch in name.to_ascii_lowercase().chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch);
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_matches('-').to_owned()
}

/// Chromium keeps the human names of its profiles in `Local State`; the
/// directory names it launches with are the keys of that map.
#[must_use]
pub fn profiles_in(local_state: &str) -> Vec<Profile> {
    let Ok(state) = serde_json::from_str::<serde_json::Value>(local_state) else {
        return Vec::new();
    };
    let Some(cache) = state
        .get("profile")
        .and_then(|p| p.get("info_cache"))
        .and_then(serde_json::Value::as_object)
    else {
        return Vec::new();
    };

    let mut profiles: Vec<Profile> = cache
        .iter()
        .map(|(dir_name, info)| {
            let label = info
                .get("name")
                .and_then(serde_json::Value::as_str)
                .filter(|n| !n.is_empty())
                .unwrap_or(dir_name);
            Profile {
                id: dir_name.clone(),
                name: label.to_owned(),
                args: vec![format!("--profile-directory={dir_name}")],
                ..Default::default()
            }
        })
        .collect();
    profiles.sort_by_key(|p| p.name.to_lowercase());
    profiles
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChromiumProfiles {
    pub profiles: Vec<Profile>,
    pub sources: Vec<PathBuf>,
}

const LOCAL_STATE_LIMIT: u64 = 32 * 1024 * 1024;
const ACCOUNT_PICTURE: &str = "Google Profile Picture.png";
const IGNORE_MISSING_DIR: &str = "--ignore-profile-directory-if-not-exists";

/// Chrome, Edge, Brave and Vivaldi honour `--ignore-profile-directory-if-not-exists`, so a
/// profile deleted after we listed it opens the browser as it is instead of recreating the
/// folder. Opera and Opera GX ignore it. Their user data lives under a folder that carries
/// "opera" in its name on every system (`Opera Software\Opera Stable`, `.config/opera`,
/// `com.operasoftware.Opera`), which is how the family is told from the data directory alone.
/// Only its last two folders count, so a user or a parent folder called "opera" is not Opera.
fn honours_ignore_missing_dir(user_data: &Path) -> bool {
    !user_data.components().rev().take(2).any(|part| {
        part.as_os_str()
            .to_string_lossy()
            .to_ascii_lowercase()
            .contains("opera")
    })
}

fn launch_args(user_data: &Path, dir: &str) -> Vec<String> {
    let mut args = vec![format!("--profile-directory={dir}")];
    if honours_ignore_missing_dir(user_data) {
        args.push(IGNORE_MISSING_DIR.to_owned());
    }
    args
}

const NOT_A_PERSON: [&str; 2] = ["Guest Profile", "System Profile"];

/// The order is a seed to keep once: `last_used` changes with every switch, so it never marks a default.
#[must_use]
pub fn chromium_profiles_at(user_data: &Path) -> ChromiumProfiles {
    let local_state = user_data.join("Local State");
    let mut found = ChromiumProfiles {
        sources: vec![local_state.clone()],
        ..ChromiumProfiles::default()
    };
    let Some(state) = read_capped(&local_state, LOCAL_STATE_LIMIT)
        .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok())
    else {
        return found;
    };
    let Some(profile) = state.get("profile") else {
        return found;
    };
    let Some(cache) = profile
        .get("info_cache")
        .and_then(serde_json::Value::as_object)
    else {
        return found;
    };

    let mut profiles: Vec<Profile> = cache
        .iter()
        .filter(|(dir, info)| is_a_person_s(dir, info))
        .map(|(dir, info)| Profile {
            id: dir.clone(),
            name: info
                .get("name")
                .and_then(serde_json::Value::as_str)
                .map(str::trim)
                .filter(|n| !n.is_empty())
                .unwrap_or(dir)
                .to_owned(),
            args: launch_args(user_data, dir),
            color: info.get("profile_color_seed").and_then(argb_to_hex),
            picture: account_picture(&user_data.join(dir), info),
            is_default: false,
        })
        .collect();

    let last_used = profile.get("last_used").and_then(serde_json::Value::as_str);
    let order: Vec<&str> = profile
        .get("profiles_order")
        .and_then(serde_json::Value::as_array)
        .map(|ids| ids.iter().filter_map(serde_json::Value::as_str).collect())
        .unwrap_or_default();
    profiles.sort_by_cached_key(|p| {
        (
            last_used != Some(p.id.as_str()),
            order
                .iter()
                .position(|id| *id == p.id)
                .unwrap_or(usize::MAX),
            p.name.to_lowercase(),
            p.id.clone(),
        )
    });
    found.profiles = profiles;
    found
}

const SWITCH_PREFIXES: [&str; 3] = ["--", "-", "/"];

/// Chromium takes a switch's value only after `=`: a word after it is a URL.
fn last_switch_value(args: &[String], name: &str) -> Option<Option<String>> {
    let mut found = None;
    for arg in args {
        let Some(bare) = SWITCH_PREFIXES
            .iter()
            .find_map(|prefix| arg.strip_prefix(prefix))
        else {
            continue;
        };
        let (named, value) = match bare.split_once('=') {
            Some((named, value)) => (named, Some(value.to_owned())),
            None => (bare, None),
        };
        if named.eq_ignore_ascii_case(name) {
            found = Some(value);
        }
    }
    found
}

const USER_DATA_DIR: &str = "user-data-dir";

/// A typed `--user-data-dir` is the only place looked at, since launching goes there.
#[must_use]
pub fn hand_added_chromium_profiles(exe: &str, extra_args: &[String]) -> Option<ChromiumProfiles> {
    if is_remote(exe) || last_switch_value(extra_args, "profile-directory").is_some() {
        return None;
    }
    if let Some(typed) = last_switch_value(extra_args, USER_DATA_DIR) {
        let typed = typed?;
        let typed = typed.trim().trim_matches('"');
        if typed.is_empty() || is_remote(typed) || !Path::new(typed).is_absolute() {
            return None;
        }
        let found = chromium_profiles_at(Path::new(typed));
        return (!found.profiles.is_empty()).then_some(found);
    }
    let folder = Path::new(exe).parent()?;
    let mut candidates = vec![folder.join("User Data")];
    if folder
        .file_name()
        .is_some_and(|name| name.eq_ignore_ascii_case("application"))
    {
        candidates.extend(folder.parent().map(|above| above.join("User Data")));
    }
    let user_data = candidates
        .into_iter()
        .find(|dir| dir.join("Local State").is_file())?;
    let flag = format!("--{USER_DATA_DIR}={}", user_data.to_str()?);
    let mut found = chromium_profiles_at(&user_data);
    for profile in &mut found.profiles {
        profile.args.insert(0, flag.clone());
    }
    (!found.profiles.is_empty()).then_some(found)
}

fn is_a_person_s(dir: &str, info: &serde_json::Value) -> bool {
    let ephemeral = info
        .get("is_ephemeral")
        .and_then(serde_json::Value::as_bool)
        == Some(true);
    let not_a_person = NOT_A_PERSON.iter().any(|n| n.eq_ignore_ascii_case(dir));
    !ephemeral && !not_a_person && is_plain_file_name(dir)
}

fn argb_to_hex(value: &serde_json::Value) -> Option<String> {
    let raw = value.as_i64()?;
    let argb = i32::try_from(raw)
        .map(i32::cast_unsigned)
        .or_else(|_| u32::try_from(raw))
        .ok()?;
    (argb >> 24 != 0).then(|| format!("#{:06x}", argb & 0x00ff_ffff))
}

fn account_picture(profile_dir: &Path, info: &serde_json::Value) -> Option<String> {
    if info
        .get("use_gaia_picture")
        .and_then(serde_json::Value::as_bool)
        != Some(true)
    {
        return None;
    }
    let file = info
        .get("gaia_picture_file_name")
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|f| !f.is_empty())
        .unwrap_or(ACCOUNT_PICTURE);
    if !is_plain_file_name(file) {
        return None;
    }
    let path = profile_dir.join(file);
    crate::readable_png(&path)?;
    path.to_str().map(str::to_owned)
}

#[must_use]
pub fn chromium_exception_on_windows(exe: &str, roaming: &Path) -> Option<PathBuf> {
    let exe = exe.replace('/', "\\").to_ascii_lowercase();
    let mut folders = exe.rsplit('\\');
    if !matches!(folders.next()?, "opera.exe" | "launcher.exe") {
        return None;
    }
    let parent = folders.next()?;
    let is_version = !parent.is_empty() && parent.bytes().all(|b| b.is_ascii_digit() || b == b'.');
    let install = if is_version { folders.next()? } else { parent };
    let product = match install {
        "opera gx" => "Opera GX Stable",
        "opera" => "Opera Stable",
        _ => return None,
    };
    Some(roaming.join("Opera Software").join(product))
}

#[rustfmt::skip]
const CHROMIUM_BY_BUNDLE_ID: [(&str, &str); 24] = [
    ("com.google.Chrome", "Google/Chrome"),
    ("com.google.Chrome.beta", "Google/Chrome Beta"),
    ("com.google.Chrome.dev", "Google/Chrome Dev"),
    ("com.google.Chrome.canary", "Google/Chrome Canary"),
    ("org.chromium.Chromium", "Chromium"),
    ("io.ungoogled-software.ungoogled-chromium", "Chromium"),
    ("com.microsoft.edgemac", "Microsoft Edge"),
    ("com.microsoft.edgemac.Beta", "Microsoft Edge Beta"),
    ("com.microsoft.edgemac.Dev", "Microsoft Edge Dev"),
    ("com.microsoft.edgemac.Canary", "Microsoft Edge Canary"),
    ("com.brave.Browser", "BraveSoftware/Brave-Browser"),
    ("com.brave.Browser.beta", "BraveSoftware/Brave-Browser-Beta"),
    ("com.brave.Browser.nightly", "BraveSoftware/Brave-Browser-Nightly"),
    ("com.vivaldi.Vivaldi", "Vivaldi"),
    ("com.vivaldi.Vivaldi.snapshot", "Vivaldi Snapshot"),
    ("org.chromium.Thorium", "Thorium"),
    ("company.thebrowser.Browser", "Arc/User Data"),
    ("company.thebrowser.dia", "Dia"),
    ("com.operasoftware.Opera", "com.operasoftware.Opera"),
    ("com.operasoftware.OperaGX", "com.operasoftware.OperaGX"),
    ("ru.yandex.desktop.yandex-browser", "Yandex/YandexBrowser"),
    ("net.imput.helium", "net.imput.helium"),
    ("com.naver.Whale", "Naver/Whale"),
    ("ai.perplexity.comet", "Comet"),
];

#[must_use]
pub fn chromium_home_for_bundle_id(bundle_id: &str) -> Option<&'static str> {
    let bundle_id = bundle_id.trim();
    CHROMIUM_BY_BUNDLE_ID
        .iter()
        .find(|(id, _)| id.eq_ignore_ascii_case(bundle_id))
        .map(|(_, home)| *home)
}

#[rustfmt::skip]
const CHROMIUM_ON_LINUX: [(&str, &str); 25] = [
    ("google chrome canary", "google-chrome-canary"),
    ("google chromedev", "google-chrome-unstable"),
    ("google chrome beta", "google-chrome-beta"),
    ("google chrome unstable", "google-chrome-unstable"),
    ("google chrome dev", "google-chrome-unstable"),
    ("google chrome", "google-chrome"),
    ("ungoogled chromium", "chromium"),
    ("chromium", "chromium"),
    ("microsoft edge beta", "microsoft-edge-beta"),
    ("microsoft edge dev", "microsoft-edge-dev"),
    ("microsoft edge", "microsoft-edge"),
    ("brave origin", "BraveSoftware/Brave-Origin"),
    ("brave browser beta", "BraveSoftware/Brave-Browser-Beta"),
    ("brave browser dev", "BraveSoftware/Brave-Browser-Dev"),
    ("brave browser nightly", "BraveSoftware/Brave-Browser-Nightly"),
    ("brave", "BraveSoftware/Brave-Browser"),
    ("vivaldi snapshot", "vivaldi-snapshot"),
    ("vivaldi", "vivaldi"),
    ("opera beta", "opera-beta"),
    ("opera developer", "opera-developer"),
    ("opera", "opera"),
    ("thorium", "thorium"),
    ("yandex browser", "yandex-browser"),
    ("helium", "net.imput.helium"),
    ("naver whale", "naver-whale"),
];

#[must_use]
pub fn chromium_home_on_linux(words: &str) -> Option<&'static str> {
    CHROMIUM_ON_LINUX
        .iter()
        .find(|(marker, _)| words.contains(marker))
        .map(|(_, home)| *home)
}

/// Bundle name to match, home below Application Support, home below `%LOCALAPPDATA%`.
type Chromium = (&'static str, &'static str, Option<&'static str>);

/// Where each Chromium build keeps `Local State`. Every channel keeps its own: reading stable's
/// for a Beta offers profiles it does not have, and launching one creates it empty. Most specific
/// first.
#[rustfmt::skip]
const CHROMIUM: [Chromium; 23] = [
    ("google chrome canary", "Google/Chrome Canary", Some(r"Google\Chrome SxS")),
    ("google chrome beta", "Google/Chrome Beta", Some(r"Google\Chrome Beta")),
    ("google chrome dev", "Google/Chrome Dev", Some(r"Google\Chrome Dev")),
    ("google chrome for testing", "Google/Chrome for Testing", None),
    ("google chrome", "Google/Chrome", Some(r"Google\Chrome")),
    ("chromium", "Chromium", Some("Chromium")),
    ("chrome", "Google/Chrome", None),
    ("microsoft edge canary", "Microsoft Edge Canary", Some(r"Microsoft\Edge SxS")),
    ("microsoft edge beta", "Microsoft Edge Beta", Some(r"Microsoft\Edge Beta")),
    ("microsoft edge dev", "Microsoft Edge Dev", Some(r"Microsoft\Edge Dev")),
    ("microsoft edge", "Microsoft Edge", Some(r"Microsoft\Edge")),
    ("brave browser nightly", "BraveSoftware/Brave-Browser-Nightly", Some(r"BraveSoftware\Brave-Browser-Nightly")),
    ("brave browser dev", "BraveSoftware/Brave-Browser-Dev", Some(r"BraveSoftware\Brave-Browser-Dev")),
    ("brave browser beta", "BraveSoftware/Brave-Browser-Beta", Some(r"BraveSoftware\Brave-Browser-Beta")),
    ("brave browser", "BraveSoftware/Brave-Browser", Some(r"BraveSoftware\Brave-Browser")),
    ("vivaldi snapshot", "Vivaldi Snapshot", Some("Vivaldi Snapshot")),
    ("vivaldi", "Vivaldi", Some("Vivaldi")),
    ("thorium", "Thorium", Some("Thorium")),
    ("arc", "Arc/User Data", None),
    ("opera gx", "com.operasoftware.OperaGX", None),
    ("opera beta", "com.operasoftware.OperaNext", None),
    ("opera developer", "com.operasoftware.OperaDeveloper", None),
    ("opera", "com.operasoftware.Opera", None),
];

/// Below Application Support, for a bundle named this. Matched on the bundle's name, never on
/// the folder it sits in: a browser under `/Users/marc/Applications` is not Arc.
#[must_use]
pub fn chromium_home_on_mac(bundle_name: &str) -> Option<&'static str> {
    let name = bundle_name.to_ascii_lowercase();
    let name = name.strip_suffix(".app").unwrap_or(&name);
    CHROMIUM
        .iter()
        .find(|c| {
            if c.0 == "arc" {
                name == "arc"
            } else {
                name.contains(c.0)
            }
        })
        .map(|c| c.1)
}

/// Below `%LOCALAPPDATA%`, with `User Data` still to add, for a browser installed at `exe`.
/// Chromium installs into `<vendor>\<channel>\Application`, whichever root it went under.
#[must_use]
pub fn chromium_home_on_windows(exe: &str) -> Option<&'static str> {
    let exe = exe.replace('/', "\\").to_ascii_lowercase();
    CHROMIUM.iter().find_map(|c| {
        let home = c.2?;
        exe.contains(&format!("\\{}\\application\\", home.to_ascii_lowercase()))
            .then_some(home)
    })
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use serde_json::json;

    use super::{
        argb_to_hex, chromium_exception_on_windows, chromium_home_for_bundle_id,
        chromium_home_on_linux, chromium_home_on_mac, chromium_home_on_windows,
        chromium_profiles_at, hand_added_chromium_profiles, id_for, profiles_in,
    };

    fn user_data_with(state: &serde_json::Value) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("Local State"), state.to_string()).unwrap();
        dir
    }

    fn ids(found: &super::ChromiumProfiles) -> Vec<&str> {
        found.profiles.iter().map(|p| p.id.as_str()).collect()
    }

    fn touch(path: &Path) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, crate::picture::ONE_RED_PIXEL).unwrap();
    }

    #[rustfmt::skip]
    #[test]
    fn every_chromium_channel_on_windows_reads_its_own_profiles() {
        for (exe, home) in [
            (r"C:\Program Files\Google\Chrome\Application\chrome.exe", Some(r"Google\Chrome")),
            (r"C:\Program Files\Google\Chrome Beta\Application\chrome.exe", Some(r"Google\Chrome Beta")),
            (r"C:\Program Files\Google\Chrome Dev\Application\chrome.exe", Some(r"Google\Chrome Dev")),
            (r"C:\Users\a\AppData\Local\Google\Chrome SxS\Application\chrome.exe", Some(r"Google\Chrome SxS")),
            (r"C:\Users\a\AppData\Local\Chromium\Application\chrome.exe", Some("Chromium")),
            (r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe", Some(r"Microsoft\Edge")),
            (r"C:\Program Files (x86)\Microsoft\Edge Beta\Application\msedge.exe", Some(r"Microsoft\Edge Beta")),
            (r"C:\Program Files (x86)\Microsoft\Edge Dev\Application\msedge.exe", Some(r"Microsoft\Edge Dev")),
            (r"C:\Users\a\AppData\Local\Microsoft\Edge SxS\Application\msedge.exe", Some(r"Microsoft\Edge SxS")),
            (r"C:\Program Files\BraveSoftware\Brave-Browser\Application\brave.exe", Some(r"BraveSoftware\Brave-Browser")),
            (r"C:\Program Files\BraveSoftware\Brave-Browser-Beta\Application\brave.exe", Some(r"BraveSoftware\Brave-Browser-Beta")),
            (r"C:\Users\a\AppData\Local\Vivaldi\Application\vivaldi.exe", Some("Vivaldi")),
            (r"C:\Users\a\AppData\Local\Vivaldi Snapshot\Application\vivaldi.exe", Some("Vivaldi Snapshot")),
            (r"C:\Users\a\AppData\Local\Thorium\Application\thorium.exe", Some("Thorium")),
            (r"C:\Program Files\Mozilla Firefox\firefox.exe", None),
            (r"D:\Portable\chrome\chrome.exe", None),
        ] {
            assert_eq!(chromium_home_on_windows(exe), home, "{exe}");
        }
    }

    #[rustfmt::skip]
    #[test]
    fn every_chromium_channel_on_a_mac_reads_its_own_profiles() {
        for (bundle, home) in [
            ("Google Chrome.app", Some("Google/Chrome")),
            ("Google Chrome Canary.app", Some("Google/Chrome Canary")),
            ("Microsoft Edge Beta.app", Some("Microsoft Edge Beta")),
            ("Microsoft Edge Dev.app", Some("Microsoft Edge Dev")),
            ("Microsoft Edge Canary.app", Some("Microsoft Edge Canary")),
            ("Brave Browser Beta.app", Some("BraveSoftware/Brave-Browser-Beta")),
            ("Brave Browser Nightly.app", Some("BraveSoftware/Brave-Browser-Nightly")),
            ("Brave Browser Dev.app", Some("BraveSoftware/Brave-Browser-Dev")),
            ("Google Chrome for Testing.app", Some("Google/Chrome for Testing")),
            ("Chrome.app", Some("Google/Chrome")),
            ("Chromium.app", Some("Chromium")),
            ("Arc.app", Some("Arc/User Data")),
            ("Vivaldi Snapshot.app", Some("Vivaldi Snapshot")),
            ("Thorium.app", Some("Thorium")),
            ("Opera Beta.app", Some("com.operasoftware.OperaNext")),
            ("Opera Developer.app", Some("com.operasoftware.OperaDeveloper")),
            ("Archive Utility.app", None),
            ("Firefox.app", None),
        ] {
            assert_eq!(chromium_home_on_mac(bundle), home, "{bundle}");
        }
    }

    /// The directory name is what the browser is launched with; the name in `Local State` is
    /// only what the person reads. A profile whose name was never set has an empty one there,
    /// and an empty label leaves a nameless row in the picker.
    #[test]
    fn a_profile_with_no_name_of_its_own_is_read_by_its_directory() {
        let profiles = profiles_in(
            r#"{"profile":{"info_cache":{
                "Default":{"name":"Personal"},
                "Profile 2":{"name":""},
                "Profile 3":{}
            }}}"#,
        );

        assert_eq!(profiles.len(), 3);
        let named: Vec<&str> = profiles.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(
            named,
            vec!["Personal", "Profile 2", "Profile 3"],
            "sorted by what the person reads"
        );

        let personal = &profiles[0];
        assert_eq!(personal.id, "Default");
        assert_eq!(
            personal.args,
            vec!["--profile-directory=Default".to_owned()],
            "the directory launches it, whatever it is called"
        );
    }

    /// Chromium rewrites this file on every run and a half-written one is what a crash leaves
    /// behind. Nothing there means no profiles, not no browser.
    #[test]
    fn a_local_state_that_says_nothing_useful_yields_no_profiles() {
        assert!(profiles_in("{ not json at all").is_empty());
        assert!(profiles_in("{}").is_empty());
        assert!(profiles_in(r#"{"profile":{}}"#).is_empty());
        assert!(profiles_in(r#"{"profile":{"info_cache":[]}}"#).is_empty());
    }

    #[test]
    fn identifiers_match_the_ones_1_x_wrote_into_its_rules() {
        assert_eq!(id_for("Google Chrome"), "google-chrome");
        assert_eq!(
            id_for("Vivaldi.XZTTKVPR7OU6S6FGTKA6S5FOHM"),
            "vivaldi-xzttkvpr7ou6s6fgtka6s5fohm"
        );
        assert_eq!(
            id_for("firefox-308046b0af4a39cb"),
            "firefox-308046b0af4a39cb"
        );
        assert_eq!(id_for("Brave"), "brave");
    }

    /// The same scheme reaches both systems: what Windows applies to a registry key, macOS
    /// applies to a bundle identifier, and 1.x wrote exactly these into its rules there.
    #[test]
    fn a_bundle_identifier_yields_the_id_1_x_wrote_on_a_mac() {
        assert_eq!(id_for("com.apple.Safari"), "com-apple-safari");
        assert_eq!(id_for("org.mozilla.firefox"), "org-mozilla-firefox");
        assert_eq!(id_for("com.vivaldi.Vivaldi"), "com-vivaldi-vivaldi");
        assert_eq!(id_for("com.google.Chrome"), "com-google-chrome");
    }

    #[test]
    fn a_chrome_shaped_state_follows_profiles_order_and_carries_colors() {
        let dir = user_data_with(&json!({"profile": {
            "profiles_order": ["Profile 1", "Default"],
            "info_cache": {
                "Default": {"name": "Alpha", "profile_color_seed": -5715974},
                "Profile 1": {"name": "Zeta", "profile_color_seed": -5715974}
            }
        }}));
        let found = chromium_profiles_at(dir.path());

        assert_eq!(ids(&found), vec!["Profile 1", "Default"]);
        assert!(found.profiles.iter().all(|p| !p.is_default));
        assert_eq!(found.profiles[0].color.as_deref(), Some("#a8c7fa"));
        assert_eq!(found.profiles[1].color.as_deref(), Some("#a8c7fa"));
        assert_eq!(
            found.profiles[0].args,
            vec![
                "--profile-directory=Profile 1".to_owned(),
                "--ignore-profile-directory-if-not-exists".to_owned()
            ]
        );
        assert_eq!(found.sources, vec![dir.path().join("Local State")]);
    }

    #[test]
    fn an_edge_shaped_state_has_no_color_and_puts_last_used_first() {
        let dir = user_data_with(&json!({"profile": {
            "last_used": "Profile 2",
            "profiles_order": ["Default", "Profile 2"],
            "info_cache": {
                "Default": {"name": "Work"},
                "Profile 2": {"name": "Home"}
            }
        }}));
        let found = chromium_profiles_at(dir.path());

        assert_eq!(ids(&found), vec!["Profile 2", "Default"]);
        assert!(found.profiles.iter().all(|p| p.color.is_none()));
    }

    #[test]
    fn ephemeral_guest_and_system_profiles_are_not_returned() {
        let dir = user_data_with(&json!({"profile": {"info_cache": {
            "Default": {"name": "Me"},
            "Profile 9": {"name": "Temp", "is_ephemeral": true},
            "Profile 8": {"name": "Kept", "is_ephemeral": false},
            "Guest Profile": {"name": "Guest"},
            "guest profile": {"name": "guest"},
            "SYSTEM PROFILE": {"name": "system"},
            "System Profile": {"name": "System"}
        }}}));
        let found = chromium_profiles_at(dir.path());

        assert_eq!(ids(&found), vec!["Profile 8", "Default"]);
    }

    #[test]
    fn the_account_picture_is_used_only_when_asked_for_and_present() {
        let dir = user_data_with(&json!({"profile": {"info_cache": {
            "Default": {"name": "A", "use_gaia_picture": true},
            "Profile 1": {"name": "B", "use_gaia_picture": true},
            "Profile 2": {"name": "C", "use_gaia_picture": false},
            "Profile 3": {"name": "D"}
        }}}));
        touch(
            &dir.path()
                .join("Default")
                .join("Google Profile Picture.png"),
        );
        touch(
            &dir.path()
                .join("Profile 2")
                .join("Google Profile Picture.png"),
        );
        touch(
            &dir.path()
                .join("Profile 3")
                .join("Google Profile Picture.png"),
        );
        let found = chromium_profiles_at(dir.path());
        let picture = |id: &str| {
            found
                .profiles
                .iter()
                .find(|p| p.id == id)
                .unwrap()
                .picture
                .clone()
        };

        let shown = picture("Default").expect("present and asked for");
        assert!(shown.ends_with("Google Profile Picture.png"), "{shown}");
        assert!(Path::new(&shown).starts_with(dir.path().join("Default")));
        assert_eq!(picture("Profile 1"), None, "asked for but missing");
        assert_eq!(picture("Profile 2"), None, "present but switched off");
        assert_eq!(picture("Profile 3"), None, "present but never asked for");
    }

    #[test]
    fn a_red_seed_on_a_profile_found_later_is_the_browser_s_own_color() {
        let dir = user_data_with(&json!({"profile": {"info_cache": {
            "Default": {"name": "Personal", "profile_color_seed": -14310915}
        }}}));
        let first = chromium_profiles_at(dir.path());
        assert_eq!(first.profiles.len(), 1);

        fs::write(
            dir.path().join("Local State"),
            json!({"profile": {"info_cache": {
                "Default": {"name": "Personal", "profile_color_seed": -14310915},
                "Profile 2": {"name": "Recien-creado", "profile_color_seed": -65536}
            }}})
            .to_string(),
        )
        .unwrap();
        let again = chromium_profiles_at(dir.path());

        let red = again.profiles.iter().find(|p| p.id == "Profile 2").unwrap();
        assert_eq!(red.color.as_deref(), Some("#ff0000"));
    }

    #[test]
    fn an_account_picture_that_does_not_decode_is_no_picture() {
        let dir = user_data_with(&json!({"profile": {"info_cache": {
            "Default": {"name": "A", "use_gaia_picture": true, "profile_color_seed": -65536},
            "Profile 1": {"name": "B", "use_gaia_picture": true},
            "Profile 2": {"name": "C", "use_gaia_picture": true}
        }}}));
        let photo = |id: &str| dir.path().join(id).join("Google Profile Picture.png");
        for id in ["Default", "Profile 1", "Profile 2"] {
            fs::create_dir_all(dir.path().join(id)).unwrap();
        }
        fs::write(photo("Default"), b"").unwrap();
        fs::write(photo("Profile 1"), &crate::picture::ONE_RED_PIXEL[..40]).unwrap();
        fs::write(photo("Profile 2"), crate::picture::ONE_RED_PIXEL).unwrap();
        let found = chromium_profiles_at(dir.path());
        let of = |id: &str| found.profiles.iter().find(|p| p.id == id).unwrap();

        assert_eq!(of("Default").picture, None);
        assert_eq!(of("Default").color.as_deref(), Some("#ff0000"));
        assert_eq!(of("Profile 1").picture, None);
        assert!(of("Profile 2").picture.is_some());
    }

    #[test]
    fn a_custom_picture_name_is_used_and_a_hostile_one_is_not() {
        let dir = user_data_with(&json!({"profile": {"info_cache": {
            "Default": {"use_gaia_picture": true, "gaia_picture_file_name": "me.png"},
            "Profile 1": {"use_gaia_picture": true, "gaia_picture_file_name": "../x.png"},
            "Profile 2": {"use_gaia_picture": true, "gaia_picture_file_name": "  "}
        }}}));
        touch(&dir.path().join("Default").join("me.png"));
        touch(&dir.path().join("x.png"));
        touch(
            &dir.path()
                .join("Profile 2")
                .join("Google Profile Picture.png"),
        );
        let found = chromium_profiles_at(dir.path());

        let pic = |i: usize| found.profiles[i].picture.as_deref();
        assert!(pic(0).unwrap().ends_with("me.png"));
        assert_eq!(pic(1), None);
        assert!(pic(2).unwrap().ends_with("Google Profile Picture.png"));
    }

    #[test]
    fn the_missing_directory_flag_goes_only_to_the_families_that_honour_it() {
        let flag = "--ignore-profile-directory-if-not-exists".to_owned();
        let args = |path: &str| super::launch_args(Path::new(path), "Profile 1");
        for honoured in [
            r"C:\Users\a\AppData\Local\Google\Chrome\User Data",
            r"C:\Users\a\AppData\Local\Microsoft\Edge\User Data",
            r"C:\Users\a\AppData\Local\BraveSoftware\Brave-Browser\User Data",
            r"C:\Users\a\AppData\Local\Vivaldi\User Data",
            "/home/a/.config/google-chrome",
            "/home/a/.config/vivaldi",
            "/Users/a/Library/Application Support/BraveSoftware/Brave-Browser",
        ] {
            assert_eq!(
                args(honoured),
                vec!["--profile-directory=Profile 1".to_owned(), flag.clone()],
                "{honoured}"
            );
        }
        assert_eq!(
            args("/home/opera/.config/google-chrome").len(),
            2,
            "a user called opera is not Opera"
        );
        for opera in [
            "/home/a/.config/opera",
            "/home/a/.config/opera-beta",
            "/Users/a/Library/Application Support/com.operasoftware.Opera",
            "/Users/a/Library/Application Support/com.operasoftware.OperaGX",
            "C:/Users/a/AppData/Roaming/Opera Software/Opera Stable",
            "C:/Users/a/AppData/Roaming/Opera Software/Opera GX Stable",
        ] {
            assert_eq!(
                args(opera),
                vec!["--profile-directory=Profile 1".to_owned()],
                "{opera}"
            );
        }
    }

    #[test]
    fn a_profile_read_from_disk_carries_the_flag_by_family() {
        for (home, expected) in [("Chrome", 2), ("Opera Software", 1)] {
            let dir =
                user_data_with(&json!({"profile": {"info_cache": {"Default": {"name": "A"}}}}));
            let root = dir.path().join(home);
            std::fs::create_dir_all(&root).unwrap();
            std::fs::copy(dir.path().join("Local State"), root.join("Local State")).unwrap();
            let found = chromium_profiles_at(&root);
            assert_eq!(found.profiles[0].args.len(), expected, "{home}");
        }
    }

    #[test]
    fn an_opera_shaped_profile_is_named_by_its_folder_with_no_color_or_picture() {
        let dir = user_data_with(&json!({"profile": {"info_cache": {
            "Default": {"name": ""}
        }}}));
        let found = chromium_profiles_at(dir.path());

        assert_eq!(found.profiles.len(), 1);
        assert_eq!(found.profiles[0].name, "Default");
        assert_eq!(found.profiles[0].color, None);
        assert_eq!(found.profiles[0].picture, None);
    }

    #[test]
    fn a_name_made_of_blanks_falls_back_to_the_folder_and_names_are_trimmed() {
        let dir = user_data_with(&json!({"profile": {"info_cache": {
            "Default": {"name": "   "},
            "Profile 1": {"name": "  Mia  "}
        }}}));
        let found = chromium_profiles_at(dir.path());

        let names: Vec<&str> = found.profiles.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, vec!["Default", "Mia"]);
    }

    #[test]
    fn a_folder_key_that_is_not_a_plain_file_name_is_skipped() {
        let dir = user_data_with(&json!({"profile": {"info_cache": {
            "Default": {"name": "Fine"},
            "../evil": {"name": "Evil"},
            "a/b": {"name": "Nested"},
            "a\\b": {"name": "Windows"},
            "C:x": {"name": "Drive"},
            "..": {"name": "Up"}
        }}}));
        let found = chromium_profiles_at(dir.path());

        assert_eq!(ids(&found), vec!["Default"]);
    }

    #[test]
    fn a_missing_or_broken_local_state_yields_no_profiles_but_names_its_source() {
        let empty = tempfile::tempdir().unwrap();
        let broken = tempfile::tempdir().unwrap();
        fs::write(broken.path().join("Local State"), "{ not json").unwrap();
        let bare = user_data_with(&json!({"profile": {}}));
        let list = user_data_with(&json!({"profile": {"info_cache": []}}));

        for dir in [&empty, &broken, &bare, &list] {
            let found = chromium_profiles_at(dir.path());
            assert!(found.profiles.is_empty());
            assert_eq!(found.sources, vec![dir.path().join("Local State")]);
        }
    }

    #[test]
    fn a_color_seed_is_read_as_signed_or_unsigned_argb_and_nothing_else() {
        let hex = |v: serde_json::Value| argb_to_hex(&v);

        assert_eq!(hex(json!(-5715974)).as_deref(), Some("#a8c7fa"));
        assert_eq!(hex(json!(-65536)).as_deref(), Some("#ff0000"));
        assert_eq!(hex(json!(4294901760u32)).as_deref(), Some("#ff0000"));
        assert_eq!(hex(json!(-16711936)).as_deref(), Some("#00ff00"));
        assert_eq!(hex(json!(-16776961)).as_deref(), Some("#0000ff"));
        assert_eq!(hex(json!(-1)).as_deref(), Some("#ffffff"));
        assert_eq!(hex(json!(-2147483648i64)).as_deref(), Some("#000000"));
        assert_eq!(hex(json!(16711680)), None);
        assert_eq!(hex(json!(4279312947u32)).as_deref(), Some("#112233"));
        assert_eq!(hex(json!(0)), None);
        assert_eq!(hex(json!(1122867)), None);
        assert_eq!(hex(json!(-16777216)).as_deref(), Some("#000000"));
        assert_eq!(hex(json!(4294967295u32)).as_deref(), Some("#ffffff"));
        assert_eq!(hex(json!(4294967296u64)), None);
        assert_eq!(hex(json!(-2147483649i64)), None);
        assert_eq!(hex(json!(1.5)), None);
        assert_eq!(hex(json!("12345")), None);
        assert_eq!(hex(json!(null)), None);
    }

    #[test]
    fn a_last_used_that_points_at_nothing_shown_is_ignored() {
        let dir = user_data_with(&json!({"profile": {
            "last_used": "Profile 9",
            "profiles_order": ["Profile 2"],
            "info_cache": {
                "Default": {"name": "bravo"},
                "Profile 1": {"name": "Alpha"},
                "Profile 2": {"name": "Zulu"},
                "Profile 9": {"name": "Gone", "is_ephemeral": true}
            }
        }}));
        let found = chromium_profiles_at(dir.path());
        assert_eq!(ids(&found), vec!["Profile 2", "Profile 1", "Default"]);

        let unknown = user_data_with(&json!({"profile": {
            "last_used": "Nope",
            "info_cache": {"Default": {"name": "b"}, "Profile 1": {"name": "A"}}
        }}));
        assert_eq!(
            ids(&chromium_profiles_at(unknown.path())),
            vec!["Profile 1", "Default"]
        );
    }

    #[test]
    fn opera_keeps_its_profiles_under_roaming_whatever_the_slashes() {
        let roaming = Path::new(r"C:\Users\a\AppData\Roaming");
        let opera = Some(roaming.join("Opera Software").join("Opera Stable"));
        let gx = Some(roaming.join("Opera Software").join("Opera GX Stable"));

        for exe in [
            r"C:\Users\a\AppData\Local\Programs\Opera\opera.exe",
            r"C:\Users\a\AppData\Local\Programs\Opera\115.0.1\opera.exe",
            "C:/Users/a/AppData/Local/Programs/Opera/opera.exe",
        ] {
            assert_eq!(chromium_exception_on_windows(exe, roaming), opera, "{exe}");
        }
        for exe in [
            r"C:\Users\a\AppData\Local\Programs\Opera GX\opera.exe",
            "C:/Users/a/AppData/Local/Programs/Opera GX/opera.exe",
        ] {
            assert_eq!(chromium_exception_on_windows(exe, roaming), gx, "{exe}");
        }
    }

    #[test]
    fn opera_is_told_by_its_own_folder_or_the_version_folder_inside_it() {
        let roaming = Path::new(r"C:\Users\a\AppData\Roaming");
        let at = |product| Some(roaming.join("Opera Software").join(product));

        assert_eq!(
            chromium_exception_on_windows(r"C:\Program Files\Opera\launcher.exe", roaming),
            at("Opera Stable")
        );
        assert_eq!(
            chromium_exception_on_windows(
                r"C:\Users\a\AppData\Local\Programs\Opera GX\115.0.1\opera.exe",
                roaming
            ),
            at("Opera GX Stable")
        );
    }

    #[test]
    fn a_browser_that_is_not_opera_has_no_roaming_exception() {
        let roaming = Path::new(r"C:\Users\a\AppData\Roaming");

        for exe in [
            r"C:\Program Files\Google\Chrome\Application\chrome.exe",
            r"C:\Users\a\AppData\Local\Opera Software\launcher.exe",
            r"C:\Tools\operator\op.exe",
            r"C:\Users\Opera\AppData\Local\Google\Chrome\Application\chrome.exe",
            r"D:\tools\opera\chromium\chrome.exe",
            "opera.exe",
            r"D:\apps\opera\chrome.exe",
            r"D:\opera\2\chrome.exe",
            r"C:\Opera\\opera.exe",
        ] {
            assert_eq!(chromium_exception_on_windows(exe, roaming), None, "{exe}");
        }
    }

    #[test]
    fn a_bundle_id_finds_its_home_whatever_the_app_is_called() {
        for (id, home) in [
            ("com.google.Chrome", Some("Google/Chrome")),
            ("COM.GOOGLE.CHROME.CANARY", Some("Google/Chrome Canary")),
            ("  com.brave.browser  ", Some("BraveSoftware/Brave-Browser")),
            (
                "ru.yandex.desktop.yandex-browser",
                Some("Yandex/YandexBrowser"),
            ),
            ("net.imput.helium", Some("net.imput.helium")),
            ("com.naver.Whale", Some("Naver/Whale")),
            ("ai.perplexity.comet", Some("Comet")),
            ("company.thebrowser.dia", Some("Dia")),
            ("company.thebrowser.Browser", Some("Arc/User Data")),
            ("com.google.Chrome.extra", None),
            ("com.google", None),
            ("", None),
            ("org.mozilla.firefox", None),
        ] {
            assert_eq!(chromium_home_for_bundle_id(id), home, "{id:?}");
        }
    }

    #[test]
    fn a_linux_desktop_id_picks_the_most_specific_chromium_home() {
        for (words, home) in [
            ("google chrome canary", Some("google-chrome-canary")),
            ("google chrome", Some("google-chrome")),
            ("brave browser dev", Some("BraveSoftware/Brave-Browser-Dev")),
            ("brave origin", Some("BraveSoftware/Brave-Origin")),
            ("brave browser", Some("BraveSoftware/Brave-Browser")),
            ("com google chrome", Some("google-chrome")),
            ("com google chromedev", Some("google-chrome-unstable")),
            ("com brave browser", Some("BraveSoftware/Brave-Browser")),
            ("ru yandex browser", Some("yandex-browser")),
            ("net imput helium", Some("net.imput.helium")),
            ("com naver whale", Some("naver-whale")),
            ("microsoft edge beta", Some("microsoft-edge-beta")),
            ("opera developer", Some("opera-developer")),
            ("firefox", None),
            ("", None),
        ] {
            assert_eq!(chromium_home_on_linux(words), home, "{words:?}");
        }
    }

    fn two_profiles() -> serde_json::Value {
        json!({"profile": {"info_cache": {
            "Default": {"name": "Main"},
            "Profile 1": {"name": "Work"}
        }}})
    }

    fn data_at(dir: &Path) {
        fs::create_dir_all(dir).unwrap();
        fs::write(dir.join("Local State"), two_profiles().to_string()).unwrap();
    }

    fn typed(args: &[&str]) -> Vec<String> {
        args.iter().map(|a| (*a).to_owned()).collect()
    }

    fn exe_in(dir: &Path) -> String {
        dir.join("chrome.exe").to_str().unwrap().to_owned()
    }

    #[test]
    fn a_data_folder_beside_the_exe_gives_its_profiles_with_the_folder_in_their_arguments() {
        let tmp = tempfile::tempdir().unwrap();
        let folder = tmp.path().join("Chrome");
        let data = folder.join("User Data");
        data_at(&data);

        let found = hand_added_chromium_profiles(&exe_in(&folder), &[]).expect("found");

        assert_eq!(ids(&found), ["Default", "Profile 1"]);
        let dir_flag = format!("--user-data-dir={}", data.to_str().unwrap());
        for profile in &found.profiles {
            assert_eq!(
                profile.args,
                [
                    dir_flag.clone(),
                    format!("--profile-directory={}", profile.id),
                    "--ignore-profile-directory-if-not-exists".to_owned(),
                ]
            );
        }
    }

    #[test]
    fn the_application_layout_finds_the_data_folder_one_level_up() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("X");
        data_at(&root.join("User Data"));

        let found = hand_added_chromium_profiles(&exe_in(&root.join("Application")), &[]);

        let found = found.expect("found");
        assert_eq!(ids(&found), ["Default", "Profile 1"]);
        assert!(found.profiles[0].args[0].starts_with("--user-data-dir="));
        assert!(
            found.profiles[0]
                .args
                .contains(&"--ignore-profile-directory-if-not-exists".to_owned())
        );
    }

    #[test]
    fn a_folder_called_application_in_any_case_counts_for_the_layout() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("X");
        data_at(&root.join("User Data"));

        let found = hand_added_chromium_profiles(&exe_in(&root.join("APPLICATION")), &[]);

        assert!(found.is_some());
    }

    #[test]
    fn a_data_folder_above_a_folder_not_called_application_is_not_looked_at() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("X");
        data_at(&root.join("User Data"));

        assert!(hand_added_chromium_profiles(&exe_in(&root.join("bin")), &[]).is_none());
    }

    #[test]
    fn a_typed_user_data_dir_is_read_without_adding_another() {
        let tmp = tempfile::tempdir().unwrap();
        let elsewhere = tmp.path().join("elsewhere");
        data_at(&elsewhere);
        let exe = exe_in(&tmp.path().join("Chrome"));

        let one = typed(&[&format!("--user-data-dir={}", elsewhere.to_str().unwrap())]);
        let found = hand_added_chromium_profiles(&exe, &one).expect("found");
        assert_eq!(ids(&found), ["Default", "Profile 1"]);
        assert_eq!(found.profiles[0].args[0], "--profile-directory=Default");
    }

    #[test]
    fn a_user_data_dir_given_apart_from_its_value_is_not_read() {
        let tmp = tempfile::tempdir().unwrap();
        let folder = tmp.path().join("Chrome");
        data_at(&folder.join("User Data"));
        let elsewhere = tmp.path().join("elsewhere");
        data_at(&elsewhere);

        let apart = typed(&["--user-data-dir", elsewhere.to_str().unwrap()]);
        assert!(hand_added_chromium_profiles(&exe_in(&folder), &apart).is_none());
    }

    #[test]
    fn the_last_typed_user_data_dir_wins_whatever_its_prefix_or_case() {
        let tmp = tempfile::tempdir().unwrap();
        let elsewhere = tmp.path().join("elsewhere");
        data_at(&elsewhere);
        let exe = exe_in(&tmp.path().join("Chrome"));
        let args = typed(&[
            "--user-data-dir=relative",
            &format!("-USER-DATA-DIR={}", elsewhere.to_str().unwrap()),
        ]);

        assert!(hand_added_chromium_profiles(&exe, &args).is_some());
    }

    #[test]
    fn a_typed_user_data_dir_without_local_state_does_not_fall_back_to_the_exe_folder() {
        let tmp = tempfile::tempdir().unwrap();
        let folder = tmp.path().join("Chrome");
        data_at(&folder.join("User Data"));
        let empty = tmp.path().join("empty");
        fs::create_dir_all(&empty).unwrap();
        let args = typed(&[&format!("--user-data-dir={}", empty.to_str().unwrap())]);

        assert!(hand_added_chromium_profiles(&exe_in(&folder), &args).is_none());
    }

    #[test]
    fn a_hand_added_browser_that_already_picks_a_profile_gets_none() {
        let tmp = tempfile::tempdir().unwrap();
        let folder = tmp.path().join("Chrome");
        data_at(&folder.join("User Data"));

        let args = typed(&["--profile-directory=Default"]);

        assert!(hand_added_chromium_profiles(&exe_in(&folder), &args).is_none());
    }

    #[test]
    fn a_relative_or_blank_user_data_dir_gets_no_profiles() {
        let tmp = tempfile::tempdir().unwrap();
        let folder = tmp.path().join("Chrome");
        data_at(&folder.join("User Data"));
        let exe = exe_in(&folder);

        for args in [
            typed(&["--user-data-dir=User Data"]),
            typed(&["--user-data-dir="]),
            typed(&["--user-data-dir"]),
        ] {
            assert!(
                hand_added_chromium_profiles(&exe, &args).is_none(),
                "{args:?}"
            );
        }
    }

    #[test]
    fn a_network_exe_or_a_network_user_data_dir_is_never_read() {
        let tmp = tempfile::tempdir().unwrap();
        let args = typed(&[r"--user-data-dir=\\srv\share\data"]);

        assert!(hand_added_chromium_profiles(r"\\srv\share\chrome.exe", &[]).is_none());
        assert!(hand_added_chromium_profiles(&exe_in(tmp.path()), &args).is_none());
    }

    #[test]
    fn no_data_folder_anywhere_gives_no_profiles() {
        let tmp = tempfile::tempdir().unwrap();

        assert!(hand_added_chromium_profiles(&exe_in(tmp.path()), &[]).is_none());
    }
}
