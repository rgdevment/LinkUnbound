use linkunbound_core::{Profile, chromium_home_on_linux, chromium_profiles_at, gecko_profiles};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Packaged<'a> {
    Native,
    Flatpak(&'a str),
    Snap(&'a str),
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Found {
    pub profiles: Vec<Profile>,
    pub sources: Vec<PathBuf>,
    pub seed: Vec<String>,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Homes<'a> {
    pub home: Option<&'a Path>,
    pub config: Option<&'a Path>,
}

/// A channel the table does not know would otherwise read, and on launch fill, the stable one's.
const CHANNELS: [(&str, &[&str]); 7] = [
    ("canary", &["canary"]),
    ("beta", &["beta"]),
    ("dev", &["dev", "unstable"]),
    ("unstable", &["unstable"]),
    ("nightly", &["nightly"]),
    ("snapshot", &["snapshot"]),
    ("developer", &["developer"]),
];

/// Firefox 147 moved to the XDG folder but keeps the old one where it exists: the old one first.
#[rustfmt::skip]
const GECKO: [(&str, &str, Option<&str>); 5] = [
    ("librewolf", ".librewolf", Some("librewolf/librewolf")),
    ("waterfox", ".waterfox", None),
    ("floorp", ".floorp", None),
    ("zen", ".zen", Some("zen")),
    ("firefox", ".mozilla/firefox", Some("mozilla/firefox")),
];

const NOT_GECKO_PROFILES: [&str; 4] = ["tor", "torbrowser", "mullvad", "thunderbird"];

/// The desktop id names the browser first; its program, for an entry named otherwise.
pub(crate) fn of(
    id_words: &[&str],
    program_words: &[&str],
    packaged: Packaged,
    homes: Homes,
) -> Found {
    if id_words
        .iter()
        .chain(program_words)
        .any(|w| NOT_GECKO_PROFILES.contains(w))
    {
        return Found::default();
    }
    for words in [id_words, program_words] {
        if let Some(dir) = chromium_dir(words) {
            return chromium(dir, packaged, homes);
        }
        if let Some((dot, xdg)) = gecko_dirs(words) {
            return gecko(dot, xdg, packaged, homes);
        }
    }
    Found::default()
}

fn chromium_dir(words: &[&str]) -> Option<&'static str> {
    let dir = chromium_home_on_linux(&words.join(" "))?;
    let folder = dir.to_ascii_lowercase();
    let same_channel = CHANNELS.iter().all(|(channel, held_as)| {
        let named = words.iter().any(|w| w.ends_with(channel));
        !named || held_as.iter().any(|h| folder.contains(h))
    });
    same_channel.then_some(dir)
}

fn gecko_dirs(words: &[&str]) -> Option<(&'static str, Option<&'static str>)> {
    GECKO
        .iter()
        .find(|(marker, _, _)| words.contains(marker))
        .map(|(_, dot, xdg)| (*dot, *xdg))
}

fn chromium(dir: &str, packaged: Packaged, homes: Homes) -> Found {
    let mut candidates: Vec<PathBuf> = Vec::new();
    match (packaged, homes.home) {
        (Packaged::Flatpak(app), Some(home)) => {
            candidates.push(home.join(".var/app").join(app).join("config").join(dir));
        }
        (Packaged::Snap(snap), Some(home)) => {
            let snap = home.join("snap").join(snap);
            candidates.push(snap.join("common").join(dir));
            candidates.push(snap.join("current/.config").join(dir));
        }
        (Packaged::Native, _) => candidates.extend(homes.config.map(|c| c.join(dir))),
        _ => {}
    }
    let Some(home) = candidates
        .iter()
        .find(|home| home.join("Local State").is_file())
    else {
        return nothing_yet(candidates.iter().map(|c| c.join("Local State")));
    };
    let read = chromium_profiles_at(home);
    Found {
        seed: read.profiles.iter().map(|p| p.id.clone()).collect(),
        profiles: read.profiles,
        sources: read.sources,
    }
}

fn gecko(dot: &str, xdg: Option<&str>, packaged: Packaged, homes: Homes) -> Found {
    let mut candidates: Vec<PathBuf> = Vec::new();
    match (packaged, homes.home) {
        (Packaged::Flatpak(app), Some(home)) => {
            let sandbox = home.join(".var/app").join(app);
            candidates.push(sandbox.join(dot));
            candidates.extend(xdg.map(|x| sandbox.join("config").join(x)));
        }
        // The Firefox snap runs with its common folder as its home.
        (Packaged::Snap(snap), Some(home)) => {
            let common = home.join("snap").join(snap).join("common");
            candidates.push(common.join(dot));
            candidates.extend(xdg.map(|x| common.join(".config").join(x)));
        }
        (Packaged::Native, home) => {
            candidates.extend(home.map(|h| h.join(dot)));
            candidates.extend(xdg.and_then(|x| homes.config.map(|c| c.join(x))));
        }
        _ => {}
    }
    // Like Firefox 147, the old folder wins while it exists, even before it holds a profile.
    let Some(root) = candidates.iter().find(|root| root.is_dir()) else {
        return nothing_yet(candidates.iter().map(|c| c.join("profiles.ini")));
    };
    // Without the install's hash, `Default=1` or the only install names the default.
    let read = gecko_profiles(root, None);
    let mut profiles: Vec<Profile> = read
        .profiles
        .into_iter()
        .map(|p| Profile {
            id: p.id,
            name: p.name,
            args: p.args,
            color: p.color,
            picture: p.picture.and_then(|path| path.to_str().map(str::to_owned)),
            is_default: p.is_default,
        })
        .collect();
    profiles.sort_by_key(|p| !p.is_default);
    Found {
        seed: profiles.iter().map(|p| p.id.clone()).collect(),
        profiles,
        sources: read.sources,
    }
}

fn nothing_yet(sources: impl Iterator<Item = PathBuf>) -> Found {
    Found {
        sources: sources.collect(),
        ..Found::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STATE: &str =
        r#"{"profile":{"info_cache":{"Profile 1":{"name":"Work"},"Default":{"name":"Personal"}}}}"#;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "linkunbound-linux-profiles-{name}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a scratch directory");
        dir
    }

    fn write(root: &Path, relative: &str, text: &str) {
        let path = root.join(relative);
        std::fs::create_dir_all(path.parent().expect("a parent")).expect("a directory");
        std::fs::write(path, text).expect("a file");
    }

    fn gecko_root(root: &Path, relative: &str, entries: &[(&str, &str, bool)]) {
        let mut ini = String::from("[General]\nStartWithLastProfile=1\nVersion=2\n\n");
        for (number, (name, path, default)) in entries.iter().enumerate() {
            std::fs::create_dir_all(root.join(relative).join(path)).expect("a profile folder");
            ini.push_str(&format!(
                "[Profile{number}]\nName={name}\nIsRelative=1\nPath={path}\n"
            ));
            if *default {
                ini.push_str("Default=1\n");
            }
            ini.push('\n');
        }
        write(root, &format!("{relative}/profiles.ini"), &ini);
    }

    fn lone_profile(root: &Path, relative: &str) {
        gecko_root(root, relative, &[("Main", "main.default", false)]);
    }

    fn read(root: &Path, id: &[&str], program: &[&str], packaged: Packaged) -> Found {
        let home = root.join("home");
        let config = root.join("home/.config");
        of(
            id,
            program,
            packaged,
            Homes {
                home: Some(&home),
                config: Some(&config),
            },
        )
    }

    fn names(found: &Found) -> Vec<&str> {
        found.profiles.iter().map(|p| p.name.as_str()).collect()
    }

    fn ids(found: &Found) -> Vec<&str> {
        found.profiles.iter().map(|p| p.id.as_str()).collect()
    }

    fn strings(words: &[&str]) -> Vec<String> {
        words.iter().map(|w| (*w).to_owned()).collect()
    }

    #[test]
    fn a_native_firefox_lists_its_profiles_with_the_default_first() {
        let root = scratch("firefox-native");
        gecko_root(
            &root,
            "home/.mozilla/firefox",
            &[
                ("Alpha", "a1.alpha", false),
                ("Zeta", "z1.zeta", true),
                ("Mid", "m1.mid", false),
            ],
        );
        let found = read(&root, &["firefox"], &[], Packaged::Native);
        assert_eq!(names(&found), ["Zeta", "Alpha", "Mid"]);
        assert!(found.profiles[0].is_default);
        assert!(!found.profiles[1].is_default);
        assert_eq!(found.profiles[0].args, strings(&["-P", "Zeta"]));
        assert_eq!(found.seed, strings(&["z1.zeta", "a1.alpha", "m1.mid"]));
        assert_eq!(
            found.sources,
            vec![root.join("home/.mozilla/firefox/profiles.ini")]
        );
    }

    #[test]
    fn a_firefox_without_a_marked_default_keeps_the_name_order() {
        let root = scratch("firefox-no-default");
        gecko_root(
            &root,
            "home/.mozilla/firefox",
            &[("Zeta", "z1.zeta", false), ("Alpha", "a1.alpha", false)],
        );
        let found = read(&root, &["org", "mozilla", "firefox"], &[], Packaged::Native);
        assert_eq!(names(&found), ["Alpha", "Zeta"]);
        assert!(found.profiles.iter().all(|p| !p.is_default));
        assert_eq!(found.seed, strings(&["a1.alpha", "z1.zeta"]));
    }

    #[test]
    fn a_profile_whose_folder_is_missing_is_not_listed() {
        let root = scratch("firefox-missing-folder");
        gecko_root(
            &root,
            "home/.mozilla/firefox",
            &[("Here", "here.default", false)],
        );
        let ini = root.join("home/.mozilla/firefox/profiles.ini");
        let mut text = std::fs::read_to_string(&ini).expect("the ini");
        text.push_str("[Profile9]\nName=Gone\nIsRelative=1\nPath=gone.default\n");
        std::fs::write(&ini, text).expect("the ini");
        let found = read(&root, &["firefox"], &[], Packaged::Native);
        assert_eq!(names(&found), ["Here"]);
    }

    #[test]
    fn firefox_147_reads_the_xdg_folder_when_it_is_the_only_one() {
        let root = scratch("firefox-xdg");
        gecko_root(
            &root,
            "home/.config/mozilla/firefox",
            &[("Xdg", "x1.xdg", true)],
        );
        let found = read(&root, &["firefox"], &[], Packaged::Native);
        assert_eq!(names(&found), ["Xdg"]);
        assert_eq!(
            found.sources,
            vec![root.join("home/.config/mozilla/firefox/profiles.ini")]
        );
    }

    #[test]
    fn the_classic_firefox_folder_wins_over_the_xdg_one() {
        let root = scratch("firefox-both");
        gecko_root(
            &root,
            "home/.config/mozilla/firefox",
            &[("Xdg", "x1.xdg", true)],
        );
        gecko_root(
            &root,
            "home/.mozilla/firefox",
            &[("Classic", "c1.classic", true)],
        );
        let found = read(&root, &["firefox"], &[], Packaged::Native);
        assert_eq!(names(&found), ["Classic"]);
    }

    #[test]
    fn the_profile_manager_store_is_among_the_sources() {
        let root = scratch("firefox-store");
        std::fs::create_dir_all(root.join("home/.mozilla/firefox/Profiles/a")).expect("a profile");
        write(
            &root,
            "home/.mozilla/firefox/profiles.ini",
            "[Profile0]
Name=a
IsRelative=1
Path=Profiles/a
StoreID=1a2b3c4d
",
        );
        let found = read(&root, &["firefox"], &[], Packaged::Native);
        assert!(
            found
                .sources
                .contains(&root.join("home/.mozilla/firefox/Profile Groups/1a2b3c4d.sqlite"))
        );
    }

    #[test]
    fn an_empty_classic_firefox_folder_still_wins_over_the_xdg_one() {
        let root = scratch("firefox-empty-classic");
        gecko_root(
            &root,
            "home/.config/mozilla/firefox",
            &[("Xdg", "x1.xdg", true)],
        );
        std::fs::create_dir_all(root.join("home/.mozilla/firefox")).expect("the old folder");
        let found = read(&root, &["firefox"], &[], Packaged::Native);
        assert!(found.profiles.is_empty());
        assert_eq!(
            found.sources,
            vec![root.join("home/.mozilla/firefox/profiles.ini")]
        );
    }

    #[test]
    fn a_flatpak_firefox_reads_its_sandbox() {
        let root = scratch("firefox-flatpak");
        lone_profile(&root, "home/.var/app/org.mozilla.firefox/.mozilla/firefox");
        let found = read(
            &root,
            &["org", "mozilla", "firefox"],
            &[],
            Packaged::Flatpak("org.mozilla.firefox"),
        );
        assert_eq!(names(&found), ["Main"]);
    }

    #[test]
    fn a_flatpak_firefox_reads_the_xdg_folder_of_its_sandbox() {
        let root = scratch("firefox-flatpak-xdg");
        lone_profile(
            &root,
            "home/.var/app/org.mozilla.firefox/config/mozilla/firefox",
        );
        let found = read(
            &root,
            &["org", "mozilla", "firefox"],
            &[],
            Packaged::Flatpak("org.mozilla.firefox"),
        );
        assert_eq!(names(&found), ["Main"]);
    }

    #[test]
    fn a_flatpak_firefox_never_reads_the_native_folder() {
        let root = scratch("firefox-flatpak-native");
        lone_profile(&root, "home/.mozilla/firefox");
        lone_profile(&root, "home/.config/mozilla/firefox");
        let found = read(
            &root,
            &["org", "mozilla", "firefox"],
            &[],
            Packaged::Flatpak("org.mozilla.firefox"),
        );
        assert!(found.profiles.is_empty());
        assert!(found.seed.is_empty());
        assert!(
            found
                .sources
                .iter()
                .all(|s| s.starts_with(root.join("home/.var/app/org.mozilla.firefox")))
        );
    }

    #[test]
    fn a_snap_firefox_reads_its_common_folder() {
        let root = scratch("firefox-snap");
        lone_profile(&root, "home/snap/firefox/common/.mozilla/firefox");
        let found = read(&root, &["firefox"], &[], Packaged::Snap("firefox"));
        assert_eq!(names(&found), ["Main"]);
    }

    #[test]
    fn a_snap_firefox_never_reads_the_native_folder() {
        let root = scratch("firefox-snap-native");
        lone_profile(&root, "home/.mozilla/firefox");
        let found = read(&root, &["firefox"], &[], Packaged::Snap("firefox"));
        assert!(found.profiles.is_empty());
    }

    #[test]
    fn zen_is_read_from_its_dot_folder_and_its_flatpak_sandbox() {
        let words = ["app", "zen", "browser", "zen"];
        let native = scratch("zen-native");
        lone_profile(&native, "home/.zen");
        assert_eq!(
            names(&read(&native, &words, &[], Packaged::Native)),
            ["Main"]
        );
        let flatpak = scratch("zen-flatpak");
        lone_profile(&flatpak, "home/.var/app/app.zen_browser.zen/.zen");
        let found = read(
            &flatpak,
            &words,
            &[],
            Packaged::Flatpak("app.zen_browser.zen"),
        );
        assert_eq!(names(&found), ["Main"]);
    }

    #[test]
    fn librewolf_is_read_from_its_dot_folder_and_its_xdg_folder() {
        let dot = scratch("librewolf-dot");
        lone_profile(&dot, "home/.librewolf");
        assert_eq!(
            names(&read(&dot, &["librewolf"], &[], Packaged::Native)),
            ["Main"]
        );
        let xdg = scratch("librewolf-xdg");
        lone_profile(&xdg, "home/.config/librewolf/librewolf");
        assert_eq!(
            names(&read(&xdg, &["librewolf"], &[], Packaged::Native)),
            ["Main"]
        );
    }

    #[test]
    fn waterfox_and_floorp_are_read_from_their_dot_folders() {
        let waterfox = scratch("waterfox");
        lone_profile(&waterfox, "home/.waterfox");
        let found = read(
            &waterfox,
            &["net", "waterfox", "waterfox"],
            &[],
            Packaged::Native,
        );
        assert_eq!(names(&found), ["Main"]);
        let floorp = scratch("floorp");
        lone_profile(&floorp, "home/.floorp");
        let found = read(&floorp, &["one", "ablaze", "floorp"], &[], Packaged::Native);
        assert_eq!(names(&found), ["Main"]);
    }

    #[test]
    fn a_browser_named_otherwise_is_found_by_its_program() {
        let root = scratch("program-words");
        lone_profile(&root, "home/.mozilla/firefox");
        let found = read(&root, &["my", "web"], &["firefox"], Packaged::Native);
        assert_eq!(names(&found), ["Main"]);
    }

    #[test]
    fn the_id_words_win_over_the_program_words() {
        let root = scratch("id-over-program");
        lone_profile(&root, "home/.librewolf");
        lone_profile(&root, "home/.mozilla/firefox");
        let found = read(&root, &["librewolf"], &["firefox"], Packaged::Native);
        assert_eq!(
            found.sources,
            vec![root.join("home/.librewolf/profiles.ini")]
        );
    }

    #[test]
    fn tor_and_mullvad_have_no_profiles_even_with_a_firefox_folder() {
        let root = scratch("not-gecko");
        lone_profile(&root, "home/.mozilla/firefox");
        for (id, program) in [
            (&["org", "torproject", "torbrowser"][..], &["firefox"][..]),
            (&["tor", "browser"], &[]),
            (&["mullvad", "browser"], &["firefox"]),
            (&["my", "web"], &["mullvad", "firefox"]),
        ] {
            assert_eq!(
                read(&root, id, program, Packaged::Native),
                Found::default(),
                "{id:?}"
            );
        }
    }

    #[test]
    fn zen_must_be_a_whole_word() {
        let root = scratch("zen-word");
        lone_profile(&root, "home/.zen");
        let found = read(&root, &["citizen"], &[], Packaged::Native);
        assert_eq!(found, Found::default());
    }

    #[test]
    fn nothing_on_disk_gives_every_candidate_file_as_a_source() {
        let root = scratch("firefox-nothing");
        let found = read(&root, &["firefox"], &[], Packaged::Native);
        assert!(found.profiles.is_empty());
        assert!(found.seed.is_empty());
        assert_eq!(
            found.sources,
            vec![
                root.join("home/.mozilla/firefox/profiles.ini"),
                root.join("home/.config/mozilla/firefox/profiles.ini"),
            ]
        );
    }

    #[test]
    fn a_flatpak_firefox_with_nothing_on_disk_lists_its_sandbox_files() {
        let root = scratch("firefox-flatpak-nothing");
        let found = read(
            &root,
            &["firefox"],
            &[],
            Packaged::Flatpak("org.mozilla.firefox"),
        );
        let sandbox = root.join("home/.var/app/org.mozilla.firefox");
        assert_eq!(
            found.sources,
            vec![
                sandbox.join(".mozilla/firefox/profiles.ini"),
                sandbox.join("config/mozilla/firefox/profiles.ini"),
            ]
        );
    }

    #[test]
    fn a_chromium_with_nothing_on_disk_lists_its_local_state() {
        let root = scratch("chrome-nothing");
        let found = read(&root, &["google", "chrome"], &[], Packaged::Native);
        assert!(found.profiles.is_empty());
        assert_eq!(
            found.sources,
            vec![root.join("home/.config/google-chrome/Local State")]
        );
    }

    #[test]
    fn a_browser_that_nothing_names_has_nothing() {
        let root = scratch("unknown");
        lone_profile(&root, "home/.mozilla/firefox");
        assert_eq!(
            read(&root, &["acme", "surfer"], &["surfer"], Packaged::Native),
            Found::default()
        );
    }

    #[test]
    fn chrome_canary_reads_its_own_folder() {
        let root = scratch("chrome-canary");
        write(
            &root,
            "home/.config/google-chrome-canary/Local State",
            STATE,
        );
        write(&root, "home/.config/google-chrome/Local State", "{}");
        let found = read(
            &root,
            &["google", "chrome", "canary"],
            &[],
            Packaged::Native,
        );
        assert_eq!(names(&found), ["Personal", "Work"]);
    }

    #[test]
    fn brave_dev_reads_its_own_folder() {
        let root = scratch("brave-dev");
        write(
            &root,
            "home/.config/BraveSoftware/Brave-Browser-Dev/Local State",
            STATE,
        );
        let found = read(
            &root,
            &["com", "brave", "browser", "dev"],
            &[],
            Packaged::Native,
        );
        assert_eq!(ids(&found), ["Default", "Profile 1"]);
    }

    #[test]
    fn a_channel_the_table_does_not_know_never_borrows_the_stable_folder() {
        let root = scratch("edge-channels");
        write(&root, "home/.config/microsoft-edge/Local State", STATE);
        for words in [
            &["microsoft", "edge", "canary"][..],
            &["com", "microsoft", "edgedev"],
            &["microsoft", "edge", "unstable"],
        ] {
            let found = read(&root, words, &[], Packaged::Native);
            assert!(found.profiles.is_empty(), "{words:?}");
            assert!(found.seed.is_empty(), "{words:?}");
        }
    }

    #[test]
    fn a_known_channel_still_reads_its_own_folder() {
        let root = scratch("edge-dev-known");
        write(&root, "home/.config/microsoft-edge-dev/Local State", STATE);
        let found = read(&root, &["microsoft", "edge", "dev"], &[], Packaged::Native);
        assert_eq!(found.profiles.len(), 2);
    }

    #[test]
    fn yandex_reads_its_folder() {
        let root = scratch("yandex");
        write(&root, "home/.config/yandex-browser/Local State", STATE);
        let found = read(&root, &["yandex", "browser"], &[], Packaged::Native);
        assert_eq!(found.profiles.len(), 2);
    }

    #[test]
    fn a_snap_chromium_reads_its_common_folder() {
        let root = scratch("chromium-snap");
        write(
            &root,
            "home/snap/chromium/common/chromium/Local State",
            STATE,
        );
        let found = read(&root, &["chromium"], &[], Packaged::Snap("chromium"));
        assert_eq!(found.profiles.len(), 2);
    }

    #[test]
    fn a_flatpak_chromium_reads_its_sandbox_config() {
        let root = scratch("chromium-flatpak");
        write(
            &root,
            "home/.var/app/org.chromium.Chromium/config/chromium/Local State",
            STATE,
        );
        let found = read(
            &root,
            &["org", "chromium", "chromium"],
            &[],
            Packaged::Flatpak("org.chromium.Chromium"),
        );
        assert_eq!(found.profiles.len(), 2);
    }

    #[test]
    fn a_native_chromium_ignores_the_sandboxes() {
        let root = scratch("chromium-native-only");
        write(
            &root,
            "home/.var/app/org.chromium.Chromium/config/chromium/Local State",
            STATE,
        );
        write(
            &root,
            "home/snap/chromium/common/chromium/Local State",
            STATE,
        );
        let found = read(&root, &["chromium"], &[], Packaged::Native);
        assert!(found.profiles.is_empty());
    }

    #[test]
    fn the_last_used_chromium_profile_leads_the_seed_and_none_is_the_default() {
        let root = scratch("chromium-seed");
        write(
            &root,
            "home/.config/google-chrome/Local State",
            r#"{"profile":{"last_used":"Profile 1","info_cache":{"Default":{"name":"Personal"},"Profile 1":{"name":"Work"}}}}"#,
        );
        let found = read(&root, &["google", "chrome"], &[], Packaged::Native);
        assert_eq!(found.seed, strings(&["Profile 1", "Default"]));
        assert_eq!(ids(&found), ["Profile 1", "Default"]);
        assert!(found.profiles.iter().all(|p| !p.is_default));
        assert_eq!(
            found.sources,
            vec![root.join("home/.config/google-chrome/Local State")]
        );
    }

    #[test]
    fn a_chromium_without_a_home_reads_nothing() {
        let found = of(
            &["google", "chrome"],
            &[],
            Packaged::Flatpak("com.google.Chrome"),
            Homes {
                home: None,
                config: None,
            },
        );
        assert_eq!(found, Found::default());
    }
}
