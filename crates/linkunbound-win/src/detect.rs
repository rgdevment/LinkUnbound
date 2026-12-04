use std::path::{Path, PathBuf};

use linkunbound_core::{
    Browser, Profile, chromium_home_on_windows, id_for, private_flag_for, profiles_in,
};
use winreg::RegKey;
use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};

use crate::packaged;

const START_MENU: &str = r"Software\Clients\StartMenuInternet";
const REGISTERED: &str = r"Software\RegisteredApplications";

/// Internet Explorer still lists itself on Windows 11 but only redirects to
/// Edge, and we register under this same key: neither is a destination.
const NOT_DESTINATIONS: [&str; 4] = [
    "iexplore",
    "iexplore.exe",
    "internet explorer",
    "linkunbound",
];

fn is_destination(key_name: &str, exe: &str) -> bool {
    let key = key_name.to_ascii_lowercase();
    let exe = exe.to_ascii_lowercase();
    !NOT_DESTINATIONS
        .iter()
        .any(|blocked| key == *blocked || exe.contains(blocked))
}

fn unquote(command: &str) -> String {
    let trimmed = command.trim();
    trimmed
        .strip_prefix('"')
        .and_then(|rest| rest.split_once('"').map(|(exe, _)| exe))
        .unwrap_or(trimmed)
        .to_owned()
}

/// The same browser is listed under both hives when it was installed for the machine and then
/// updated for the user, and the picker would offer it twice.
fn add_unseen(found: &mut Vec<Browser>, browser: Browser) {
    if !found.iter().any(|b| b.id == browser.id) {
        found.push(browser);
    }
}

fn read_entry(root: &RegKey, key_name: &str) -> Option<Browser> {
    let key = root.open_subkey(key_name).ok()?;
    let exe = key
        .open_subkey(r"shell\open\command")
        .ok()
        .and_then(|c| c.get_value::<String, _>("").ok())
        .map(|c| unquote(&c))?;
    if exe.is_empty() {
        return None;
    }
    if !is_destination(key_name, &exe) {
        return None;
    }
    let name = key
        .get_value::<String, _>("")
        .ok()
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| key_name.to_owned());

    Some(Browser {
        id: id_for(key_name),
        name,
        private_flag: private_flag_for(&exe).map(str::to_owned),
        profiles: chromium_profiles(&exe),
        exe,
        extra_args: Vec::new(),
        icon_path: None,
        custom: false,
        hidden: false,
        keys: Default::default(),
        hidden_profiles: Default::default(),
        profile_order: Default::default(),
    })
}

/// A package names itself in the user's language through a reference only the shell can read.
fn readable(name: &str) -> Option<String> {
    if name.starts_with("@{") {
        crate::native::indirect_string(name)
    } else {
        (!name.is_empty() && !name.starts_with("ms-resource:")).then(|| name.to_owned())
    }
}

/// A browser from the Store writes no `StartMenuInternet` key: the capabilities its package
/// registered say it opens web links, and the alias it declares is what starts it, since its
/// program cannot be run from its own folder. Returned with the package's folder.
fn packaged_entry(hive: &RegKey, capabilities: &str, aliases: &Path) -> Option<(Browser, PathBuf)> {
    let prefix = format!("{}\\", packaged::REPOSITORY).to_ascii_lowercase();
    if !capabilities.to_ascii_lowercase().starts_with(&prefix) {
        return None;
    }
    let mut parts = capabilities[prefix.len()..].split('\\');
    let (full_name, application) = (parts.next()?, parts.next()?);
    if !parts.next()?.eq_ignore_ascii_case("Capabilities") || parts.next().is_some() {
        return None;
    }
    let declared = hive.open_subkey(capabilities).ok()?;
    let schemes = declared.open_subkey("URLAssociations").ok()?;
    if !["http", "https"]
        .iter()
        .all(|scheme| schemes.get_raw_value(scheme).is_ok())
    {
        return None;
    }
    let repository = hive.open_subkey(packaged::REPOSITORY).ok()?;
    let root = packaged::root_of(&repository, full_name)?;
    let manifest = std::fs::read_to_string(root.join("AppxManifest.xml")).ok()?;
    let family = packaged::family_of(full_name)?;
    let started_as = packaged::alias_of(&manifest, application)?;
    // The folder above the package is the user's, and its name must not hide a browser.
    if !is_destination(&family, &format!("{family}\\{started_as}")) {
        return None;
    }
    let alias = aliases.join(&family).join(&started_as);
    std::fs::symlink_metadata(&alias).ok()?;
    let exe = alias.to_str()?.to_owned();
    let package = repository.open_subkey(full_name).ok()?;
    let name = [
        package.get_value::<String, _>("DisplayName"),
        declared.get_value::<String, _>("ApplicationName"),
    ]
    .into_iter()
    .flatten()
    .find_map(|name| readable(&name))
    .unwrap_or_else(|| full_name.split('_').next().unwrap_or(full_name).to_owned());

    Some((
        Browser {
            id: id_for(&family),
            name,
            private_flag: private_flag_for(&exe).map(str::to_owned),
            // Its own copy of the user's folders lives inside the package, so the desktop
            // install's profiles would be someone else's.
            profiles: Vec::new(),
            exe,
            extra_args: Vec::new(),
            icon_path: None,
            custom: false,
            hidden: false,
            keys: Default::default(),
            hidden_profiles: Default::default(),
            profile_order: Default::default(),
        },
        root,
    ))
}

/// A desktop entry that starts the package already offers it, under the id the user knows it by.
fn already_listed(found: &[Browser], root: &Path, family: &str) -> bool {
    let root = format!("{}\\", root.to_string_lossy().trim_end_matches('\\')).to_ascii_lowercase();
    let alias = format!("\\{}\\", family.to_ascii_lowercase());
    found.iter().any(|browser| {
        let exe = browser.exe.to_ascii_lowercase();
        exe.starts_with(&root) || exe.contains(&alias)
    })
}

/// The packaged apps the user has that open `http` and `https`, ours aside.
fn packaged_browsers(found: &mut Vec<Browser>) {
    let hive = RegKey::predef(HKEY_CURRENT_USER);
    let (Ok(registered), Some(local)) = (
        hive.open_subkey(REGISTERED),
        std::env::var_os("LOCALAPPDATA"),
    ) else {
        return;
    };
    let aliases = Path::new(&local).join(r"Microsoft\WindowsApps");
    let ours = crate::registration::package_family();
    for (value, _) in registered.enum_values().flatten() {
        let Ok(capabilities) = registered.get_value::<String, _>(&value) else {
            continue;
        };
        let Some((browser, root)) = packaged_entry(&hive, &capabilities, &aliases) else {
            continue;
        };
        let family = browser
            .exe
            .rsplit('\\')
            .nth(1)
            .unwrap_or_default()
            .to_owned();
        let is_ours = ours
            .as_deref()
            .is_some_and(|own| own.eq_ignore_ascii_case(&family));
        if !is_ours && !already_listed(found, &root, &family) {
            add_unseen(found, browser);
        }
    }
}

/// Both hives list browsers, and a machine-wide install and a per-user one can
/// name the same browser: the first entry seen wins.
#[must_use]
pub fn installed_browsers() -> Vec<Browser> {
    let mut found: Vec<Browser> = Vec::new();
    for hive in [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE] {
        let Ok(root) = RegKey::predef(hive).open_subkey(START_MENU) else {
            continue;
        };
        for key_name in root.enum_keys().flatten() {
            let Some(browser) = read_entry(&root, &key_name) else {
                continue;
            };
            add_unseen(&mut found, browser);
        }
    }
    packaged_browsers(&mut found);
    found.sort_by_key(|b| b.name.to_lowercase());
    found
}

fn user_data_dir(exe: &str) -> Option<std::path::PathBuf> {
    let local = std::env::var_os("LOCALAPPDATA")?;
    let home = chromium_home_on_windows(exe)?;
    Some(std::path::Path::new(&local).join(home).join("User Data"))
}

#[must_use]
pub fn chromium_profiles(exe: &str) -> Vec<Profile> {
    let Some(dir) = user_data_dir(exe) else {
        return Vec::new();
    };
    let Ok(raw) = std::fs::read_to_string(dir.join("Local State")) else {
        return Vec::new();
    };
    profiles_in(&raw)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// We register under this same key, so without this the picker offers itself as a
    /// destination and a link handed to it comes straight back. Either half is reason enough:
    /// Internet Explorer matches by key name, and a copy of ours installed anywhere matches by
    /// path.
    #[test]
    fn neither_ourselves_nor_internet_explorer_is_a_destination() {
        assert!(is_destination(
            "Firefox",
            r"C:\Program Files\Mozilla Firefoxirefox.exe"
        ));
        assert!(is_destination(
            "Google Chrome",
            r"C:\Program Files\Google\Chrome\chrome.exe"
        ));
        assert!(is_destination("firefox-308046b0af4a39cb", r"C:firefox.exe"));

        assert!(
            !is_destination("IEXPLORE.EXE", r"C:\Program Files\Internet Explorer\ie.exe"),
            "the key name alone has to be enough"
        );
        assert!(
            !is_destination(
                "Some Browser",
                r"C:\Program Files\LinkUnbound\linkunbound-shell.exe"
            ),
            "the path alone has to be enough"
        );
    }

    /// A browser installed for the machine and then updated for the user is listed under both
    /// hives, and the picker would offer it twice.
    #[test]
    fn a_browser_listed_under_both_hives_is_offered_once() {
        let mut found = Vec::new();
        add_unseen(&mut found, named("chrome", "Google Chrome"));
        add_unseen(&mut found, named("chrome", "Google Chrome (user)"));
        add_unseen(&mut found, named("firefox", "Firefox"));

        assert_eq!(found.len(), 2);
        assert_eq!(found[0].name, "Google Chrome", "the first one seen stays");
        assert_eq!(found[1].id, "firefox");
    }

    /// `read_entry` reads what Windows wrote, so it is given keys shaped the way Windows shapes
    /// them rather than a stand-in.
    #[test]
    fn an_entry_becomes_a_browser_and_a_useless_one_is_left_out() {
        let root_path = r"Software\LinkUnbound-test\detect";
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let _ = hkcu.delete_subkey_all(root_path);
        let (root, _) = hkcu.create_subkey(root_path).expect("a place to write");

        let write = |key_name: &str, display: &str, command: &str| {
            let (key, _) = root.create_subkey(key_name).expect("the entry");
            key.set_value("", &display).expect("the display name");
            let (cmd, _) = key
                .create_subkey(r"shell\open\command")
                .expect("the command");
            cmd.set_value("", &command).expect("the command line");
        };

        write(
            "Firefox",
            "Mozilla Firefox",
            r#""C:\Program Files\Mozilla Firefoxirefox.exe" -osint -url "%1""#,
        );
        write("Nameless", "", r#""C:\Apps\other.exe""#);
        write("IEXPLORE.EXE", "Internet Explorer", r#""C:\Apps\ie.exe""#);
        write("Broken", "No Command At All", "");

        let firefox = read_entry(&root, "Firefox").expect("a browser");
        assert_eq!(firefox.name, "Mozilla Firefox");
        assert_eq!(firefox.id, "firefox");
        assert_eq!(
            firefox.private_flag.as_deref(),
            Some("-private-window"),
            "the private switch comes from the executable, not the key"
        );

        assert_eq!(
            read_entry(&root, "Nameless").expect("still a browser").name,
            "Nameless",
            "an entry with no display name is read by its key"
        );
        assert!(
            read_entry(&root, "IEXPLORE.EXE").is_none(),
            "not a destination"
        );
        assert!(
            read_entry(&root, "Broken").is_none(),
            "an entry with no command cannot open anything"
        );
        assert!(read_entry(&root, "NotThere").is_none());

        let _ = hkcu.delete_subkey_all(root_path);
    }

    fn named(id: &str, name: &str) -> Browser {
        Browser {
            id: id.to_owned(),
            name: name.to_owned(),
            exe: "x.exe".to_owned(),
            profiles: Vec::new(),
            extra_args: Vec::new(),
            private_flag: None,
            icon_path: None,
            custom: false,
            hidden: false,
            keys: Default::default(),
            hidden_profiles: Default::default(),
            profile_order: Default::default(),
        }
    }

    const FIREFOX_FULL: &str = "Mozilla.MozillaFirefox_161.0.1.0_x64__jag0gd4e3s9p2";
    const FIREFOX_FAMILY: &str = "Mozilla.MozillaFirefox_jag0gd4e3s9p2";
    const FIREFOX_MANIFEST: &str = r#"<Package><Applications><Application Id="App" Executable="VFS\ProgramFiles\MozillaFirefox Package Root\firefox.exe"><uap:VisualElements DisplayName="MozillaFirefox" /><Extensions><uap3:Extension Category="windows.appExecutionAlias"><uap3:AppExecutionAlias><desktop:ExecutionAlias Alias="firefox.exe" /></uap3:AppExecutionAlias></uap3:Extension></Extensions></Application></Applications></Package>"#;

    /// A machine-shaped setup of one packaged app under a throwaway hive and folder.
    struct Store {
        hive_path: String,
        hive: RegKey,
        dir: PathBuf,
    }

    impl Store {
        fn new(unique: &str) -> Self {
            let hive_path = format!(r"Software\LinkUnbound-test\{unique}");
            let hkcu = RegKey::predef(HKEY_CURRENT_USER);
            let _ = hkcu.delete_subkey_all(&hive_path);
            let (hive, _) = hkcu.create_subkey(&hive_path).expect("a place to write");
            let dir = std::env::temp_dir().join(format!("lu-{unique}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            Self {
                hive_path,
                hive,
                dir,
            }
        }

        fn aliases(&self) -> PathBuf {
            self.dir.join("aliases")
        }

        fn capabilities(&self, full: &str) -> String {
            format!(r"{}\{full}\App\Capabilities", packaged::REPOSITORY)
        }

        /// The package key, its capabilities and, as asked, its folder, manifest and alias.
        fn install(&self, full: &str, display: Option<&str>, manifest: bool, alias: bool) {
            let folder = self.dir.join("root").join(full);
            std::fs::create_dir_all(&folder).unwrap();
            if manifest {
                std::fs::write(folder.join("AppxManifest.xml"), FIREFOX_MANIFEST).unwrap();
            }
            let (package, _) = self
                .hive
                .create_subkey(format!(r"{}\{full}", packaged::REPOSITORY))
                .unwrap();
            package
                .set_value("PackageRootFolder", &folder.to_str().unwrap())
                .unwrap();
            if let Some(display) = display {
                package.set_value("DisplayName", &display).unwrap();
            }
            let (declared, _) = self.hive.create_subkey(self.capabilities(full)).unwrap();
            declared
                .set_value("ApplicationName", &"MozillaFirefox")
                .unwrap();
            let (schemes, _) = declared.create_subkey("URLAssociations").unwrap();
            for scheme in ["http", "https", "mailto"] {
                schemes.set_value(scheme, &"AppXprogid").unwrap();
            }
            if alias {
                let family = packaged::family_of(full).unwrap();
                let folder = self.aliases().join(family);
                std::fs::create_dir_all(&folder).unwrap();
                std::fs::write(folder.join("firefox.exe"), "").unwrap();
            }
        }

        fn entry(&self, full: &str) -> Option<(Browser, PathBuf)> {
            packaged_entry(&self.hive, &self.capabilities(full), &self.aliases())
        }
    }

    impl Drop for Store {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.dir);
            let _ = RegKey::predef(HKEY_CURRENT_USER).delete_subkey_all(&self.hive_path);
        }
    }

    #[test]
    fn a_store_browser_becomes_an_entry_started_by_its_alias() {
        let store = Store::new("packaged-entry");
        store.install(FIREFOX_FULL, Some("Mozilla Firefox"), true, true);

        let (browser, root) = store.entry(FIREFOX_FULL).expect("a browser");
        assert_eq!(browser.id, "mozilla-mozillafirefox-jag0gd4e3s9p2");
        assert_eq!(browser.name, "Mozilla Firefox");
        assert_eq!(
            browser.exe,
            store
                .aliases()
                .join(FIREFOX_FAMILY)
                .join("firefox.exe")
                .to_str()
                .unwrap()
        );
        assert_eq!(browser.private_flag.as_deref(), Some("-private-window"));
        assert!(browser.profiles.is_empty());
        assert_eq!(root, store.dir.join("root").join(FIREFOX_FULL));
    }

    #[test]
    fn a_folder_above_the_package_that_says_linkunbound_hides_no_browser() {
        let store = Store::new("packaged-under-LinkUnbound");
        store.install(FIREFOX_FULL, Some("Mozilla Firefox"), true, true);

        assert!(store.dir.to_string_lossy().contains("LinkUnbound"));
        assert!(store.entry(FIREFOX_FULL).is_some());
    }

    #[test]
    fn a_package_that_does_not_open_both_web_schemes_is_left_out() {
        let store = Store::new("packaged-schemes");
        store.install(FIREFOX_FULL, Some("Mozilla Firefox"), true, true);
        let (declared, _) = store
            .hive
            .create_subkey(store.capabilities(FIREFOX_FULL))
            .unwrap();
        let schemes = declared
            .open_subkey_with_flags("URLAssociations", winreg::enums::KEY_ALL_ACCESS)
            .unwrap();
        schemes.delete_value("https").unwrap();

        assert!(store.entry(FIREFOX_FULL).is_none());
    }

    #[test]
    fn capabilities_outside_the_repository_or_with_extra_segments_are_left_out() {
        let store = Store::new("packaged-paths");
        store.install(FIREFOX_FULL, Some("Mozilla Firefox"), true, true);
        let good = store.capabilities(FIREFOX_FULL);
        let aliases = store.aliases();

        let outside = r"Software\Clients\StartMenuInternet\X\Capabilities";
        assert!(packaged_entry(&store.hive, outside, &aliases).is_none());
        let longer = format!(r"{good}\More");
        assert!(packaged_entry(&store.hive, &longer, &aliases).is_none());
        let renamed = good.replace("Capabilities", "Other");
        assert!(packaged_entry(&store.hive, &renamed, &aliases).is_none());
        assert!(packaged_entry(&store.hive, &good, &aliases).is_some());
    }

    #[test]
    fn a_stale_package_or_one_without_its_alias_is_left_out() {
        let stale = Store::new("packaged-stale");
        stale.install(FIREFOX_FULL, Some("Mozilla Firefox"), false, true);
        assert!(
            stale.entry(FIREFOX_FULL).is_none(),
            "no manifest in its folder"
        );

        let missing = Store::new("packaged-no-alias");
        missing.install(FIREFOX_FULL, Some("Mozilla Firefox"), true, false);
        assert!(
            missing.entry(FIREFOX_FULL).is_none(),
            "no alias file to start it by"
        );
    }

    #[test]
    fn our_own_package_is_not_a_destination() {
        let store = Store::new("packaged-ours");
        let ours = "LinkUnbound.Picker_1.0.0.0_x64__abc123";
        store.install(ours, Some("LinkUnbound"), true, true);
        assert!(store.entry(ours).is_none());
    }

    #[test]
    fn the_name_falls_back_from_the_package_to_the_capabilities_to_the_full_name() {
        let store = Store::new("packaged-names");
        store.install(FIREFOX_FULL, None, true, true);
        assert_eq!(store.entry(FIREFOX_FULL).unwrap().0.name, "MozillaFirefox");

        let package = store
            .hive
            .open_subkey_with_flags(
                format!(r"{}\{FIREFOX_FULL}", packaged::REPOSITORY),
                winreg::enums::KEY_ALL_ACCESS,
            )
            .unwrap();
        package
            .set_value("DisplayName", &"ms-resource:AppName")
            .unwrap();
        assert_eq!(
            store.entry(FIREFOX_FULL).unwrap().0.name,
            "MozillaFirefox",
            "an unresolved resource is no name"
        );

        let declared = store
            .hive
            .open_subkey_with_flags(
                store.capabilities(FIREFOX_FULL),
                winreg::enums::KEY_ALL_ACCESS,
            )
            .unwrap();
        declared.delete_value("ApplicationName").unwrap();
        assert_eq!(
            store.entry(FIREFOX_FULL).unwrap().0.name,
            "Mozilla.MozillaFirefox"
        );
    }

    #[test]
    fn a_desktop_entry_that_starts_the_package_makes_it_already_listed() {
        let root = Path::new(r"C:\Program Files\WindowsApps\Pkg_1.0_x64__abc");
        let listed = |exe: &str, root: &Path| {
            let mut browser = named("x", "X");
            browser.exe = exe.to_owned();
            already_listed(&[browser], root, "Pkg_abc")
        };
        let inside = r"c:\program files\windowsapps\PKG_1.0_X64__ABC\app\x.exe";
        assert!(listed(inside, root));
        assert!(listed(
            inside,
            Path::new(r"C:\Program Files\WindowsApps\Pkg_1.0_x64__abc\")
        ));
        assert!(listed(
            r"C:\Users\a\AppData\Local\Microsoft\WindowsApps\PKG_abc\x.exe",
            Path::new(r"D:\elsewhere")
        ));
        assert!(!listed(r"C:\Program Files\Other\x.exe", root));
        assert!(!already_listed(&[], root, "Pkg_abc"));
    }

    #[test]
    fn a_root_that_only_prefixes_another_folder_is_not_a_match() {
        let mut browser = named("x", "X");
        browser.exe = r"C:\Apps\Pkg_10\x.exe".to_owned();
        assert!(!already_listed(
            &[browser],
            Path::new(r"C:\Apps\Pkg_1"),
            "Zzz_abc"
        ));
    }

    #[test]
    fn a_package_name_is_read_only_when_it_is_a_name() {
        assert_eq!(
            readable("Mozilla Firefox").as_deref(),
            Some("Mozilla Firefox")
        );
        assert_eq!(readable(""), None);
        assert_eq!(readable("ms-resource:x"), None);
    }

    #[test]
    fn a_quoted_command_yields_the_executable_alone() {
        assert_eq!(
            unquote("\"C:\\Program Files\\Mozilla Firefox\\firefox.exe\" -osint -url \"%1\""),
            r"C:\Program Files\Mozilla Firefox\firefox.exe"
        );
    }

    #[test]
    fn an_unquoted_command_survives_too() {
        assert_eq!(unquote(r"C:\ff\firefox.exe"), r"C:\ff\firefox.exe");
    }

    #[test]
    fn a_browser_outside_the_chromium_families_reports_no_profiles() {
        assert!(chromium_profiles(r"C:\Program Files\Mozilla Firefox\firefox.exe").is_empty());
    }

    #[test]
    fn whatever_is_installed_carries_a_launchable_path() {
        for browser in installed_browsers() {
            assert!(!browser.exe.is_empty());
            assert!(!browser.id.is_empty());
            assert!(!browser.name.is_empty());
            for profile in &browser.profiles {
                assert!(
                    profile
                        .args
                        .iter()
                        .any(|a| a.starts_with("--profile-directory="))
                );
            }
        }
    }
}

#[cfg(test)]
mod probe {
    use super::installed_browsers;

    /// Run with `cargo test -p linkunbound-win -- --ignored --nocapture` to see
    /// what this machine actually has installed.
    #[test]
    #[ignore = "reports the local machine rather than asserting"]
    fn list_what_is_installed() {
        for browser in installed_browsers() {
            println!("{} [{}] -> {}", browser.name, browser.id, browser.exe);
            println!("  private: {:?}", browser.private_flag);
            for profile in &browser.profiles {
                println!("  profile: {} ({})", profile.name, profile.id);
            }
        }
    }
}
