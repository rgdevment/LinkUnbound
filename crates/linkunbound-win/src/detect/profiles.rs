use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

use linkunbound_core::{
    Browser, GeckoProfile, Profile, chromium_exception_on_windows, chromium_home_on_windows,
    chromium_profiles_at, gecko_profiles, is_remote,
};

#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Folders<'a> {
    pub local: Option<&'a Path>,
    pub roaming: Option<&'a Path>,
}

const GECKO: [(&str, &str); 5] = [
    ("firefox.exe", r"Mozilla\Firefox"),
    ("waterfox.exe", "Waterfox"),
    ("librewolf.exe", "librewolf"),
    ("zen.exe", "zen"),
    ("floorp.exe", "Floorp"),
];

const FIREFOX: &str = r"Mozilla\Firefox";
const SMALL_FILE: u64 = 64 * 1024;
const INI_LIMIT: u64 = 1024 * 1024;

fn file_name(exe: &str) -> String {
    exe.rsplit(['\\', '/'])
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase()
}

/// Tor Browser starts a `firefox.exe` of its own, and Mozilla's profiles are someone else's.
fn is_tor(exe: &str) -> bool {
    exe.replace('/', "\\")
        .to_ascii_lowercase()
        .split('\\')
        .any(|folder| folder == "tor browser")
}

fn gecko_home(exe: &str) -> Option<&'static str> {
    if is_tor(exe) {
        return None;
    }
    let file = file_name(exe);
    GECKO.iter().find(|(name, _)| *name == file).map(|g| g.1)
}

pub(super) fn install_hash(key_name: &str) -> Option<&str> {
    let (_, hash) = key_name.rsplit_once('-')?;
    (hash.len() == 16 && hash.bytes().all(|b| b.is_ascii_hexdigit())).then_some(hash)
}

fn read_capped(path: &Path, limit: u64) -> Option<String> {
    let mut bytes = Vec::new();
    File::open(path)
        .ok()?
        .take(limit + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    (bytes.len() as u64 <= limit).then(|| String::from_utf8_lossy(&bytes).into_owned())
}

fn channel_label(exe: &str) -> Option<&'static str> {
    if is_remote(exe) {
        return None;
    }
    let prefs = Path::new(exe)
        .parent()?
        .join(r"defaults\pref\channel-prefs.js");
    let text = read_capped(&prefs, SMALL_FILE)?;
    let channel = text.lines().find_map(|line| {
        let rest = line.trim().strip_prefix("pref(")?;
        let (name, value) = rest.split_once(',')?;
        (name.trim().trim_matches('"') == "app.update.channel").then(|| {
            value
                .trim()
                .trim_end_matches(';')
                .trim_end_matches(')')
                .trim()
                .trim_matches('"')
                .to_ascii_lowercase()
        })
    })?;
    match channel.as_str() {
        "esr" => Some("ESR"),
        "beta" => Some("Beta"),
        "aurora" => Some("Developer Edition"),
        "nightly" => Some("Nightly"),
        _ => None,
    }
}

fn name_the_channel(browser: &mut Browser) {
    let Some(label) = channel_label(&browser.exe) else {
        return;
    };
    if browser
        .name
        .to_ascii_lowercase()
        .contains(&label.to_ascii_lowercase())
    {
        return;
    }
    let former = std::mem::take(&mut browser.name);
    browser.name = format!("{former} {label}");
    browser.former_names.push(former);
}

fn from_gecko(profile: GeckoProfile) -> Profile {
    Profile {
        id: profile.id,
        name: profile.name,
        args: profile.args,
        color: profile.color,
        picture: profile.picture.and_then(|p| p.to_str().map(str::to_owned)),
        is_default: profile.is_default,
    }
}

fn give(browser: &mut Browser, mut profiles: Vec<Profile>, sources: Vec<PathBuf>) {
    profiles.sort_by_key(|p| !p.is_default);
    browser.profile_order = profiles.iter().map(|p| p.id.clone()).collect();
    browser.profiles = profiles;
    browser.profile_sources = sources;
}

fn give_gecko(browser: &mut Browser, root: &Path, hash: Option<&str>, default_known: bool) {
    let read = gecko_profiles(root, hash);
    let mut sources = read.sources;
    sources.extend(read.unreadable);
    let profiles = read
        .profiles
        .into_iter()
        .map(from_gecko)
        .map(|profile| Profile {
            is_default: profile.is_default && default_known,
            ..profile
        })
        .collect();
    give(browser, profiles, sources);
}

fn chromium_candidates(exe: &str, local: Option<&Path>) -> Vec<PathBuf> {
    let tidy = exe.replace('/', "\\");
    let folders: Vec<&str> = tidy.split('\\').collect();
    let Some(at) = folders
        .iter()
        .rposition(|f| f.eq_ignore_ascii_case("application"))
        .filter(|at| at + 1 < folders.len())
    else {
        return Vec::new();
    };
    let named = |f: &&str| !f.is_empty() && !f.ends_with(':');
    let mut candidates = Vec::new();
    if !is_remote(exe) && folders[..at].iter().any(named) {
        candidates.push(PathBuf::from(format!(
            "{}\\User Data",
            folders[..at].join("\\")
        )));
    }
    if let Some(local) = local {
        for depth in [2, 1] {
            let Some(from) = at.checked_sub(depth) else {
                continue;
            };
            let names = &folders[from..at];
            if from > 0 && names.iter().all(named) {
                candidates.push(local.join(names.join("\\")).join("User Data"));
            }
        }
    }
    candidates
}

fn chromium_user_data(exe: &str, folders: Folders) -> Option<PathBuf> {
    if let Some(dir) = folders
        .roaming
        .and_then(|roaming| chromium_exception_on_windows(exe, roaming))
    {
        return Some(dir);
    }
    chromium_candidates(exe, folders.local)
        .into_iter()
        .find(|dir| dir.join("Local State").is_file())
        .or_else(|| {
            Some(
                folders
                    .local?
                    .join(chromium_home_on_windows(exe)?)
                    .join("User Data"),
            )
        })
}

pub(super) fn of_desktop(browser: &mut Browser, key_name: &str, folders: Folders) {
    if let Some(home) = gecko_home(&browser.exe) {
        if home == FIREFOX {
            name_the_channel(browser);
        }
        if let Some(roaming) = folders.roaming {
            give_gecko(browser, &roaming.join(home), install_hash(key_name), true);
        }
        return;
    }
    if let Some(user_data) = chromium_user_data(&browser.exe, folders) {
        let read = chromium_profiles_at(&user_data);
        give(browser, read.profiles, read.sources);
    }
}

fn install_sections(root: &Path) -> Vec<String> {
    read_capped(&root.join("profiles.ini"), INI_LIMIT)
        .map(|text| {
            text.lines()
                .filter_map(|line| {
                    line.trim()
                        .strip_prefix("[Install")?
                        .strip_suffix(']')
                        .map(str::to_owned)
                })
                .collect()
        })
        .unwrap_or_default()
}

/// The Store's Firefox keeps its own copy unless desktop made `%APPDATA%` first; its install is the one no desktop key claims.
pub(super) fn of_packaged_firefox(
    browser: &mut Browser,
    family: &str,
    folders: Folders,
    claimed: &[String],
) {
    let own = folders.local.map(|local| {
        local
            .join("Packages")
            .join(family)
            .join(r"LocalCache\Roaming")
            .join(FIREFOX)
    });
    let shared = folders
        .roaming
        .map(|roaming| roaming.join(FIREFOX))
        .filter(|root| root.is_dir());
    let Some(root) = own
        .clone()
        .filter(|root| root.join("profiles.ini").is_file())
        .or(shared)
        .or(own)
    else {
        return;
    };
    let installs = install_sections(&root);
    let unclaimed: Vec<&String> = installs
        .iter()
        .filter(|hash| !claimed.iter().any(|c| c.eq_ignore_ascii_case(hash)))
        .collect();
    let hash = match unclaimed.as_slice() {
        [only] => Some(only.as_str()),
        _ => None,
    };
    give_gecko(browser, &root, hash, hash.is_some() || installs.is_empty());
}

pub(super) fn is_packaged_firefox(started_as: &str) -> bool {
    started_as.eq_ignore_ascii_case("firefox.exe")
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Scratch(PathBuf);

    impl Scratch {
        fn new(unique: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("lu-prof-{unique}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }

        fn install(&self, name: &str, channel: Option<&str>) -> Browser {
            let pref = self.0.join(r"defaults\pref");
            std::fs::create_dir_all(&pref).unwrap();
            if let Some(channel) = channel {
                let text = format!("pref(\"app.update.channel\", \"{channel}\");\n");
                std::fs::write(pref.join("channel-prefs.js"), text).unwrap();
            }
            Browser {
                name: name.to_owned(),
                exe: self.0.join("firefox.exe").to_str().unwrap().to_owned(),
                ..Default::default()
            }
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn the_install_hash_is_the_sixteen_hex_digits_after_the_last_dash() {
        assert_eq!(
            install_hash("Firefox Developer Edition-E7CF176E110C211B"),
            Some("E7CF176E110C211B")
        );
        assert_eq!(
            install_hash("Firefox-308046b0af4a39cb"),
            Some("308046b0af4a39cb")
        );
        assert_eq!(install_hash("FIREFOX.EXE"), None);
        assert_eq!(install_hash("Firefox-308046B0AF4A39C"), None);
        assert_eq!(install_hash("Firefox-308046B0AF4A39CBB"), None);
        assert_eq!(install_hash("Firefox-308046B0AF4A39CZ"), None);
    }

    #[test]
    fn a_gecko_home_is_found_by_the_program_in_any_case_and_tor_has_none() {
        assert_eq!(
            gecko_home(r"C:\Program Files\Mozilla Firefox\firefox.exe"),
            Some(r"Mozilla\Firefox")
        );
        assert_eq!(gecko_home(r"C:\Apps\FIREFOX.EXE"), Some(r"Mozilla\Firefox"));
        assert_eq!(
            gecko_home("D:/Apps/Waterfox/Waterfox.exe"),
            Some("Waterfox")
        );
        assert_eq!(gecko_home(r"C:\a\librewolf.exe"), Some("librewolf"));
        assert_eq!(gecko_home(r"C:\a\zen.exe"), Some("zen"));
        assert_eq!(gecko_home(r"C:\a\floorp.exe"), Some("Floorp"));
        assert_eq!(gecko_home(r"C:\a\chrome.exe"), None);
        assert_eq!(gecko_home(r"D:\Tor Browser\Browser\firefox.exe"), None);
        assert_eq!(gecko_home(r"D:\TOR BROWSER\Browser\FIREFOX.EXE"), None);
    }

    #[test]
    fn chromium_data_is_looked_for_beside_then_under_two_folders_then_one() {
        let local = Path::new(r"C:\Local");
        let exe = r"C:\Apps\Google\Chrome\Application\chrome.exe";
        assert_eq!(
            chromium_candidates(exe, Some(local)),
            [
                PathBuf::from(r"C:\Apps\Google\Chrome\User Data"),
                local.join(r"Google\Chrome\User Data"),
                local.join(r"Chrome\User Data"),
            ]
        );
        assert_eq!(chromium_candidates(exe, None).len(), 1);
    }

    #[test]
    fn a_drive_is_never_taken_for_a_vendor() {
        let local = Path::new(r"C:\Local");
        assert_eq!(
            chromium_candidates(r"C:\Chrome\Application\chrome.exe", Some(local)),
            [
                PathBuf::from(r"C:\Chrome\User Data"),
                local.join(r"Chrome\User Data"),
            ]
        );
        assert_eq!(
            chromium_candidates(r"C:\Application\chrome.exe", Some(local)),
            Vec::<PathBuf>::new()
        );
    }

    #[test]
    fn a_network_program_gets_no_candidate_beside_it() {
        let local = Path::new(r"C:\Local");
        assert_eq!(
            chromium_candidates(r"\\srv\share\Chrome\Application\chrome.exe", Some(local)),
            [
                local.join(r"share\Chrome\User Data"),
                local.join(r"Chrome\User Data"),
            ]
        );
    }

    #[test]
    fn without_an_application_folder_there_is_nowhere_to_look() {
        let local = Path::new(r"C:\Local");
        assert!(chromium_candidates(r"C:\Apps\Chrome\chrome.exe", Some(local)).is_empty());
        assert!(chromium_candidates(r"C:\Apps\Chrome\Application", Some(local)).is_empty());
    }

    #[test]
    fn an_esr_install_is_named_for_its_channel_and_remembers_its_old_name() {
        let scratch = Scratch::new("esr");
        let mut browser = scratch.install("Mozilla Firefox", Some("esr"));
        name_the_channel(&mut browser);
        assert_eq!(browser.name, "Mozilla Firefox ESR");
        assert_eq!(browser.former_names, ["Mozilla Firefox"]);
    }

    #[test]
    fn the_release_channel_leaves_the_name_alone() {
        let scratch = Scratch::new("release");
        let mut browser = scratch.install("Mozilla Firefox", Some("release"));
        name_the_channel(&mut browser);
        assert_eq!(browser.name, "Mozilla Firefox");
        assert!(browser.former_names.is_empty());
    }

    #[test]
    fn a_name_that_already_says_its_channel_is_not_changed() {
        let scratch = Scratch::new("aurora");
        let mut browser = scratch.install("Firefox Developer Edition", Some("aurora"));
        name_the_channel(&mut browser);
        assert_eq!(browser.name, "Firefox Developer Edition");
        assert!(browser.former_names.is_empty());
    }

    #[test]
    fn an_install_without_a_channel_file_keeps_its_name() {
        let scratch = Scratch::new("no-file");
        let mut browser = scratch.install("Mozilla Firefox", None);
        name_the_channel(&mut browser);
        assert_eq!(browser.name, "Mozilla Firefox");
        assert!(browser.former_names.is_empty());
    }
}
