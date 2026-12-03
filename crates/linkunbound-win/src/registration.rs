use winreg::RegKey;
use winreg::enums::{
    HKEY_CLASSES_ROOT, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WRITE,
};

use linkunbound_core::{APP_NAME, Language, OWN_SCHEME, Strings};

use crate::RegistrationError;

pub const PROG_ID: &str = "LinkUnboundURL";
/// Keys keep the name they always had: a person's default browser hangs off them.
const KEY_NAME: &str = "LinkUnbound";
const SHOWN_NAME: &str = APP_NAME;
const PACKAGED_APP_ID: &str = "LinkUnbound";

const URL_SCHEMES: [&str; 2] = ["http", "https"];

const FILE_EXTENSIONS: [&str; 11] = [
    ".htm", ".html", ".xhtml", ".xht", ".pdf", ".svg", ".mhtml", ".mht", ".shtml", ".webp", ".avif",
];

const USER_CHOICE_PATHS: [&str; 7] = [
    r"Software\Microsoft\Windows\Shell\Associations\UrlAssociations\http\UserChoice",
    r"Software\Microsoft\Windows\Shell\Associations\UrlAssociations\https\UserChoice",
    r"Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\.htm\UserChoice",
    r"Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\.html\UserChoice",
    r"Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\.xhtml\UserChoice",
    r"Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\.svg\UserChoice",
    r"Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\.pdf\UserChoice",
];

/// Every path is relative to a root so tests can write somewhere disposable
/// instead of the live association keys.
#[derive(Debug, Clone)]
pub struct Registration {
    root: String,
    /// The words Windows shows for the entries, in the language the person chose.
    words: Strings,
}

impl Default for Registration {
    fn default() -> Self {
        Self {
            root: "Software".to_owned(),
            words: english(),
        }
    }
}

/// A build tree must never own the registration. Its path disappears as soon as
/// the tree is cleaned or rebuilt elsewhere, and since `HKCU\Software\Classes`
/// shadows `HKLM`, the dead ProgId left behind hijacks links from the installed
/// copy — Store or standalone alike. By path component, because `--target`
/// nests the profile deeper and a custom profile spells neither name.
#[must_use]
pub fn is_build_tree(exe: &str) -> bool {
    let path = exe.replace('/', "\\").to_ascii_lowercase();
    // Cargo puts a binary at most three folders under `target` (`target/<triple>/<profile>/`),
    // so `target` further up is somebody's folder — a user by that name, say — not a build.
    path.split('\\')
        .rev()
        .skip(1)
        .take(3)
        .any(|component| component == "target")
}

fn english() -> Strings {
    Language::of_code("en").expect("en is embedded").strings()
}

fn quoted(exe: &str) -> String {
    format!("\"{}\"", exe.replace('/', "\\"))
}

impl Registration {
    #[must_use]
    pub fn under(root: &str) -> Self {
        Self {
            root: root.to_owned(),
            words: english(),
        }
    }

    /// Writes the visible texts in these words. Only what Windows shows changes: the ProgId and
    /// every key name stay as they are, because other apps read them.
    #[must_use]
    pub fn speaking(mut self, words: Strings) -> Self {
        self.words = words;
        self
    }

    fn classes(&self) -> String {
        format!(r"{}\Classes", self.root)
    }

    fn hkcu() -> RegKey {
        RegKey::predef(HKEY_CURRENT_USER)
    }

    fn write_prog_id(&self, exe: &str) -> Result<(), RegistrationError> {
        let quoted_exe = quoted(exe);
        let (prog, _) = Self::hkcu().create_subkey(format!(r"{}\{PROG_ID}", self.classes()))?;
        let name = self.words.registry_prog_id_name(SHOWN_NAME);
        prog.set_value("", &name)?;
        prog.set_value("FriendlyTypeName", &name)?;
        prog.set_value("EditFlags", &2u32)?;

        let (app, _) = prog.create_subkey("Application")?;
        app.set_value("ApplicationName", &SHOWN_NAME)?;
        app.set_value(
            "ApplicationDescription",
            &self.words.registry_app_description,
        )?;
        app.set_value("ApplicationIcon", &format!("{quoted_exe},0"))?;

        let (icon, _) = prog.create_subkey("DefaultIcon")?;
        icon.set_value("", &format!("{quoted_exe},0"))?;

        let (command, _) = prog.create_subkey(r"shell\open\command")?;
        command.set_value("", &format!("{quoted_exe} \"%1\""))?;
        Ok(())
    }

    fn write_own_scheme(&self, exe: &str) -> Result<(), RegistrationError> {
        let quoted_exe = quoted(exe);
        let (scheme, _) =
            Self::hkcu().create_subkey(format!(r"{}\{OWN_SCHEME}", self.classes()))?;
        scheme.set_value("", &format!("URL:{SHOWN_NAME}"))?;
        scheme.set_value("URL Protocol", &"")?;

        let (icon, _) = scheme.create_subkey("DefaultIcon")?;
        icon.set_value("", &format!("{quoted_exe},0"))?;

        let (command, _) = scheme.create_subkey(r"shell\open\command")?;
        command.set_value("", &format!("{quoted_exe} \"%1\""))?;
        Ok(())
    }

    fn write_start_menu(&self, exe: &str) -> Result<(), RegistrationError> {
        let quoted_exe = quoted(exe);
        let path = format!(r"{}\Clients\StartMenuInternet\{KEY_NAME}", self.root);
        let (key, _) = Self::hkcu().create_subkey(path)?;
        key.set_value("", &SHOWN_NAME)?;

        let (icon, _) = key.create_subkey("DefaultIcon")?;
        icon.set_value("", &format!("{quoted_exe},0"))?;

        let (command, _) = key.create_subkey(r"shell\open\command")?;
        command.set_value("", &quoted_exe)?;

        let (install, _) = key.create_subkey("InstallInfo")?;
        install.set_value("ReinstallCommand", &quoted_exe)?;
        install.set_value("IconsVisible", &1u32)?;
        Ok(())
    }

    fn write_capabilities(&self, exe: &str) -> Result<(), RegistrationError> {
        let quoted_exe = quoted(exe);
        let (caps, _) =
            Self::hkcu().create_subkey(format!(r"{}\{KEY_NAME}\Capabilities", self.root))?;
        caps.set_value("ApplicationName", &SHOWN_NAME)?;
        caps.set_value(
            "ApplicationDescription",
            &self.words.registry_app_description,
        )?;
        caps.set_value("ApplicationIcon", &format!("{quoted_exe},0"))?;

        let (start, _) = caps.create_subkey("Startmenu")?;
        start.set_value("StartMenuInternet", &KEY_NAME)?;

        let (urls, _) = caps.create_subkey("URLAssociations")?;
        for scheme in URL_SCHEMES {
            urls.set_value(scheme, &PROG_ID)?;
        }

        let (files, _) = caps.create_subkey("FileAssociations")?;
        for ext in FILE_EXTENSIONS {
            files.set_value(ext, &PROG_ID)?;
        }
        Ok(())
    }

    fn write_registered_applications(&self) -> Result<(), RegistrationError> {
        let (key, _) =
            Self::hkcu().create_subkey(format!(r"{}\RegisteredApplications", self.root))?;
        key.set_value(KEY_NAME, &format!(r"{}\{KEY_NAME}\Capabilities", self.root))?;
        Ok(())
    }

    fn write_open_with(&self) -> Result<(), RegistrationError> {
        for ext in FILE_EXTENSIONS {
            let path = format!(r"{}\{ext}\OpenWithProgIds", self.classes());
            let (key, _) = Self::hkcu().create_subkey(path)?;
            key.set_value(PROG_ID, &"")?;
        }
        Ok(())
    }

    /// Writes everything Windows needs to offer the app as a browser. It never
    /// makes it the default: only the user can, through `UserChoice`.
    pub fn register(&self, exe: &str) -> Result<(), RegistrationError> {
        if is_build_tree(exe) {
            return Err(RegistrationError::BuildTree);
        }
        self.register_wherever(exe)
    }

    /// The build-tree check, skipped on purpose: somebody testing capture from `target/` knows the
    /// path goes away and asked anyway. Nothing calls this on its own.
    pub fn register_wherever(&self, exe: &str) -> Result<(), RegistrationError> {
        self.write_prog_id(exe)?;
        self.write_start_menu(exe)?;
        self.write_capabilities(exe)?;
        self.write_registered_applications()?;
        self.write_open_with()?;
        self.write_own_scheme(exe)
    }

    /// Removal has to mirror the write exactly, or the shell keeps offering an
    /// application that is no longer installed.
    pub fn unregister(&self) -> Result<(), RegistrationError> {
        let hkcu = Self::hkcu();
        let _ = hkcu.delete_subkey_all(format!(r"{}\{PROG_ID}", self.classes()));
        let _ = hkcu.delete_subkey_all(format!(r"{}\{OWN_SCHEME}", self.classes()));
        let _ = hkcu.delete_subkey_all(format!(
            r"{}\Clients\StartMenuInternet\{KEY_NAME}",
            self.root
        ));
        let _ = hkcu.delete_subkey_all(format!(r"{}\{KEY_NAME}", self.root));

        if let Ok(key) = hkcu.open_subkey_with_flags(
            format!(r"{}\RegisteredApplications", self.root),
            KEY_READ | KEY_WRITE,
        ) {
            let _ = key.delete_value(KEY_NAME);
        }

        for ext in FILE_EXTENSIONS {
            let path = format!(r"{}\{ext}\OpenWithProgIds", self.classes());
            if let Ok(key) = hkcu.open_subkey_with_flags(&path, KEY_READ | KEY_WRITE) {
                let _ = key.delete_value(PROG_ID);
            }
        }
        Ok(())
    }

    /// Whether the app is offered at all. Whether the command points at the
    /// right binary is a separate question, and a separate answer.
    #[must_use]
    pub fn is_registered(&self) -> bool {
        self.registered_command().is_some()
    }

    /// The command as the shell will read it, so a caller can say what it points
    /// at rather than only whether it is ours.
    #[must_use]
    pub fn registered_command(&self) -> Option<String> {
        Self::hkcu()
            .open_subkey(format!(r"{}\{PROG_ID}\shell\open\command", self.classes()))
            .and_then(|k| k.get_value::<String, _>(""))
            .ok()
    }

    #[must_use]
    pub fn own_scheme_command(&self) -> Option<String> {
        Self::hkcu()
            .open_subkey(format!(
                r"{}\{OWN_SCHEME}\shell\open\command",
                self.classes()
            ))
            .and_then(|k| k.get_value::<String, _>(""))
            .ok()
    }

    pub fn is_registered_as(&self, exe: &str) -> bool {
        Self::hkcu()
            .open_subkey(format!(r"{}\{PROG_ID}\shell\open\command", self.classes()))
            .and_then(|k| k.get_value::<String, _>(""))
            .is_ok_and(|command| {
                command
                    .to_ascii_lowercase()
                    .starts_with(&quoted(exe).to_ascii_lowercase())
            })
    }
}

/// The taskbar paints itself light or dark independently of the app theme, and
/// it never recolours a tray icon: the right one has to be handed over.
#[must_use]
pub fn taskbar_is_light() -> bool {
    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize")
        .and_then(|k| k.get_value::<u32, _>("SystemUsesLightTheme"))
        .is_ok_and(|v| v == 1)
}

/// A separate setting from the taskbar one in Windows 11: an app may be dark on
/// a light taskbar, and the picker has to follow this one.
#[must_use]
pub fn windows_are_light() -> bool {
    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize")
        .and_then(|k| k.get_value::<u32, _>("AppsUseLightTheme"))
        .is_ok_and(|v| v == 1)
}

/// The switch in Settings › Personalisation › Colours; read as on when it cannot be read.
#[must_use]
pub fn transparency_is_on() -> bool {
    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize")
        .and_then(|k| k.get_value::<u32, _>("EnableTransparency"))
        .map_or(true, |v| v != 0)
}

/// Acrylic as a window backdrop arrived with Windows 11 22H2, build 22621; earlier builds
/// refuse the attribute or draw it black.
#[must_use]
pub fn acrylic_is_available() -> bool {
    build_is_at_least(22621)
}

/// DWM rounds and shadows a frameless window from Windows 11, build 22000.
#[must_use]
pub fn dwm_rounds_corners() -> bool {
    build_is_at_least(22000)
}

fn build_is_at_least(wanted: u32) -> bool {
    RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion")
        .and_then(|k| k.get_value::<String, _>("CurrentBuildNumber"))
        .ok()
        .and_then(|build| build.parse::<u32>().ok())
        .is_some_and(|build| build >= wanted)
}

/// Matches exactly, never by substring: a third-party ProgId embedding our name
/// would otherwise read as ours.
#[must_use]
pub fn prog_id_is_ours(prog_id: &str) -> bool {
    prog_id.eq_ignore_ascii_case(PROG_ID) || names_this_package(prog_id)
}

fn package_family() -> Option<String> {
    windows::ApplicationModel::Package::Current()
        .and_then(|package| package.Id())
        .and_then(|id| id.FamilyName())
        .ok()
        .map(|family| family.to_string())
}

#[must_use]
pub fn default_apps_page() -> String {
    default_apps_page_for(package_family().as_deref())
}

fn default_apps_page_for(family: Option<&str>) -> String {
    match family {
        Some(family) => {
            format!("ms-settings:defaultapps?registeredAUMID={family}!{PACKAGED_APP_ID}")
        }
        None => format!("ms-settings:defaultapps?registeredAppUser={KEY_NAME}"),
    }
}

/// Inside a package Windows writes a ProgId of its own, `AppX<hash>`, that carries nothing of
/// the name; the class it registers names the package through its AppUserModelID, which starts
/// with the package family. Only a packaged copy can answer for one.
fn names_this_package(prog_id: &str) -> bool {
    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(format!(r"Software\Classes\{prog_id}\Application"))
        .and_then(|key| key.get_value::<String, _>("AppUserModelID"))
        .is_ok_and(|aumid| is_this_package(&aumid))
}

#[must_use]
pub fn is_this_package(aumid: &str) -> bool {
    package_family().is_some_and(|family| of_family(aumid, &family))
}

fn of_family(aumid: &str, family: &str) -> bool {
    aumid
        .to_ascii_lowercase()
        .starts_with(&format!("{}!", family.to_ascii_lowercase()))
}

/// 1.x, when asked, took the `microsoft-edge:` scheme so Teams and Outlook reached it, and its
/// uninstaller left the keys: every such link then ran a program that was gone. Swept while they
/// still name it; a key that names anything else is somebody else's.
pub fn sweep_legacy_edge_capture() {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    for key in [
        r"Software\Classes\microsoft-edge",
        r"Software\Classes\LinkUnboundEdgeProto",
    ] {
        let names_1x = hkcu
            .open_subkey(format!(r"{key}\shell\open\command"))
            .and_then(|k| k.get_value::<String, _>(""))
            .is_ok_and(|command| command.to_ascii_lowercase().contains("linkunbound.exe"));
        if names_1x {
            let _ = hkcu.delete_subkey_all(key);
        }
    }
}

/// What the user actually chose. Windows owns these keys and no application may
/// write them, so this is a read and nothing else.
#[must_use]
pub fn is_default_browser() -> bool {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let classes = RegKey::predef(HKEY_CLASSES_ROOT);
    USER_CHOICE_PATHS
        .iter()
        .take(2)
        .all(|path| chosen(&hkcu, path).is_some_and(|id| still_held(&classes, &id)))
}

/// Windows 11 from 24H2 writes the person's choice to `UserChoiceLatest\ProgId` and stops
/// updating `UserChoice`, which keeps naming whatever held the type before. The newer key decides
/// when it is there; the older one answers only on a Windows that never wrote it.
fn chosen(hkcu: &RegKey, path: &str) -> Option<String> {
    hkcu.open_subkey(format!(r"{path}Latest\ProgId"))
        .and_then(|k| k.get_value::<String, _>("ProgId"))
        .or_else(|_| {
            hkcu.open_subkey(path)
                .and_then(|k| k.get_value::<String, _>("ProgId"))
        })
        .ok()
        .filter(|id| !id.is_empty())
}

fn still_held(classes: &RegKey, prog_id: &str) -> bool {
    if !prog_id_is_ours(prog_id) {
        return false;
    }
    let Ok(class) = classes.open_subkey(prog_id) else {
        return false;
    };
    class
        .open_subkey(r"shell\open\command")
        .and_then(|key| key.get_value::<String, _>(""))
        .map_or(true, |command| {
            command_target(&command).is_some_and(|exe| std::path::Path::new(&exe).is_file())
        })
}

fn command_target(command: &str) -> Option<String> {
    let command = command.trim();
    match command.strip_prefix('"') {
        Some(quoted) => quoted.split('"').next(),
        None => command.split_whitespace().next(),
    }
    .filter(|exe| !exe.is_empty())
    .map(str::to_owned)
}

/// Which associations the app holds and which another application took, so the
/// interface can say what is wrong instead of just that something is.
#[must_use]
pub fn association_report() -> Vec<(String, bool)> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let classes = RegKey::predef(HKEY_CLASSES_ROOT);
    USER_CHOICE_PATHS
        .iter()
        .map(|path| {
            let held = chosen(&hkcu, path).is_some_and(|id| still_held(&classes, &id));
            let name = path.rsplit('\\').nth(1).unwrap_or(path).to_owned();
            (name, held)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A type Windows is told this opens, and the shell then refuses, is a double click that ends
    /// in the settings window.
    #[test]
    fn what_is_registered_is_what_the_shell_opens() {
        let opened: Vec<String> = linkunbound_core::local_web_file_extensions()
            .iter()
            .map(|ext| format!(".{ext}"))
            .collect();
        assert_eq!(FILE_EXTENSIONS.to_vec(), opened);
    }

    #[test]
    fn the_installer_sweeps_every_type_the_registration_claims() {
        let hooks = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../app/src-tauri/nsis/hooks.nsh"),
        )
        .expect("the uninstall hook");
        for ext in FILE_EXTENSIONS {
            let swept = format!(r#""Software\Classes\{ext}\OpenWithProgIds" "{PROG_ID}""#);
            assert!(hooks.contains(&swept), "hooks.nsh leaves {ext} behind");
        }
        assert!(
            hooks.contains(&format!(
                r#"DeleteRegKey HKCU "Software\Classes\{OWN_SCHEME}""#
            )),
            "hooks.nsh leaves the {OWN_SCHEME}: scheme behind"
        );
    }

    #[test]
    fn the_default_apps_page_names_whichever_copy_is_asking() {
        assert_eq!(
            default_apps_page_for(None),
            "ms-settings:defaultapps?registeredAppUser=LinkUnbound"
        );
        assert_eq!(
            default_apps_page_for(Some("rgdevment.LinkUnbound-BrowserPicker_kdjgfdc2rb3gc")),
            "ms-settings:defaultapps?registeredAUMID=rgdevment.LinkUnbound-BrowserPicker_kdjgfdc2rb3gc!LinkUnbound"
        );
        let manifest = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../app/src-tauri/msix/AppxManifest.xml.in"),
        )
        .expect("the package manifest");
        assert!(manifest.contains(&format!(r#"<Application Id="{PACKAGED_APP_ID}""#)));
        for ext in FILE_EXTENSIONS {
            assert!(
                manifest.contains(&format!("<uap:FileType>{ext}</uap:FileType>")),
                "a Store copy is never offered for {ext}, which the standalone one opens"
            );
        }
    }

    #[test]
    fn the_package_and_the_mac_bundle_answer_for_our_own_scheme_too() {
        let src_tauri =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../app/src-tauri");
        let manifest = std::fs::read_to_string(src_tauri.join("msix/AppxManifest.xml.in"))
            .expect("the package manifest");
        assert!(manifest.contains(&format!(r#"<uap3:Protocol Name="{OWN_SCHEME}""#)));
        let plist =
            std::fs::read_to_string(src_tauri.join("Info.plist")).expect("the bundle plist");
        assert!(plist.contains(&format!("<string>{OWN_SCHEME}</string>")));
    }

    #[test]
    fn the_package_shows_the_new_name_and_keeps_its_identity() {
        let manifest = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../app/src-tauri/msix/AppxManifest.xml.in"),
        )
        .expect("the package manifest");
        assert!(manifest.contains(r#"Name="@IDENTITY@""#));
        assert!(manifest.contains(&format!(r#"DisplayName="{SHOWN_NAME}""#)));
        assert!(manifest.contains(&format!("<uap:DisplayName>{SHOWN_NAME}</uap:DisplayName>")));
        assert!(!manifest.contains(r#"DisplayName="LinkUnbound""#));
        assert!(!manifest.contains("<uap:DisplayName>LinkUnbound<"));
        assert!(manifest.contains(r#"TaskId="LinkUnboundStartup""#));
    }

    #[test]
    fn our_own_scheme_is_written_with_the_registration_and_leaves_with_it() {
        let root = scratch("own-scheme");
        scrub(&root);
        let reg = Registration::under(&root);
        reg.register(r"C:\Program Files\LinkUnbound\linkunbound-shell.exe")
            .expect("the registration is written");

        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let scheme = hkcu
            .open_subkey(format!(r"{root}\Classes\{OWN_SCHEME}"))
            .expect("the scheme key");
        scheme
            .get_value::<String, _>("URL Protocol")
            .expect("without it Windows does not treat the key as a scheme");
        assert_eq!(
            scheme
                .open_subkey(r"shell\open\command")
                .and_then(|k| k.get_value::<String, _>(""))
                .expect("the command"),
            r#""C:\Program Files\LinkUnbound\linkunbound-shell.exe" "%1""#
        );
        assert_eq!(reg.own_scheme_command(), reg.registered_command());

        reg.unregister().unwrap();
        assert_eq!(reg.own_scheme_command(), None);
        assert!(
            hkcu.open_subkey(format!(r"{root}\Classes\{OWN_SCHEME}"))
                .is_err()
        );
        scrub(&root);
    }

    /// One root per test: they run in parallel and a shared root means each
    /// one's cleanup deletes the others' keys mid-assertion.
    fn scratch(name: &str) -> String {
        format!(r"Software\LinkUnbound-test\{name}")
    }

    fn scrub(root: &str) {
        let _ = RegKey::predef(HKEY_CURRENT_USER).delete_subkey_all(root);
    }

    /// Windows lists a browser in "Default apps" from this key alone. Without it the app is
    /// registered, the ProgId is right, and there is still no way for anyone to choose it.
    #[test]
    fn the_start_menu_entry_names_the_binary_windows_should_run() {
        let root = scratch("start-menu");
        scrub(&root);
        let exe = r"C:\Program Files\LinkUnbound\linkunbound-shell.exe";

        Registration::under(&root)
            .register(exe)
            .expect("the registration is written");

        let key = RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey(format!(r"{root}\Clients\StartMenuInternet\{KEY_NAME}"))
            .expect("Windows looks for the client here");

        assert_eq!(
            key.get_value::<String, _>("").expect("the display name"),
            SHOWN_NAME
        );
        assert_eq!(
            key.open_subkey(r"shell\open\command")
                .and_then(|k| k.get_value::<String, _>(""))
                .expect("the command"),
            quoted(exe),
            "quoted, or a path with a space runs the first word"
        );
        assert_eq!(
            key.open_subkey("DefaultIcon")
                .and_then(|k| k.get_value::<String, _>(""))
                .expect("the icon"),
            format!("{},0", quoted(exe))
        );
        assert_eq!(
            key.open_subkey("InstallInfo")
                .and_then(|k| k.get_value::<u32, _>("IconsVisible"))
                .expect("IconsVisible"),
            1
        );

        scrub(&root);
    }

    /// "Open with" offers the app for each of these, and the value is the ProgId rather than the
    /// command: the command lives once under the ProgId, and every extension points at it.
    #[test]
    fn every_extension_offers_the_app_under_open_with() {
        let root = scratch("open-with");
        scrub(&root);

        Registration::under(&root)
            .register(r"C:\Program Files\LinkUnbound\linkunbound-shell.exe")
            .expect("the registration is written");

        for ext in FILE_EXTENSIONS {
            let path = format!(r"{root}\Classes\{ext}\OpenWithProgIds");
            let key = RegKey::predef(HKEY_CURRENT_USER)
                .open_subkey(&path)
                .unwrap_or_else(|_| panic!("nothing offers to open {ext}"));
            key.get_value::<String, _>(PROG_ID)
                .unwrap_or_else(|_| panic!("{ext} does not name our ProgId"));
        }

        scrub(&root);
    }

    #[test]
    fn registering_writes_the_keys_the_shell_looks_for() {
        let root = scratch("writes");
        let test_root = root.as_str();
        scrub(test_root);
        let reg = Registration::under(test_root);
        reg.register(r"C:\Apps\linkunbound.exe").unwrap();

        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let command: String = hkcu
            .open_subkey(format!(r"{test_root}\Classes\{PROG_ID}\shell\open\command"))
            .unwrap()
            .get_value("")
            .unwrap();
        assert_eq!(command, "\"C:\\Apps\\linkunbound.exe\" \"%1\"");

        let caps: String = hkcu
            .open_subkey(format!(r"{test_root}\RegisteredApplications"))
            .unwrap()
            .get_value(KEY_NAME)
            .unwrap();
        assert_eq!(caps, format!(r"{test_root}\{KEY_NAME}\Capabilities"));

        let https: String = hkcu
            .open_subkey(format!(
                r"{test_root}\{KEY_NAME}\Capabilities\URLAssociations"
            ))
            .unwrap()
            .get_value("https")
            .unwrap();
        assert_eq!(https, PROG_ID);

        assert!(reg.is_registered_as(r"C:\Apps\linkunbound.exe"));
        scrub(test_root);
    }

    #[test]
    fn the_visible_texts_come_from_the_language_and_the_key_names_do_not_change() {
        for (code, description, friendly) in [
            ("en", "Browser picker for Windows", "tabear URL"),
            ("es", "Selector de navegador para Windows", "URL de tabear"),
        ] {
            let root = scratch(&format!("texts-{code}"));
            scrub(&root);
            let words = Language::of_code(code).expect("embedded").strings();
            Registration::under(&root)
                .speaking(words)
                .register(r"C:\Apps\linkunbound.exe")
                .unwrap();

            let hkcu = RegKey::predef(HKEY_CURRENT_USER);
            let prog = hkcu
                .open_subkey(format!(r"{root}\Classes\{PROG_ID}"))
                .expect("the ProgId keeps its name");
            assert_eq!(prog.get_value::<String, _>("").unwrap(), friendly);
            assert_eq!(
                prog.get_value::<String, _>("FriendlyTypeName").unwrap(),
                friendly
            );
            let app = prog.open_subkey("Application").unwrap();
            assert_eq!(
                app.get_value::<String, _>("ApplicationDescription")
                    .unwrap(),
                description
            );
            let caps = hkcu
                .open_subkey(format!(r"{root}\{KEY_NAME}\Capabilities"))
                .expect("the capabilities keep their key");
            assert_eq!(
                caps.get_value::<String, _>("ApplicationDescription")
                    .unwrap(),
                description
            );
            assert_eq!(PROG_ID, "LinkUnboundURL");
            scrub(&root);
        }
    }

    #[test]
    fn the_keys_keep_their_old_name_and_what_is_shown_says_the_new_one() {
        assert_eq!(KEY_NAME, "LinkUnbound");
        assert_eq!(SHOWN_NAME, "tabear");

        let root = scratch("shown-apart");
        scrub(&root);
        Registration::under(&root)
            .register(r"C:\Apps\linkunbound.exe")
            .unwrap();
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let text = |path: String, name: &str| -> String {
            hkcu.open_subkey(&path)
                .unwrap_or_else(|_| panic!("{path} is missing"))
                .get_value(name)
                .unwrap_or_else(|_| panic!("{path} has no {name}"))
        };

        assert_eq!(
            text(format!(r"{root}\RegisteredApplications"), "LinkUnbound"),
            format!(r"{root}\LinkUnbound\Capabilities")
        );
        assert_eq!(
            text(
                format!(r"{root}\LinkUnbound\Capabilities\Startmenu"),
                "StartMenuInternet"
            ),
            "LinkUnbound"
        );
        assert_eq!(
            text(
                format!(r"{root}\Classes\LinkUnboundURL\shell\open\command"),
                ""
            ),
            quoted(r"C:\Apps\linkunbound.exe").to_owned() + " \"%1\""
        );

        assert_eq!(
            text(format!(r"{root}\Clients\StartMenuInternet\LinkUnbound"), ""),
            "tabear"
        );
        assert_eq!(
            text(
                format!(r"{root}\LinkUnbound\Capabilities"),
                "ApplicationName"
            ),
            "tabear"
        );
        assert_eq!(
            text(
                format!(r"{root}\Classes\LinkUnboundURL\Application"),
                "ApplicationName"
            ),
            "tabear"
        );
        assert_eq!(
            text(format!(r"{root}\Classes\linkunbound"), ""),
            "URL:tabear"
        );
        scrub(&root);
    }

    #[test]
    fn a_forward_slash_path_is_written_the_way_the_shell_reads_it() {
        let root = scratch("slashes");
        let test_root = root.as_str();
        scrub(test_root);
        let reg = Registration::under(test_root);
        reg.register("C:/Apps/linkunbound.exe").unwrap();
        let command: String = RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey(format!(r"{test_root}\Classes\{PROG_ID}\shell\open\command"))
            .unwrap()
            .get_value("")
            .unwrap();
        assert!(command.starts_with("\"C:\\Apps\\linkunbound.exe\""));
        scrub(test_root);
    }

    #[test]
    fn unregistering_leaves_nothing_behind() {
        let root = scratch("removal");
        let test_root = root.as_str();
        scrub(test_root);
        let reg = Registration::under(test_root);
        reg.register(r"C:\Apps\linkunbound.exe").unwrap();
        reg.unregister().unwrap();

        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        assert!(!reg.is_registered());
        assert!(
            hkcu.open_subkey(format!(r"{test_root}\Classes\{PROG_ID}"))
                .is_err()
        );
        assert!(
            hkcu.open_subkey(format!(r"{test_root}\Clients\StartMenuInternet\{KEY_NAME}"))
                .is_err()
        );
        assert!(
            hkcu.open_subkey(format!(r"{test_root}\{KEY_NAME}"))
                .is_err(),
            "the capabilities outlived the registration"
        );

        assert!(
            hkcu.open_subkey(format!(r"{test_root}\RegisteredApplications"))
                .and_then(|k| k.get_value::<String, _>(KEY_NAME))
                .is_err(),
            "Windows still lists the app, pointing at capabilities that are gone"
        );

        // Unregistering empties the value and leaves the key, so failing to open it is a failure
        // to clean up rather than a reason to skip the check.
        for ext in FILE_EXTENSIONS {
            let key = hkcu
                .open_subkey(format!(r"{test_root}\Classes\{ext}\OpenWithProgIds"))
                .unwrap_or_else(|_| panic!("{ext} lost the key registering created"));
            assert!(
                key.get_value::<String, _>(PROG_ID).is_err(),
                "{ext} still offers a copy that is gone"
            );
        }
        scrub(test_root);
    }

    #[test]
    fn a_build_tree_is_refused_and_writes_nothing() {
        let root = scratch("buildtree");
        let test_root = root.as_str();
        scrub(test_root);
        let reg = Registration::under(test_root);

        let err = reg
            .register(r"D:\Code\LinkUnbound\target\release\linkunbound.exe")
            .unwrap_err();
        assert!(matches!(err, RegistrationError::BuildTree));
        assert!(!reg.is_registered());
        assert!(
            RegKey::predef(HKEY_CURRENT_USER)
                .open_subkey(format!(r"{test_root}\Classes\{PROG_ID}"))
                .is_err()
        );
        scrub(test_root);
    }

    #[test]
    fn an_installed_path_is_not_mistaken_for_a_build_tree() {
        assert!(!is_build_tree(
            r"C:\Program Files\LinkUnbound\linkunbound.exe"
        ));
        assert!(!is_build_tree(
            r"C:\Users\x\AppData\Local\LinkUnbound\linkunbound.exe"
        ));
        assert!(is_build_tree(r"D:\repo\target\debug\linkunbound.exe"));
        assert!(is_build_tree("D:/repo/target/release/linkunbound.exe"));
    }

    #[test]
    fn an_installed_path_that_merely_contains_the_word_target_is_not_a_build_tree() {
        assert!(!is_build_tree(
            r"C:\Program Files\LinkUnbound Target\linkunbound.exe"
        ));
        assert!(
            !is_build_tree(r"C:\Users\target\AppData\Local\Programs\LinkUnbound\linkunbound.exe"),
            "a person called target is not a build tree"
        );
    }

    #[test]
    fn a_target_triple_build_is_still_recognised_as_a_build_tree() {
        assert!(is_build_tree(
            r"D:\repo\target\x86_64-pc-windows-msvc\release\linkunbound.exe"
        ));
        assert!(is_build_tree(
            r"D:\repo\target\x86_64-pc-windows-msvc\debug\linkunbound.exe"
        ));
    }

    #[test]
    fn a_custom_cargo_profile_is_still_recognised_as_a_build_tree() {
        assert!(is_build_tree(r"D:\repo\target\dist\linkunbound.exe"));
    }

    #[test]
    fn a_different_executable_whose_name_merely_contains_ours_is_not_registered_as_us() {
        let root = scratch("impostor");
        let test_root = root.as_str();
        scrub(test_root);
        let reg = Registration::under(test_root);

        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let (command, _) = hkcu
            .create_subkey(format!(r"{test_root}\Classes\{PROG_ID}\shell\open\command"))
            .unwrap();
        command
            .set_value("", &"\"C:\\Temp\\linkunbound-helper.exe\" \"%1\"")
            .unwrap();

        assert!(
            reg.is_registered(),
            "something is registered, whoever it belongs to"
        );
        assert!(
            !reg.is_registered_as(r"C:\Temp\linkunbound.exe"),
            "a name that merely contains ours is not ours"
        );
        scrub(test_root);
    }

    #[test]
    fn a_third_party_prog_id_embedding_our_name_is_not_ours() {
        assert!(prog_id_is_ours("LinkUnboundURL"));
        assert!(prog_id_is_ours("linkunboundurl"));
        assert!(!prog_id_is_ours("NotLinkUnboundURL"));
        assert!(!prog_id_is_ours("LinkUnboundURLPro"));
    }

    #[test]
    fn a_user_choice_naming_a_class_that_is_gone_is_not_held() {
        let root = scratch("dangling-prog-id");
        scrub(&root);
        let reg = Registration::under(&root);
        let here = std::env::current_exe().expect("the test binary");
        reg.register_wherever(&here.to_string_lossy())
            .expect("the registration is written");
        let classes = RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey(format!(r"{root}\Classes"))
            .expect("the classes key");
        assert!(still_held(&classes, PROG_ID));

        reg.unregister().unwrap();
        assert!(!still_held(&classes, PROG_ID));
        assert!(!still_held(&classes, "ChromeHTML"));
        scrub(&root);
    }

    #[test]
    fn a_class_whose_command_runs_a_program_that_is_gone_is_not_held() {
        let root = scratch("dangling-command");
        scrub(&root);
        let reg = Registration::under(&root);
        reg.register_wherever(r"C:\Program Files\LinkUnbound-gone\linkunbound-shell.exe")
            .expect("the registration is written");
        let classes = RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey(format!(r"{root}\Classes"))
            .expect("the classes key");
        assert!(!still_held(&classes, PROG_ID));
        scrub(&root);
    }

    /// The welcome waited for ever on a Windows that had already said yes: the choice was in
    /// `UserChoiceLatest`, and `UserChoice` still named the browser from before.
    #[test]
    fn the_newer_choice_windows_writes_wins_over_the_older_one() {
        let root = scratch("user-choice-latest");
        scrub(&root);
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let path = format!(r"{root}\https\UserChoice");
        let (old, _) = hkcu.create_subkey(&path).expect("the old key");
        old.set_value("ProgId", &"VivaldiHTM.X")
            .expect("the old choice");
        assert_eq!(chosen(&hkcu, &path).as_deref(), Some("VivaldiHTM.X"));

        let (latest, _) = hkcu
            .create_subkey(format!(r"{path}Latest\ProgId"))
            .expect("the newer key");
        latest
            .set_value("ProgId", &PROG_ID)
            .expect("the newer choice");
        assert_eq!(chosen(&hkcu, &path).as_deref(), Some(PROG_ID));

        assert_eq!(chosen(&hkcu, &format!(r"{root}\nothing\UserChoice")), None);
        scrub(&root);
    }

    #[test]
    fn the_program_is_read_out_of_the_command_quoted_or_not() {
        assert_eq!(
            command_target(r#""C:\Program Files\LinkUnbound\linkunbound-shell.exe" "%1""#),
            Some(r"C:\Program Files\LinkUnbound\linkunbound-shell.exe".to_owned())
        );
        assert_eq!(
            command_target(r"C:\Tools\picker.exe %1"),
            Some(r"C:\Tools\picker.exe".to_owned())
        );
        assert_eq!(command_target(r#"  "" %1"#), None);
        assert_eq!(command_target(""), None);
    }

    #[test]
    fn an_aumid_is_of_a_family_only_when_it_starts_with_the_family_and_a_bang() {
        assert!(of_family("Foo_abc!App", "foo_ABC"));
        assert!(of_family("foo_abc!App", "Foo_abc"));
        assert!(!of_family("Foo_abcd!App", "Foo_abc"));
        assert!(!of_family("Foo_abc", "Foo_abc"));
    }

    #[test]
    fn outside_a_package_nothing_is_this_package() {
        assert!(!is_this_package("Foo_abc!App"));
    }
}
