use std::path::Path;

use linkunbound_core::{Consent, Guarded, guarded_on_mac, left_unread, macos_major};
use objc2::rc::Retained;
use objc2_foundation::{NSBundle, NSString, NSURL, NSUserDefaults};

use crate::profiles::{Found, folder_of, profiles_for};

pub(crate) trait Consents {
    fn of(&self, folder: &str) -> Option<Consent>;
    fn keep(&self, folder: &str, consent: Consent);
}

pub(crate) struct Kept;

const KEY: &str = "ProfilesRead";

fn key_for(folder: &str) -> String {
    format!("{KEY}.{folder}")
}

fn defaults() -> Retained<NSUserDefaults> {
    #[cfg(test)]
    {
        tests::suite()
    }
    #[cfg(not(test))]
    {
        NSUserDefaults::standardUserDefaults()
    }
}

impl Consents for Kept {
    fn of(&self, folder: &str) -> Option<Consent> {
        defaults()
            .stringForKey(&NSString::from_str(&key_for(folder)))
            .and_then(|said| Consent::parse(&said.to_string()))
    }

    #[allow(unsafe_code)]
    fn keep(&self, folder: &str, consent: Consent) {
        unsafe {
            defaults().setObject_forKey(
                Some(&NSString::from_str(consent.as_str())),
                &NSString::from_str(&key_for(folder)),
            );
        }
    }
}

#[allow(unsafe_code)]
pub(crate) fn running_macos_major() -> Option<u32> {
    let mut written = [0u8; 32];
    let mut length = written.len();
    let read = unsafe {
        libc::sysctlbyname(
            c"kern.osrelease".as_ptr(),
            written.as_mut_ptr().cast(),
            &raw mut length,
            std::ptr::null_mut(),
            0,
        )
    };
    if read != 0 {
        return None;
    }
    let text = written.get(..length)?;
    let text = text.split(|byte| *byte == 0).next()?;
    macos_major(std::str::from_utf8(text).ok()?)
}

pub(crate) fn guarded_profiles(
    bundle_id: &str,
    app: &Path,
    home: &Path,
    major: Option<u32>,
    consents: &dyn Consents,
) -> Found {
    let Some(folder) = folder_of(bundle_id, app) else {
        return Found::default();
    };
    if let Some(guarded) = left_unread(guarded_on_mac(folder, major), consents.of(folder)) {
        return Found::unread(guarded);
    }
    let found = profiles_for(bundle_id, app, home);
    if found.guarded == Some(Guarded::Refused) {
        consents.keep(folder, Consent::Refused);
    }
    found
}

pub(crate) fn ask_with(bundle_id: &str, app: &Path, consents: &dyn Consents) -> bool {
    let Some(folder) = folder_of(bundle_id, app) else {
        return false;
    };
    consents.keep(folder, Consent::Asked);
    true
}

/// The person asked, in tabear's own words, to read the profiles of the browser at `app`.
#[must_use]
pub fn ask_to_read_profiles(app: &str) -> bool {
    let url = NSURL::fileURLWithPath(&NSString::from_str(app));
    let Some(bundle_id) = NSBundle::bundleWithURL(&url)
        .and_then(|bundle| bundle.bundleIdentifier())
        .map(|id| id.to_string())
    else {
        return false;
    };
    ask_with(&bundle_id, Path::new(app), &Kept)
}

#[cfg(test)]
mod tests {
    use super::{Consents, Kept, ask_with, guarded_profiles, running_macos_major};
    use crate::profiles::Found;
    use linkunbound_core::{Consent, Guarded};
    use objc2::rc::Retained;
    use objc2_foundation::{NSString, NSUserDefaults};
    use std::cell::RefCell;
    use std::collections::BTreeMap;
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};

    const SUITE: &str = "dev.rgdevment.linkunbound.tests.access";

    pub(super) fn suite() -> Retained<NSUserDefaults> {
        use objc2::AllocAnyThread;
        NSUserDefaults::initWithSuiteName(NSUserDefaults::alloc(), Some(&NSString::from_str(SUITE)))
            .expect("a suite of our own")
    }

    #[derive(Default)]
    struct Said(RefCell<BTreeMap<String, Consent>>);

    impl Consents for Said {
        fn of(&self, folder: &str) -> Option<Consent> {
            self.0.borrow().get(folder).copied()
        }

        fn keep(&self, folder: &str, consent: Consent) {
            self.0.borrow_mut().insert(folder.to_owned(), consent);
        }
    }

    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("linkunbound-access-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a scratch directory");
        dir
    }

    fn app(name: &str) -> PathBuf {
        std::env::temp_dir()
            .join("linkunbound-fake-apps")
            .join(name)
    }

    fn support(home: &Path) -> PathBuf {
        home.join("Library").join("Application Support")
    }

    fn chrome_state(home: &Path) -> PathBuf {
        let state = support(home)
            .join("Google")
            .join("Chrome")
            .join("Local State");
        std::fs::create_dir_all(state.parent().expect("a parent")).expect("a folder");
        std::fs::write(
            &state,
            r#"{"profile":{"info_cache":{"Default":{"name":"Personal"}}}}"#,
        )
        .expect("a state");
        state
    }

    fn chrome(home: &Path, major: Option<u32>, said: &Said) -> Found {
        guarded_profiles(
            "com.google.Chrome",
            &app("Google Chrome.app"),
            home,
            major,
            said,
        )
    }

    #[test]
    fn a_guarded_folder_is_not_touched_until_the_person_asks() {
        let home = scratch("unasked");
        chrome_state(&home);
        let said = Said::default();

        let found = chrome(&home, Some(27), &said);

        assert_eq!(found.guarded, Some(Guarded::Unasked));
        assert!(found.profiles.is_empty());
        assert!(found.sources.is_empty(), "nothing to watch either");
        assert_eq!(said.of("Google/Chrome"), None);
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn once_asked_the_guarded_folder_is_read() {
        let home = scratch("asked");
        let state = chrome_state(&home);
        let said = Said::default();
        assert!(ask_with(
            "com.google.Chrome",
            &app("Google Chrome.app"),
            &said
        ));

        let found = chrome(&home, Some(27), &said);

        assert_eq!(found.guarded, None);
        assert_eq!(found.order(), ["Default"]);
        assert_eq!(found.sources, [state]);
        assert_eq!(said.of("Google/Chrome"), Some(Consent::Asked));
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn before_macos_27_the_folder_is_read_without_asking() {
        let home = scratch("older");
        chrome_state(&home);

        let found = chrome(&home, Some(26), &Said::default());

        assert_eq!(found.guarded, None);
        assert_eq!(found.order(), ["Default"]);
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn a_refused_read_is_remembered_and_not_tried_again() {
        let home = scratch("refused");
        let state = chrome_state(&home);
        std::fs::set_permissions(&state, std::fs::Permissions::from_mode(0o000)).expect("locked");
        let said = Said::default();
        said.keep("Google/Chrome", Consent::Asked);

        let found = chrome(&home, Some(27), &said);
        assert_eq!(found.guarded, Some(Guarded::Refused));
        assert!(found.profiles.is_empty());
        assert!(found.sources.is_empty());
        assert_eq!(said.of("Google/Chrome"), Some(Consent::Refused));

        std::fs::set_permissions(&state, std::fs::Permissions::from_mode(0o644)).expect("unlocked");
        let again = chrome(&home, Some(27), &said);
        assert_eq!(
            again.guarded,
            Some(Guarded::Refused),
            "only the person retries"
        );
        assert!(again.profiles.is_empty());

        assert!(ask_with(
            "com.google.Chrome",
            &app("Google Chrome.app"),
            &said
        ));
        assert_eq!(chrome(&home, Some(27), &said).order(), ["Default"]);
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn an_unguarded_folder_macos_refuses_is_left_alone_from_then_on() {
        let home = scratch("unguarded-refused");
        let state = support(&home).join("Vivaldi").join("Local State");
        std::fs::create_dir_all(state.parent().expect("a parent")).expect("a folder");
        std::fs::write(&state, "{}").expect("a state");
        std::fs::set_permissions(&state, std::fs::Permissions::from_mode(0o000)).expect("locked");
        let said = Said::default();

        let found = guarded_profiles(
            "com.vivaldi.Vivaldi",
            &app("Vivaldi.app"),
            &home,
            Some(27),
            &said,
        );

        assert_eq!(found.guarded, Some(Guarded::Refused));
        assert_eq!(said.of("Vivaldi"), Some(Consent::Refused));
        std::fs::set_permissions(&state, std::fs::Permissions::from_mode(0o644)).expect("unlocked");
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn firefox_waits_for_the_person_like_chrome() {
        let home = scratch("gecko");
        let ini = support(&home).join("Firefox").join("profiles.ini");
        std::fs::create_dir_all(ini.parent().expect("a parent")).expect("a folder");
        std::fs::write(&ini, "[Profile0]\nName=A\nIsRelative=1\nPath=Profiles/a\n").expect("ini");
        let said = Said::default();

        let found = guarded_profiles(
            "org.mozilla.firefox",
            &app("Firefox.app"),
            &home,
            Some(27),
            &said,
        );

        assert_eq!(found.guarded, Some(Guarded::Unasked));
        assert!(found.sources.is_empty());
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn a_browser_with_no_folder_has_nothing_to_ask_for() {
        let said = Said::default();
        assert!(!ask_with("com.apple.Safari", &app("Safari.app"), &said));
        let home = scratch("safari");
        assert_eq!(
            guarded_profiles(
                "com.apple.Safari",
                &app("Safari.app"),
                &home,
                Some(27),
                &said
            ),
            Found::default()
        );
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn what_is_kept_survives_in_the_defaults() {
        let folder = format!("Test/{}", std::process::id());
        assert_eq!(Kept.of(&folder), None);
        Kept.keep(&folder, Consent::Asked);
        assert_eq!(Kept.of(&folder), Some(Consent::Asked));
        Kept.keep(&folder, Consent::Refused);
        assert_eq!(Kept.of(&folder), Some(Consent::Refused));
        NSUserDefaults::standardUserDefaults()
            .removePersistentDomainForName(&NSString::from_str(SUITE));
    }

    #[test]
    fn the_running_macos_says_its_major_number() {
        assert!(running_macos_major().is_some_and(|major| major >= 11));
    }
}
