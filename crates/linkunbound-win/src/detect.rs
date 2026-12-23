use std::path::{Path, PathBuf};

use linkunbound_core::{Browser, RESIDENT, SETTINGS, id_for, private_flag_for, program_of};
use winreg::RegKey;
use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};

use crate::owners::expanded;
use crate::packaged;

mod profiles;

use profiles::Folders;

const START_MENU: &str = r"Software\Clients\StartMenuInternet";
const REGISTERED: &str = r"Software\RegisteredApplications";

/// Internet Explorer still lists itself on Windows 11 but only redirects to Edge.
const NOT_DESTINATIONS: [&str; 3] = ["iexplore", "iexplore.exe", "internet explorer"];

/// Ours is known by its key and its program's name, never by a folder that happens to say so.
fn is_destination(key_name: &str, exe: &str) -> bool {
    let key = key_name.to_ascii_lowercase();
    let exe = exe.replace('/', "\\").to_ascii_lowercase();
    let starts_ours = [RESIDENT, SETTINGS, "linkunbound"].iter().any(|program| {
        let file = format!("{program}.exe");
        exe.starts_with(&file) || exe.contains(&format!("\\{file}"))
    });
    let ours = key.starts_with("linkunbound") || starts_ours;
    !ours && !NOT_DESTINATIONS.contains(&key.as_str())
}

/// The same browser is listed under both hives when it was installed for the machine and then
/// updated for the user, and the picker would offer it twice.
fn add_unseen(found: &mut Vec<Browser>, browser: Browser) {
    if !found.iter().any(|b| b.id == browser.id) {
        found.push(browser);
    }
}

fn read_entry(root: &RegKey, key_name: &str, folders: Folders) -> Option<Browser> {
    let key = root.open_subkey(key_name).ok()?;
    let exe = key
        .open_subkey(r"shell\open\command")
        .ok()
        .and_then(|c| c.get_value::<String, _>("").ok())
        .and_then(|c| program_of(&expanded(&c)))?;
    if !is_destination(key_name, &exe) {
        return None;
    }
    let name = key
        .get_value::<String, _>("")
        .ok()
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| key_name.to_owned());

    let mut browser = Browser {
        id: id_for(key_name),
        name,
        private_flag: private_flag_for(&exe).map(str::to_owned),
        exe,
        ..Default::default()
    };
    profiles::of_desktop(&mut browser, key_name, folders);
    Some(browser)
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
            exe,
            ..Default::default()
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
fn packaged_browsers(
    found: &mut Vec<Browser>,
    hive: &RegKey,
    registered: &str,
    folders: Folders,
    ours: Option<&str>,
    claimed: &[String],
) {
    let (Ok(registered), Some(local)) = (hive.open_subkey(registered), folders.local) else {
        return;
    };
    let aliases = local.join(r"Microsoft\WindowsApps");
    for (value, _) in registered.enum_values().flatten() {
        let Ok(capabilities) = registered.get_value::<String, _>(&value) else {
            continue;
        };
        let Some((mut browser, root)) = packaged_entry(hive, &capabilities, &aliases) else {
            continue;
        };
        let mut parts = browser.exe.rsplit('\\');
        let started_as = parts.next().unwrap_or_default().to_owned();
        let family = parts.next().unwrap_or_default().to_owned();
        let is_ours = ours.is_some_and(|own| own.eq_ignore_ascii_case(&family));
        if !is_ours && !already_listed(found, &root, &family) {
            if profiles::is_packaged_firefox(&started_as) {
                profiles::of_packaged_firefox(&mut browser, &family, folders, claimed);
            }
            add_unseen(found, browser);
        }
    }
}

/// Both hives list browsers, and a machine-wide install and a per-user one can
/// name the same browser: the first entry seen wins.
#[must_use]
pub fn installed_browsers() -> Vec<Browser> {
    let roots: Vec<RegKey> = [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE]
        .into_iter()
        .filter_map(|hive| RegKey::predef(hive).open_subkey(START_MENU).ok())
        .collect();
    let local = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    let roaming = std::env::var_os("APPDATA").map(PathBuf::from);
    detected_in(
        &roots,
        &RegKey::predef(HKEY_CURRENT_USER),
        REGISTERED,
        Folders {
            local: local.as_deref(),
            roaming: roaming.as_deref(),
        },
        crate::registration::package_family().as_deref(),
    )
}

/// What `installed_browsers` reads, given where to read it: the `StartMenuInternet` keys in the
/// order they are looked at, the user's hive and the key under it that lists the registered
/// applications, the user's data folders and the package family that is this app.
fn detected_in(
    start_menus: &[RegKey],
    user: &RegKey,
    registered: &str,
    folders: Folders,
    ours: Option<&str>,
) -> Vec<Browser> {
    let mut found: Vec<Browser> = Vec::new();
    let mut claimed: Vec<String> = Vec::new();
    for root in start_menus {
        for key_name in root.enum_keys().flatten() {
            let Some(browser) = read_entry(root, &key_name, folders) else {
                continue;
            };
            claimed.extend(profiles::install_hash(&key_name).map(str::to_owned));
            add_unseen(&mut found, browser);
        }
    }
    packaged_browsers(&mut found, user, registered, folders, ours, &claimed);
    found.sort_by_key(|b| b.name.to_lowercase());
    found
}

#[cfg(test)]
mod tests_profiles;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_browser_under_a_folder_called_linkunbound_is_a_destination() {
        assert!(is_destination(
            "Firefox",
            r"D:\code\LinkUnbound\tools\firefox\firefox.exe"
        ));
    }

    #[test]
    fn a_command_line_that_runs_one_of_our_programs_is_not_a_destination() {
        assert!(!is_destination("Old Key", r"C:\Apps\linkunbound.exe %1"));
        assert!(!is_destination(
            "Old Key",
            r"C:\Apps\linkunbound-shell.exe --x"
        ));
        assert!(!is_destination("Old", r#"linkunbound.exe "%1""#));
        assert!(!is_destination("Old", "linkunbound-shell.exe"));
        assert!(is_destination("Firefox", r"D:\code\LinkUnboundirefox.exe"));
    }

    #[test]
    fn our_programs_and_our_key_are_never_destinations_wherever_they_are() {
        for program in [
            "linkunbound-shell.exe",
            "linkunbound-settings.exe",
            "linkunbound.exe",
        ] {
            assert!(!is_destination("Some Browser", &format!(r"D:\x\{program}")));
            assert!(!is_destination(
                "Some Browser",
                &format!("D:/x/{}", program.to_uppercase())
            ));
        }
        assert!(!is_destination("LinkUnbound", r"C:\Apps\other.exe"));
    }

    /// We register under this same key, so without this the picker offers itself as a
    /// destination and a link handed to it comes straight back. Either half is reason enough:
    /// Internet Explorer matches by key name, and a copy of ours matches by its program.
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

        let firefox = read_entry(&root, "Firefox", Folders::default()).expect("a browser");
        assert_eq!(firefox.name, "Mozilla Firefox");
        assert_eq!(firefox.id, "firefox");
        assert_eq!(
            firefox.private_flag.as_deref(),
            Some("-private-window"),
            "the private switch comes from the executable, not the key"
        );

        assert_eq!(
            read_entry(&root, "Nameless", Folders::default())
                .expect("still a browser")
                .name,
            "Nameless",
            "an entry with no display name is read by its key"
        );
        assert!(
            read_entry(&root, "IEXPLORE.EXE", Folders::default()).is_none(),
            "not a destination"
        );
        assert!(
            read_entry(&root, "Broken", Folders::default()).is_none(),
            "an entry with no command cannot open anything"
        );
        assert!(read_entry(&root, "NotThere", Folders::default()).is_none());

        let _ = hkcu.delete_subkey_all(root_path);
    }

    #[test]
    fn an_expandable_command_without_quotes_names_the_program_in_full() {
        let root_path = r"Software\LinkUnbound-test\detect-expand";
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let _ = hkcu.delete_subkey_all(root_path);
        let (root, _) = hkcu.create_subkey(root_path).expect("a place to write");

        let (cmd, _) = root
            .create_subkey(r"Some\shell\open\command")
            .expect("the command");
        let bytes: Vec<u8> = "%SystemRoot%\\Some Browser\\browser.exe -url \"%1\"\0"
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect();
        cmd.set_raw_value(
            "",
            &winreg::RegValue {
                bytes: bytes.into(),
                vtype: winreg::enums::RegType::REG_EXPAND_SZ,
            },
        )
        .expect("the command line");

        let found = read_entry(&root, "Some", Folders::default()).expect("a browser");
        let system = std::env::var("SystemRoot").expect("Windows sets it");
        assert!(found.exe.starts_with(&system), "{}", found.exe);
        assert!(
            found.exe.ends_with(r"\Some Browser\browser.exe"),
            "{}",
            found.exe
        );

        let _ = hkcu.delete_subkey_all(root_path);
    }

    fn named(id: &str, name: &str) -> Browser {
        Browser {
            id: id.to_owned(),
            name: name.to_owned(),
            exe: "x.exe".to_owned(),
            ..Default::default()
        }
    }

    pub(super) const FIREFOX_FULL: &str = "Mozilla.MozillaFirefox_161.0.1.0_x64__jag0gd4e3s9p2";
    pub(super) const FIREFOX_FAMILY: &str = "Mozilla.MozillaFirefox_jag0gd4e3s9p2";
    const FIREFOX_MANIFEST: &str = r#"<Package><Applications><Application Id="App" Executable="VFS\ProgramFiles\MozillaFirefox Package Root\firefox.exe"><uap:VisualElements DisplayName="MozillaFirefox" /><Extensions><uap3:Extension Category="windows.appExecutionAlias"><uap3:AppExecutionAlias><desktop:ExecutionAlias Alias="firefox.exe" /></uap3:AppExecutionAlias></uap3:Extension></Extensions></Application></Applications></Package>"#;

    /// A machine-shaped setup of one packaged app under a throwaway hive and folder.
    pub(super) struct Store {
        hive_path: String,
        hive: RegKey,
        pub(super) dir: PathBuf,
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

    /// A machine set up by hand under throwaway keys and folders: two `StartMenuInternet` lists
    /// (the user's, then the machine's), the registered applications, a data folder with a
    /// Chrome `Local State`, and the Store packages as asked.
    pub(super) struct Machine {
        pub(super) store: Store,
        pub(super) local: PathBuf,
        pub(super) roaming: PathBuf,
    }

    impl Machine {
        pub(super) fn new(unique: &str) -> Self {
            let store = Store::new(unique);
            let roaming = store.dir.join("roaming");
            let local = store.dir.join("local");
            let state = local.join(r"Google\Chrome\User Data");
            std::fs::create_dir_all(&state).unwrap();
            std::fs::write(
                state.join("Local State"),
                r#"{"profile":{"info_cache":{"Profile 1":{"name":"Work"},"Default":{"name":"Personal"}}}}"#,
            )
            .unwrap();
            Self {
                store,
                local,
                roaming,
            }
        }

        pub(super) fn list(&self, name: &str, key: &str, display: &str, command: &str) {
            let (list, _) = self.store.hive.create_subkey(name).unwrap();
            let (entry, _) = list.create_subkey(key).unwrap();
            entry.set_value("", &display).unwrap();
            let (cmd, _) = entry.create_subkey(r"shell\open\command").unwrap();
            cmd.set_value("", &command).unwrap();
        }

        /// A package registered for the user, started by the alias it leaves in the user's folder.
        pub(super) fn package(&self, full: &str, display: &str) {
            self.store.install(full, Some(display), true, false);
            let family = packaged::family_of(full).unwrap();
            let folder = self.local.join(r"Microsoft\WindowsApps").join(family);
            std::fs::create_dir_all(&folder).unwrap();
            std::fs::write(folder.join("firefox.exe"), "").unwrap();
            let (registered, _) = self.store.hive.create_subkey("Registered").unwrap();
            registered
                .set_value(full, &self.store.capabilities(full))
                .unwrap();
        }

        fn detected(&self, ours: Option<&str>) -> Vec<Browser> {
            self.detected_with(ours, None)
        }

        pub(super) fn detected_with_roaming(&self, ours: Option<&str>) -> Vec<Browser> {
            self.detected_with(ours, Some(&self.roaming))
        }

        fn detected_with(&self, ours: Option<&str>, roaming: Option<&Path>) -> Vec<Browser> {
            let roots: Vec<RegKey> = ["user", "machine"]
                .iter()
                .filter_map(|name| self.store.hive.open_subkey(name).ok())
                .collect();
            detected_in(
                &roots,
                &self.store.hive,
                "Registered",
                Folders {
                    local: Some(&self.local),
                    roaming,
                },
                ours,
            )
        }
    }

    const CHROME: &str = r"C:\Apps\Google\Chrome\Application\chrome.exe";
    const EDGE: &str = r"C:\Apps\Microsoft\Edge\Application\msedge.exe";

    fn set_up_a_busy_machine(machine: &Machine) {
        machine.list(
            "user",
            "Google Chrome",
            "Google Chrome",
            &format!(r#""{CHROME}" --single-argument %1"#),
        );
        machine.list(
            "user",
            "Firefox",
            "Mozilla Firefox",
            r#""C:\Apps\Mozilla Firefox\firefox.exe" -osint -url "%1""#,
        );
        machine.list(
            "user",
            "IEXPLORE.EXE",
            "Internet Explorer",
            r#""C:\Apps\ie.exe""#,
        );
        machine.list(
            "user",
            "LinkUnbound",
            "LinkUnbound",
            r#""C:\Apps\LinkUnbound\linkunbound-shell.exe""#,
        );
        machine.list(
            "machine",
            "Firefox",
            "Firefox (machine copy)",
            r#""C:\Other\firefox.exe""#,
        );
        machine.list(
            "machine",
            "Microsoft Edge",
            "Microsoft Edge",
            &format!(r#""{EDGE}" --single-argument %1"#),
        );
        machine.list("machine", "Zeta", "Zeta Browser", r"C:\Apps\Zeta\zeta.exe");
        machine.package(FIREFOX_FULL, "Firefox (Store)");
    }

    /// What a person's machine shows, end to end: which browsers, under what names and ids,
    /// started by what, with which private switch and which profiles, and in what order.
    #[test]
    fn a_machine_is_read_into_the_browsers_it_lists_with_their_names_programs_and_profiles() {
        let machine = Machine::new("detected-all");
        set_up_a_busy_machine(&machine);

        let found = machine.detected(None);

        let alias = machine
            .local
            .join(r"Microsoft\WindowsApps")
            .join(FIREFOX_FAMILY)
            .join("firefox.exe")
            .to_str()
            .unwrap()
            .to_owned();
        let seen: Vec<(&str, &str, &str, Option<&str>)> = found
            .iter()
            .map(|b| {
                (
                    b.id.as_str(),
                    b.name.as_str(),
                    b.exe.as_str(),
                    b.private_flag.as_deref(),
                )
            })
            .collect();
        assert_eq!(
            seen,
            [
                (
                    "mozilla-mozillafirefox-jag0gd4e3s9p2",
                    "Firefox (Store)",
                    alias.as_str(),
                    Some("-private-window")
                ),
                (
                    "google-chrome",
                    "Google Chrome",
                    CHROME,
                    Some("--incognito")
                ),
                ("microsoft-edge", "Microsoft Edge", EDGE, Some("-inprivate")),
                (
                    "firefox",
                    "Mozilla Firefox",
                    r"C:\Apps\Mozilla Firefox\firefox.exe",
                    Some("-private-window")
                ),
                ("zeta", "Zeta Browser", r"C:\Apps\Zeta\zeta.exe", None),
            ],
            "sorted by name without case; the user's list before the machine's; the Store one sorted with the rest"
        );
        let chrome = &found[1];
        let profiles: Vec<(&str, &str, &[String])> = chrome
            .profiles
            .iter()
            .map(|p| (p.id.as_str(), p.name.as_str(), p.args.as_slice()))
            .collect();
        assert_eq!(
            profiles,
            [
                (
                    "Default",
                    "Personal",
                    &[
                        "--profile-directory=Default".to_owned(),
                        "--ignore-profile-directory-if-not-exists".to_owned()
                    ][..]
                ),
                (
                    "Profile 1",
                    "Work",
                    &[
                        "--profile-directory=Profile 1".to_owned(),
                        "--ignore-profile-directory-if-not-exists".to_owned()
                    ][..]
                ),
            ]
        );
        assert!(
            found
                .iter()
                .filter(|b| b.id != "google-chrome")
                .all(|b| b.profiles.is_empty())
        );
        assert!(
            found
                .iter()
                .all(|b| !b.custom && !b.hidden && b.extra_args.is_empty())
        );
    }

    #[test]
    fn the_package_that_is_this_app_is_left_out_by_its_family() {
        let machine = Machine::new("detected-ours");
        machine.package("Other.App_1.0.0.0_x64__zzz", "Another Browser");

        assert_eq!(machine.detected(None).len(), 1);
        assert!(machine.detected(Some("other.app_zzz")).is_empty());
    }

    #[test]
    fn a_package_the_desktop_list_already_starts_is_not_offered_twice() {
        let machine = Machine::new("detected-listed");
        // Not under the scratch folder: a runner's temp path can name LinkUnbound, which is never offered.
        let alias = format!(
            r"C:\Users\Me\AppData\Local\Microsoft\WindowsApps\{FIREFOX_FAMILY}\firefox.exe"
        );
        machine.list(
            "user",
            "Firefox",
            "Mozilla Firefox",
            &format!("\"{alias}\""),
        );
        machine.package(FIREFOX_FULL, "Firefox (Store)");

        let found = machine.detected(None);

        assert_eq!(found.len(), 1);
        assert_eq!(
            found[0].name, "Mozilla Firefox",
            "the desktop entry keeps its place"
        );
    }

    /// The ones added by hand come first in what the picker offers, then what was detected.
    #[test]
    fn what_was_added_by_hand_comes_before_what_was_detected() {
        let machine = Machine::new("detected-added");
        set_up_a_busy_machine(&machine);
        let mut mine = named("custom-1", "Zzz mine");
        mine.exe = r"C:\Mine\mine.exe".to_owned();
        mine.custom = true;

        let all = linkunbound_core::merge(machine.detected(None), &[mine]);

        let ids: Vec<&str> = all.iter().map(|b| b.id.as_str()).collect();
        assert_eq!(
            ids,
            [
                "custom-1",
                "mozilla-mozillafirefox-jag0gd4e3s9p2",
                "google-chrome",
                "microsoft-edge",
                "firefox",
                "zeta"
            ]
        );
    }

    #[test]
    fn whatever_is_installed_carries_a_launchable_path() {
        for browser in installed_browsers() {
            assert!(!browser.exe.is_empty());
            assert!(!browser.id.is_empty());
            assert!(!browser.name.is_empty());
            for profile in &browser.profiles {
                assert!(!profile.id.is_empty());
                assert!(!profile.args.is_empty());
            }
        }
    }

    #[test]
    fn without_a_list_of_registered_packages_or_a_local_folder_nothing_packaged_is_offered() {
        let machine = Machine::new("detected-no-registered");
        assert!(machine.detected(None).is_empty());

        machine.package("Other.App_1.0.0.0_x64__zzz", "Another Browser");
        assert_eq!(machine.detected(None).len(), 1);

        let mut found = Vec::new();
        packaged_browsers(
            &mut found,
            &machine.store.hive,
            "Registered",
            Folders::default(),
            None,
            &[],
        );
        assert!(found.is_empty(), "no local folder, no alias to start it by");
    }

    #[test]
    fn a_registered_value_that_is_not_text_is_skipped_and_the_rest_still_count() {
        let machine = Machine::new("detected-not-text");
        machine.package("Other.App_1.0.0.0_x64__zzz", "Another Browser");
        let registered = machine
            .store
            .hive
            .open_subkey_with_flags("Registered", winreg::enums::KEY_ALL_ACCESS)
            .unwrap();
        registered
            .set_value("Broken.App_1.0.0.0_x64__yyy", &7u32)
            .unwrap();

        assert_eq!(machine.detected(None).len(), 1);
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
