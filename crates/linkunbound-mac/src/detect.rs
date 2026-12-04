use std::path::{Path, PathBuf};

use linkunbound_core::{
    Browser, Profile, chromium_home_on_mac, id_for, private_flag_for, profiles_in,
};
use objc2::Message;
use objc2_app_kit::NSWorkspace;
use objc2_foundation::{NSArray, NSBundle, NSDictionary, NSLocale, NSString, NSURL};

/// Asked of a link rather than of a scheme: `LSCopyAllHandlersForURLScheme` is
/// the deprecated half of this pair and answers the same question.
const PROBE: &str = "https://example.com";

const WEB_SCHEMES: [&str; 2] = ["http", "https"];

/// Apple's own word for "I can open one of these, but opening them is not what
/// I am": terminals and editors register that way and are not destinations.
const NOT_A_BROWSER: [&str; 2] = ["alternate", "none"];

fn is_destination(bundle_id: &str, web_ranks: &[String]) -> bool {
    if crate::is_one_of_ours(bundle_id) {
        return false;
    }
    // A bundle whose declaration cannot be read is left to Launch Services,
    // which already answered that it opens links: dropping it there would take
    // somebody's browser out of the picker over a plist this could not parse.
    web_ranks.is_empty()
        || web_ranks
            .iter()
            .any(|rank| !NOT_A_BROWSER.contains(&rank.to_ascii_lowercase().as_str()))
}

fn text(value: Option<objc2::rc::Retained<NSString>>) -> Option<String> {
    value.map(|s| s.to_string()).filter(|s| !s.is_empty())
}

fn info_string(bundle: &NSBundle, key: &str) -> Option<String> {
    let value = bundle.objectForInfoDictionaryKey(&NSString::from_str(key))?;
    text(value.downcast::<NSString>().ok())
}

/// The Finder name, which is what 1.x stored and what the picker has always
/// shown. The bundle's own file name is the last resort.
fn name_of(bundle: &NSBundle, app: &Path) -> Option<String> {
    info_string(bundle, "CFBundleDisplayName")
        .or_else(|| info_string(bundle, "CFBundleName"))
        .or_else(|| app.file_stem().map(|s| s.to_string_lossy().into_owned()))
        .filter(|name| !name.is_empty())
}

fn strings_in(array: &NSArray) -> Vec<String> {
    array
        .iter()
        .filter_map(|value| text(value.downcast::<NSString>().ok()))
        .collect()
}

fn names_a_web_scheme(entry: &NSDictionary) -> bool {
    entry
        .objectForKey(&NSString::from_str("CFBundleURLSchemes"))
        .and_then(|schemes| schemes.downcast::<NSArray>().ok())
        .is_some_and(|schemes| {
            strings_in(&schemes)
                .iter()
                .any(|scheme| WEB_SCHEMES.contains(&scheme.to_ascii_lowercase().as_str()))
        })
}

/// An entry that names no rank is `Default`, which is what Apple documents and
/// what every browser here relies on.
fn rank_of(entry: &NSDictionary) -> String {
    entry
        .objectForKey(&NSString::from_str("LSHandlerRank"))
        .and_then(|rank| text(rank.downcast::<NSString>().ok()))
        .unwrap_or_else(|| "Default".to_owned())
}

fn web_ranks(bundle: &NSBundle) -> Vec<String> {
    let Some(info) = bundle.infoDictionary() else {
        return Vec::new();
    };
    let Some(types) = info.objectForKey(&NSString::from_str("CFBundleURLTypes")) else {
        return Vec::new();
    };
    let Ok(types) = types.downcast::<NSArray>() else {
        return Vec::new();
    };
    types
        .iter()
        .filter_map(|entry| entry.downcast::<NSDictionary>().ok())
        .filter(|entry| names_a_web_scheme(entry))
        .map(|entry| rank_of(&entry))
        .collect()
}

/// Chromium keeps its profiles beside the browser's own support directory, with
/// no `User Data` level in between as on Windows.
fn family_of(app: &Path) -> Option<&'static str> {
    chromium_home_on_mac(&app.file_name()?.to_string_lossy())
}

fn user_data_dir_under(app: &Path, home: &Path) -> Option<PathBuf> {
    Some(
        home.join("Library")
            .join("Application Support")
            .join(family_of(app)?),
    )
}

fn chromium_profiles_under(app: &Path, home: &Path) -> Vec<Profile> {
    let Some(dir) = user_data_dir_under(app, home) else {
        return Vec::new();
    };
    let Ok(raw) = std::fs::read_to_string(dir.join("Local State")) else {
        return Vec::new();
    };
    profiles_in(&raw)
}

#[must_use]
pub fn chromium_profiles(app: &str) -> Vec<Profile> {
    let Some(home) = std::env::var_os("HOME") else {
        return Vec::new();
    };
    chromium_profiles_under(Path::new(app), &PathBuf::from(home))
}

fn bundle_name(app: &Path) -> String {
    app.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn preferred(bundle_id: &str) -> Option<objc2::rc::Retained<NSURL>> {
    NSWorkspace::sharedWorkspace()
        .URLForApplicationWithBundleIdentifier(&NSString::from_str(bundle_id))
}

/// Where the app with this bundle id is installed, which is where its icon comes from.
#[must_use]
pub fn app_path(bundle_id: &str) -> Option<String> {
    text(preferred(bundle_id)?.path())
}

/// The name an app goes by, for an origin a rule saved as its bundle id.
#[must_use]
pub fn app_named(bundle_id: &str) -> Option<String> {
    let url = preferred(bundle_id)?;
    let path = text(url.path())?;
    let bundle = NSBundle::bundleWithURL(&url)?;
    let name = spoken_name(&bundle).or_else(|| name_of(&bundle, Path::new(&path)))?;
    Some(linkunbound_core::visible(&name))
}

/// The bundle id of the app that goes by this name, among the running ones and the folders
/// apps are installed in: a rule saved by name would stop matching when the language changes.
#[must_use]
pub fn bundle_id_named(name: &str) -> Option<String> {
    let running = NSWorkspace::sharedWorkspace().runningApplications();
    let by_running = running.iter().find_map(|app| {
        let shown = app.localizedName()?.to_string();
        linkunbound_core::same_name(&shown, name)
            .then(|| app.bundleIdentifier().map(|id| id.to_string()))
            .flatten()
    });
    by_running.or_else(|| {
        objc2::rc::autoreleasepool(|_| {
            installed_apps()
                .into_iter()
                .find_map(|app| named_as(&app, name))
        })
    })
}

fn installed_apps() -> Vec<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let folders = [
        Some(PathBuf::from("/Applications")),
        Some(PathBuf::from("/Applications/Utilities")),
        Some(PathBuf::from("/System/Applications")),
        Some(PathBuf::from("/System/Applications/Utilities")),
        home.map(|home| home.join("Applications")),
    ];
    folders
        .into_iter()
        .flatten()
        .filter_map(|folder| std::fs::read_dir(folder).ok())
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "app"))
        .collect()
}

fn named_as(app: &Path, name: &str) -> Option<String> {
    let url = NSURL::fileURLWithPath(&NSString::from_str(&app.to_string_lossy()));
    let bundle = NSBundle::bundleWithURL(&url)?;
    let shown = spoken_name(&bundle).or_else(|| name_of(&bundle, app))?;
    linkunbound_core::same_name(&shown, name)
        .then(|| text(bundle.bundleIdentifier()))
        .flatten()
}

/// In the person's language, not in this process's: Settings ships in English only, and asked
/// plainly the system answers «Notes» where the picker, reading the running app, says «Notas».
fn spoken_name(bundle: &NSBundle) -> Option<String> {
    let wanted = NSBundle::preferredLocalizationsFromArray_forPreferences(
        &bundle.localizations(),
        Some(&NSLocale::preferredLanguages()),
    );
    let table = NSString::from_str("InfoPlist");
    ["CFBundleDisplayName", "CFBundleName"]
        .into_iter()
        .find_map(|key| {
            let asked = NSString::from_str(key);
            let said = bundle
                .localizedStringForKey_value_table_localizations(
                    &asked,
                    None,
                    Some(&table),
                    &wanted,
                )
                .to_string();
            (!said.is_empty() && said != key).then_some(said)
        })
}

#[cfg(test)]
fn read_bundle(found: &NSURL) -> Option<Browser> {
    read_bundle_with(found, &chromium_profiles)
}

/// `profiles` answers for the bundle at the path it is given: the real ones read the user's
/// home, and a check may point them at another.
fn read_bundle_with(found: &NSURL, profiles: &dyn Fn(&str) -> Vec<Profile>) -> Option<Browser> {
    let bundle_id = text(NSBundle::bundleWithURL(found)?.bundleIdentifier())?;
    let url = preferred(&bundle_id).unwrap_or_else(|| found.retain());
    let path = text(url.path())?;
    let bundle = NSBundle::bundleWithURL(&url)?;
    if !is_destination(&bundle_id, &web_ranks(&bundle)) {
        return None;
    }
    let app = Path::new(&path);
    Some(Browser {
        id: id_for(&bundle_id),
        name: name_of(&bundle, app)?,
        private_flag: private_flag_for(&bundle_name(app)).map(str::to_owned),
        profiles: profiles(&path),
        exe: path,
        extra_args: Vec::new(),
        icon_path: None,
        custom: false,
        hidden: false,
        keys: Default::default(),
        hidden_profiles: Default::default(),
        profile_order: Default::default(),
    })
}

fn add_unseen(found: &mut Vec<Browser>, browser: Browser) {
    if !found.iter().any(|b| b.id == browser.id) {
        found.push(browser);
    }
}

#[must_use]
pub fn installed_browsers() -> Vec<Browser> {
    objc2::rc::autoreleasepool(|_| {
        let Some(probe) = NSURL::URLWithString(&NSString::from_str(PROBE)) else {
            return Vec::new();
        };
        browsers_among(
            NSWorkspace::sharedWorkspace().URLsForApplicationsToOpenURL(&probe),
            &chromium_profiles,
        )
    })
}

/// What `installed_browsers` makes of the apps Launch Services lists, in the order it lists
/// them: the first copy of a browser stays, and what is left is sorted by name.
fn browsers_among(
    urls: impl IntoIterator<Item = objc2::rc::Retained<NSURL>>,
    profiles: &dyn Fn(&str) -> Vec<Profile>,
) -> Vec<Browser> {
    let mut found: Vec<Browser> = Vec::new();
    for url in urls {
        if let Some(browser) = read_bundle_with(&url, profiles) {
            add_unseen(&mut found, browser);
        }
    }
    found.sort_by_key(|b| b.name.to_lowercase());
    found
}

#[cfg(test)]
mod tests {
    use super::{
        add_unseen, chromium_profiles, info_string, installed_browsers, is_destination,
        read_bundle, user_data_dir_under, web_ranks,
    };
    use linkunbound_core::Browser;
    use objc2_foundation::NSBundle;
    use std::path::Path;

    fn safari() -> objc2::rc::Retained<objc2_foundation::NSURL> {
        super::preferred("com.apple.Safari").expect("Safari is always there")
    }

    fn one(id: &str) -> Browser {
        Browser {
            id: id.to_owned(),
            name: id.to_owned(),
            exe: format!("/Applications/{id}.app"),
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

    fn ranked(ranks: &[&str]) -> Vec<String> {
        ranks.iter().map(|r| (*r).to_owned()).collect()
    }

    /// We register for the same schemes, so without this the picker offers itself as a
    /// destination and a link handed to it comes straight back. The 1.x identifier is refused
    /// too: an old copy still on the machine is no more a destination than this one.
    #[test]
    fn neither_this_copy_nor_the_one_1_x_installed_is_a_destination() {
        let browser = ranked(&["Default"]);
        assert!(is_destination("com.apple.Safari", &browser));
        assert!(is_destination("org.mozilla.firefox", &browser));
        assert!(!is_destination("dev.rgdevment.linkunbound", &browser));
        assert!(!is_destination("DEV.RGDEVMENT.LINKUNBOUND", &browser));
        assert!(!is_destination("com.rgdevment.linkunbound", &browser));
    }

    /// Launch Services answers with everything that *can* open a link, which on this machine
    /// meant a terminal in the picker. `Alternate` is how those apps say so themselves.
    #[test]
    fn an_app_that_merely_accepts_links_is_not_offered_as_a_browser() {
        assert!(!is_destination(
            "com.googlecode.iterm2",
            &ranked(&["Alternate"])
        ));
        assert!(!is_destination("com.example.editor", &ranked(&["None"])));
        assert!(!is_destination(
            "com.example.editor",
            &ranked(&["alternate"])
        ));
        assert!(is_destination("com.apple.Safari", &ranked(&["Default"])));
        assert!(is_destination("com.example.browser", &ranked(&["Owner"])));
    }

    /// Firefox declares one entry per scheme, and a browser that ranks itself plainly for one
    /// of them is a destination whatever it says about the other.
    #[test]
    fn one_entry_that_claims_the_web_plainly_is_enough() {
        assert!(is_destination(
            "org.mozilla.firefox",
            &ranked(&["Alternate", "Default"])
        ));
    }

    #[test]
    fn a_bundle_id_is_shown_by_the_name_of_its_app() {
        assert_eq!(
            super::app_named("com.apple.Safari").as_deref(),
            Some("Safari")
        );
        assert_eq!(super::app_named("test.linkunbound.nothing-installed"), None);
        assert_eq!(
            super::bundle_id_named("safari").as_deref(),
            Some("com.apple.Safari")
        );
        assert_eq!(super::bundle_id_named("no app is called this"), None);
        if let Some(notes) = super::app_named("com.apple.Notes") {
            let spanish = objc2_foundation::NSLocale::preferredLanguages()
                .firstObject()
                .is_some_and(|first| first.to_string().starts_with("es"));
            assert_eq!(notes, if spanish { "Notas" } else { "Notes" });
        }
        if let Some(whatsapp) = super::app_named("net.whatsapp.WhatsApp") {
            assert_eq!(
                whatsapp, "WhatsApp",
                "the direction mark it ships with is not shown"
            );
        }
    }

    /// Dropping a browser over a plist this could not parse takes somebody's browser out of
    /// the picker; Launch Services already answered that it opens links.
    #[test]
    fn a_bundle_that_declares_nothing_readable_is_left_to_launch_services() {
        assert!(is_destination("com.example.browser", &[]));
    }

    /// The path carries no `User Data` level here, and looking for the Windows one found
    /// nothing: every Chromium browser reported a single nameless profile.
    #[test]
    fn each_chromium_family_is_looked_for_where_it_actually_keeps_its_profiles() {
        let of = |app: &str| {
            user_data_dir_under(Path::new(app), Path::new("/Users/test"))
                .map(|d| d.to_string_lossy().into_owned())
                .unwrap_or_default()
        };
        assert!(
            of("/Applications/Google Chrome.app").ends_with("Application Support/Google/Chrome")
        );
        assert!(
            of("/Applications/Microsoft Edge.app").ends_with("Application Support/Microsoft Edge")
        );
        assert!(
            of("/Applications/Brave Browser.app")
                .ends_with("Application Support/BraveSoftware/Brave-Browser")
        );
        assert!(of("/Applications/Vivaldi.app").ends_with("Application Support/Vivaldi"));
    }

    #[test]
    fn each_chrome_channel_keeps_its_own_profiles() {
        let of = |app: &str| {
            user_data_dir_under(Path::new(app), Path::new("/Users/test"))
                .map(|d| d.to_string_lossy().into_owned())
                .unwrap_or_default()
        };
        assert!(of("/Applications/Google Chrome Canary.app").ends_with("Google/Chrome Canary"));
        assert!(of("/Applications/Google Chrome Beta.app").ends_with("Google/Chrome Beta"));
        assert!(of("/Applications/Google Chrome Dev.app").ends_with("Google/Chrome Dev"));
        assert!(of("/Applications/Google Chrome.app").ends_with("Google/Chrome"));
    }

    #[test]
    fn the_other_chromium_families_keep_their_profiles_where_they_do() {
        let of = |app: &str| {
            user_data_dir_under(Path::new(app), Path::new("/Users/test"))
                .map(|d| d.to_string_lossy().into_owned())
                .unwrap_or_default()
        };
        assert!(of("/Applications/Chromium.app").ends_with("Application Support/Chromium"));
        assert!(of("/Applications/Arc.app").ends_with("Application Support/Arc/User Data"));
        assert!(of("/Applications/Opera.app").ends_with("com.operasoftware.Opera"));
        assert!(of("/Applications/Opera GX.app").ends_with("com.operasoftware.OperaGX"));
        assert!(
            of("/Users/marc/Applications/Firefox.app").is_empty(),
            "a name is not a path"
        );
        assert!(of("/Users/operations/Applications/Firefox.app").is_empty());
        assert!(of("/Users/ana/chrome-downloads/Safari.app").is_empty());
        assert!(of("/Applications").is_empty());
    }

    /// Edge is Chromium but keeps its profiles somewhere of its own, and the generic marker
    /// would send it to Chrome's directory: the profiles shown would be another browser's.
    #[test]
    fn edge_is_not_sent_to_the_directory_chrome_keeps() {
        let edge = user_data_dir_under(
            Path::new("/Applications/Microsoft Edge.app"),
            Path::new("/Users/test"),
        )
        .expect("a place");
        assert!(!edge.to_string_lossy().contains("Google"));
    }

    #[test]
    fn a_browser_outside_the_chromium_families_reports_no_profiles() {
        assert!(chromium_profiles("/Applications/Firefox.app").is_empty());
        assert!(chromium_profiles("/Applications/Safari.app").is_empty());
        let home = std::path::PathBuf::from(std::env::var_os("HOME").expect("a home"));
        for app in [
            "/Applications/Google Chrome.app",
            "/Applications/Vivaldi.app",
        ] {
            assert_eq!(
                chromium_profiles(app),
                super::chromium_profiles_under(Path::new(app), &home),
                "{app}: the profiles are whatever this home holds"
            );
        }
    }

    fn scratch(name: &str) -> std::path::PathBuf {
        let dir =
            std::env::temp_dir().join(format!("linkunbound-detect-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a scratch directory");
        dir
    }

    #[test]
    fn the_profiles_are_read_from_local_state_beside_the_support_directory() {
        let home = scratch("home");
        let chrome = home
            .join("Library")
            .join("Application Support")
            .join("Google")
            .join("Chrome");
        std::fs::create_dir_all(&chrome).expect("a support directory");
        std::fs::write(
            chrome.join("Local State"),
            r#"{"profile":{"info_cache":{"Default":{"name":"Personal"},"Profile 1":{"name":"Work"}}}}"#,
        )
        .expect("a local state");

        let mut found =
            super::chromium_profiles_under(Path::new("/Applications/Google Chrome.app"), &home);
        found.sort_by(|a, b| a.id.cmp(&b.id));
        let named: Vec<(&str, &str)> = found
            .iter()
            .map(|p| (p.id.as_str(), p.name.as_str()))
            .collect();
        assert_eq!(named, [("Default", "Personal"), ("Profile 1", "Work")]);
        assert!(
            found
                .iter()
                .all(|p| p.args == [format!("--profile-directory={}", p.id)])
        );
        assert!(
            super::chromium_profiles_under(Path::new("/Applications/Firefox.app"), &home)
                .is_empty()
        );
        assert!(
            super::chromium_profiles_under(Path::new("/Applications/Brave Browser.app"), &home)
                .is_empty(),
            "a family with no local state yet has no profiles"
        );
        let _ = std::fs::remove_dir_all(&home);
    }

    fn fake_bundle(
        dir: &Path,
        name: &str,
        plist: &str,
    ) -> objc2::rc::Retained<objc2_foundation::NSURL> {
        let app = dir.join(name);
        std::fs::create_dir_all(app.join("Contents").join("MacOS")).expect("a bundle");
        std::fs::write(
            app.join("Contents").join("Info.plist"),
            format!(
                r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>{plist}</dict></plist>"#
            ),
        )
        .expect("a plist");
        objc2_foundation::NSURL::fileURLWithPath(&objc2_foundation::NSString::from_str(
            &app.to_string_lossy(),
        ))
    }

    const WEB: &str = r#"<key>CFBundleURLTypes</key><array><dict><key>CFBundleURLSchemes</key><array><string>HTTP</string><string>https</string></array>{rank}</dict></array>"#;

    fn web(rank: &str) -> String {
        WEB.replace("{rank}", rank)
    }

    /// The same table Windows pins against synthetic registry entries: a bundle that says it
    /// opens links only as a fallback is left out, one that declares nothing readable is left
    /// to Launch Services, and the family is read from the bundle's name.
    #[test]
    fn a_bundle_becomes_a_browser_and_a_fallback_opener_is_left_out() {
        let dir = scratch("bundles");
        let plain = fake_bundle(
            &dir,
            "Plain.app",
            &format!(
                r#"<key>CFBundleIdentifier</key><string>com.example.plain</string>{}"#,
                web("")
            ),
        );
        let read = read_bundle(&plain).expect("a browser");
        assert_eq!(read.id, "com-example-plain");
        assert_eq!(read.name, "Plain", "no display name, so the file's own");
        assert!(read.private_flag.is_none());
        assert!(read.profiles.is_empty());
        assert!(read.exe.ends_with("Plain.app"));

        let alternate = fake_bundle(
            &dir,
            "Alt.app",
            &format!(
                r#"<key>CFBundleIdentifier</key><string>com.example.alt</string><key>CFBundleDisplayName</key><string>Alt Editor</string>{}"#,
                web("<key>LSHandlerRank</key><string>Alternate</string>")
            ),
        );
        assert!(
            read_bundle(&alternate).is_none(),
            "an editor that merely accepts links"
        );

        let odd = fake_bundle(
            &dir,
            "Odd.app",
            r#"<key>CFBundleIdentifier</key><string>com.example.odd</string><key>CFBundleName</key><string>Odd Browser</string><key>CFBundleURLTypes</key><string>nonsense</string>"#,
        );
        let read = read_bundle(&odd).expect("left to Launch Services");
        assert_eq!(read.name, "Odd Browser");

        let chrome = fake_bundle(
            &dir,
            "Fake Chrome.app",
            &format!(
                r#"<key>CFBundleIdentifier</key><string>com.example.fakechrome</string>{}"#,
                web("")
            ),
        );
        let read = read_bundle(&chrome).expect("a browser");
        assert_eq!(read.private_flag.as_deref(), Some("--incognito"));

        let nameless = fake_bundle(&dir, "Nameless.app", &web(""));
        assert!(
            read_bundle(&nameless).is_none(),
            "no identifier, nothing to launch by"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_real_bundle_reads_back_its_name_and_the_rank_it_claims_for_the_web() {
        use objc2_foundation::{NSBundle, NSString};
        let safari = super::preferred("com.apple.Safari").expect("Safari is always there");
        let bundle = NSBundle::bundleWithURL(&safari).expect("a bundle");
        let path = std::path::PathBuf::from(safari.path().expect("a path").to_string());
        assert_eq!(super::name_of(&bundle, &path).as_deref(), Some("Safari"));
        let ranks = super::web_ranks(&bundle);
        assert!(!ranks.is_empty(), "Safari declares http and https");
        assert!(ranks.iter().all(|r| !r.is_empty()));
        assert!(super::is_destination("com.apple.Safari", &ranks));
        assert_eq!(super::text(Some(NSString::from_str(""))), None);
        assert_eq!(
            super::text(Some(NSString::from_str("x"))).as_deref(),
            Some("x")
        );
        assert_eq!(super::text(None), None);
        let dir = scratch("ours");
        let ours = fake_bundle(
            &dir,
            "LinkUnbound.app",
            &format!(
                r#"<key>CFBundleIdentifier</key><string>{}</string>{}"#,
                crate::OWN_BUNDLE_IDS[0],
                web("<key>LSHandlerRank</key><string>Owner</string>")
            ),
        );
        assert!(
            super::read_bundle(&ours).is_none(),
            "this app is never a destination"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_browser_is_named_by_the_copy_the_system_would_launch() {
        let safari = super::preferred("com.apple.Safari").expect("Safari is always there");
        let path = safari.path().expect("a path").to_string();
        assert!(path.ends_with("Safari.app"), "{path}");
        assert!(super::preferred("com.example.nothing.installed").is_none());
    }

    #[test]
    fn safari_declares_itself_a_browser_and_only_for_the_web() {
        let bundle = NSBundle::bundleWithURL(&safari()).expect("a bundle");
        assert_eq!(
            info_string(&bundle, "CFBundleIdentifier").as_deref(),
            Some("com.apple.Safari")
        );
        assert_eq!(info_string(&bundle, "LinkUnboundNeverWroteThis"), None);
        let ranks = web_ranks(&bundle);
        assert!(
            !ranks.is_empty() && ranks.iter().all(|r| r == "Default"),
            "{ranks:?}"
        );
        assert!(
            ranks.len() <= 2,
            "one entry per web scheme at most: {ranks:?}"
        );
        assert!(
            web_ranks(&NSBundle::mainBundle()).is_empty(),
            "a test binary declares nothing"
        );
    }

    #[test]
    fn safari_is_read_as_the_browser_it_is() {
        let read = read_bundle(&safari()).expect("a browser");
        assert_eq!(read.id, "com-apple-safari");
        assert_eq!(read.name, "Safari");
        assert!(read.exe.ends_with("Safari.app"), "{}", read.exe);
        assert!(read.profiles.is_empty());
        assert!(read.private_flag.is_none());
    }

    #[test]
    fn a_browser_listed_twice_by_launch_services_is_offered_once() {
        let mut found = Vec::new();
        add_unseen(&mut found, one("com-apple-safari"));
        add_unseen(&mut found, one("com-apple-safari"));
        add_unseen(&mut found, one("org-mozilla-firefox"));
        let ids: Vec<&str> = found.iter().map(|b| b.id.as_str()).collect();
        assert_eq!(ids, ["com-apple-safari", "org-mozilla-firefox"]);
    }

    fn id_and_name(id: &str, name: &str) -> String {
        format!(
            r#"<key>CFBundleIdentifier</key><string>{id}</string><key>CFBundleDisplayName</key><string>{name}</string>"#
        )
    }

    /// The apps Launch Services lists, as bundles in a folder of their own: which become
    /// browsers, under what name, id, program, private switch and profiles, and in what order.
    #[test]
    fn the_apps_launch_services_lists_become_the_browsers_a_machine_has() {
        let dir = scratch("listed");
        let home = scratch("listed-home");
        let support = home.join("Library").join("Application Support");
        for (folder, state) in [
            (
                "Google/Chrome",
                r#"{"profile":{"info_cache":{"Profile 1":{"name":"Work"},"Default":{"name":"Personal"}}}}"#,
            ),
            (
                "Microsoft Edge",
                r#"{"profile":{"info_cache":{"Default":{"name":"Me"}}}}"#,
            ),
        ] {
            std::fs::create_dir_all(support.join(folder)).expect("a support folder");
            std::fs::write(support.join(folder).join("Local State"), state).expect("a state");
        }
        let web_default = web("");
        let urls = vec![
            fake_bundle(
                &dir,
                "Zeta.app",
                &format!(
                    r#"{}<key>CFBundleName</key><string>Zeta Name</string>{web_default}"#,
                    id_and_name("dev.linkunbound.test.zeta", "Zeta Display")
                ),
            ),
            fake_bundle(
                &dir,
                "Firefox.app",
                &format!(
                    r#"<key>CFBundleIdentifier</key><string>dev.linkunbound.test.firefox</string>{web_default}"#
                ),
            ),
            fake_bundle(
                &dir,
                "Editor.app",
                &format!(
                    r#"{}{}"#,
                    id_and_name("dev.linkunbound.test.editor", "Editor"),
                    web("<key>LSHandlerRank</key><string>Alternate</string>")
                ),
            ),
            fake_bundle(
                &dir,
                "Microsoft Edge.app",
                &format!(
                    r#"<key>CFBundleIdentifier</key><string>dev.linkunbound.test.edge</string>{web_default}"#
                ),
            ),
            fake_bundle(
                &dir,
                "LinkUnbound.app",
                &format!(
                    r#"<key>CFBundleIdentifier</key><string>{}</string>{web_default}"#,
                    crate::OWN_BUNDLE_IDS[0]
                ),
            ),
            fake_bundle(
                &dir,
                "Google Chrome.app",
                &format!(
                    r#"<key>CFBundleIdentifier</key><string>dev.linkunbound.test.chrome</string>{web_default}"#
                ),
            ),
            fake_bundle(
                &dir,
                "Firefox Copy.app",
                &format!(
                    r#"<key>CFBundleIdentifier</key><string>dev.linkunbound.test.firefox</string>{web_default}"#
                ),
            ),
        ];

        let found = super::browsers_among(urls, &|app| {
            super::chromium_profiles_under(Path::new(app), &home)
        });

        let seen: Vec<(&str, &str, Option<&str>)> = found
            .iter()
            .map(|b| (b.id.as_str(), b.name.as_str(), b.private_flag.as_deref()))
            .collect();
        assert_eq!(
            seen,
            [
                (
                    "dev-linkunbound-test-firefox",
                    "Firefox",
                    Some("-private-window")
                ),
                (
                    "dev-linkunbound-test-chrome",
                    "Google Chrome",
                    Some("--incognito")
                ),
                (
                    "dev-linkunbound-test-edge",
                    "Microsoft Edge",
                    Some("-inprivate")
                ),
                ("dev-linkunbound-test-zeta", "Zeta Display", None),
            ],
            "sorted by name; the display name over the bundle name; the first copy stays; an editor and this app are left out"
        );
        assert!(found[0].exe.ends_with("/Firefox.app"), "{}", found[0].exe);
        let profiles = |browser: &Browser| -> Vec<(String, String)> {
            browser
                .profiles
                .iter()
                .map(|p| (p.id.clone(), p.name.clone()))
                .collect()
        };
        assert_eq!(
            profiles(&found[1]),
            [
                ("Default".to_owned(), "Personal".to_owned()),
                ("Profile 1".to_owned(), "Work".to_owned())
            ]
        );
        assert_eq!(
            profiles(&found[2]),
            [("Default".to_owned(), "Me".to_owned())]
        );
        assert!(found[0].profiles.is_empty() && found[3].profiles.is_empty());
        assert!(
            found
                .iter()
                .all(|b| !b.custom && !b.hidden && b.extra_args.is_empty())
        );
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&home);
    }

    /// The ones added by hand come first in what the picker offers, then what was detected.
    #[test]
    fn what_was_added_by_hand_comes_before_what_was_detected() {
        let dir = scratch("added");
        let urls = vec![
            fake_bundle(
                &dir,
                "Beta.app",
                &format!(
                    r#"{}{}"#,
                    id_and_name("dev.linkunbound.test.beta", "Beta"),
                    web("")
                ),
            ),
            fake_bundle(
                &dir,
                "Alpha.app",
                &format!(
                    r#"{}{}"#,
                    id_and_name("dev.linkunbound.test.alpha", "Alpha"),
                    web("")
                ),
            ),
        ];
        let mut mine = one("custom-1");
        mine.custom = true;

        let all = linkunbound_core::merge(super::browsers_among(urls, &|_| Vec::new()), &[mine]);

        let ids: Vec<&str> = all.iter().map(|b| b.id.as_str()).collect();
        assert_eq!(
            ids,
            [
                "custom-1",
                "dev-linkunbound-test-alpha",
                "dev-linkunbound-test-beta"
            ]
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn whatever_is_installed_carries_a_launchable_path() {
        let installed = installed_browsers();
        assert!(
            installed.iter().any(|b| b.id == "com-apple-safari"),
            "Safari is always there"
        );
        for browser in installed {
            assert!(!browser.exe.is_empty());
            assert!(!browser.id.is_empty());
            assert!(!browser.name.is_empty());
            assert!(
                Path::new(&browser.exe).exists(),
                "{} names nothing on disk",
                browser.exe
            );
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
