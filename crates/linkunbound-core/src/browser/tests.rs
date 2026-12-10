#[cfg(test)]
use super::*;

/// A copy is made to be used, so it starts visible even when what it was copied from is
/// hidden — otherwise duplicating a hidden browser produces something that cannot be found.
#[test]
fn a_copy_starts_visible_whatever_it_was_copied_from() {
    let mut original = Browser {
        id: "chrome".to_owned(),
        name: "Google Chrome".to_owned(),
        exe: "chrome.exe".to_owned(),
        private_flag: Some("--incognito".to_owned()),
        hidden: true,
        ..Default::default()
    };

    assert!(
        !original.duplicated("custom-1".to_owned(), "x").hidden,
        "a copy of a hidden one is still there to be used"
    );

    original.hidden = false;
    assert!(!original.duplicated("custom-2".to_owned(), "x").hidden);
}

/// The picker lights the private icon on the strength of this, and the keyboard acts on it.
#[test]
fn private_is_offered_only_where_there_is_a_flag_to_do_it_with() {
    let mut browser = Browser {
        id: "chrome".to_owned(),
        name: "Google Chrome".to_owned(),
        exe: "chrome.exe".to_owned(),
        private_flag: Some("--incognito".to_owned()),
        ..Default::default()
    };
    assert!(browser.supports_private());

    browser.private_flag = None;
    assert!(!browser.supports_private());

    browser.private_flag = Some(String::new());
    assert!(
        !browser.supports_private(),
        "an empty flag is a field somebody left blank, not a way to open a private window"
    );
}

fn chrome() -> Browser {
    Browser {
        id: "chrome".to_owned(),
        name: "Chrome".to_owned(),
        exe: "chrome.exe".to_owned(),
        profiles: vec![Profile {
            id: "Profile 2".to_owned(),
            name: "Work".to_owned(),
            args: vec!["--profile-directory=Profile 2".to_owned()],
            ..Default::default()
        }],
        private_flag: Some("--incognito".to_owned()),
        ..Default::default()
    }
}

fn safari() -> Browser {
    Browser {
        id: "safari".to_owned(),
        name: "Safari".to_owned(),
        exe: "Safari.app".to_owned(),
        ..Default::default()
    }
}

#[test]
fn a_known_profile_and_a_private_window_compose_as_asked() {
    let args = chrome()
        .launch(Some("Profile 2"), true, "https://intranet.test")
        .unwrap();
    assert_eq!(
        args,
        [
            "--profile-directory=Profile 2",
            "--incognito",
            "https://intranet.test"
        ]
    );
}

#[test]
fn a_profile_that_vanished_refuses_instead_of_opening_the_default_one() {
    let refused = chrome()
        .launch(Some("Profile 7"), false, "https://intranet.test")
        .unwrap_err();
    assert_eq!(refused, LaunchRefused::ProfileGone("Profile 7".to_owned()));
}

#[test]
fn a_browser_that_cannot_go_private_refuses_instead_of_opening_in_the_open() {
    let refused = safari()
        .launch(None, true, "https://bank.test")
        .unwrap_err();
    assert_eq!(refused, LaunchRefused::PrivateImpossible);
}

#[test]
fn asking_for_nothing_special_still_works() {
    let args = safari()
        .launch(None, false, "https://example.test")
        .unwrap();
    assert_eq!(args, ["https://example.test"]);
}
