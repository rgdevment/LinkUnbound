#[cfg(test)]
use super::{Browser, Profile, merge};

fn browser(id: &str, exe: &str) -> Browser {
    Browser {
        id: id.to_owned(),
        name: id.to_owned(),
        exe: exe.to_owned(),
        ..Default::default()
    }
}

fn kept_with_profiles() -> Browser {
    let profile = |id: &str, name: &str| Profile {
        id: id.to_owned(),
        name: name.to_owned(),
        ..Default::default()
    };
    Browser {
        profiles: vec![profile("Default", "Personal"), profile("Profile 1", "Work")],
        keys: [("Default".to_owned(), '1'), ("Profile 1".to_owned(), 'w')].into(),
        profile_order: vec!["Profile 1".to_owned(), "Default".to_owned()],
        profile_colors: [("Profile 1".to_owned(), "#cf4040".to_owned())].into(),
        hidden_profiles: ["Default".to_owned()].into(),
        ..browser("chrome", "C:/Old/chrome.exe")
    }
}

#[test]
fn a_browser_left_unread_keeps_the_profiles_and_everything_hung_on_them() {
    let detected = vec![Browser {
        profiles_guarded: Some(crate::Guarded::Unasked),
        ..browser("chrome", "C:/New/chrome.exe")
    }];
    let saved = vec![kept_with_profiles()];

    let out = merge(detected, &saved);

    assert_eq!(out[0].exe, "C:/New/chrome.exe");
    let ids: Vec<&str> = out[0].profiles.iter().map(|p| p.id.as_str()).collect();
    assert_eq!(
        ids,
        ["Profile 1", "Default"],
        "in the order the person gave"
    );
    assert_eq!(out[0].keys, saved[0].keys);
    assert_eq!(out[0].profile_order, saved[0].profile_order);
    assert_eq!(out[0].profile_colors, saved[0].profile_colors);
    assert_eq!(out[0].hidden_profiles, saved[0].hidden_profiles);
    assert_eq!(out[0].profiles_guarded, Some(crate::Guarded::Unasked));
}

#[test]
fn a_browser_that_was_read_and_found_empty_still_drops_the_old_profiles() {
    let detected = vec![browser("chrome", "C:/New/chrome.exe")];
    let saved = vec![kept_with_profiles()];

    let out = merge(detected, &saved);

    assert!(out[0].profiles.is_empty());
    assert!(out[0].keys.is_empty());
    assert!(out[0].profile_order.is_empty());
    assert!(out[0].profiles_guarded.is_none());
}

#[test]
fn a_copy_is_never_marked_as_left_unread() {
    let original = Browser {
        profiles_guarded: Some(crate::Guarded::Refused),
        ..browser("chrome", "C:/chrome.exe")
    };
    assert_eq!(
        original
            .duplicated("custom-1".to_owned(), "x")
            .profiles_guarded,
        None
    );
}

#[test]
fn the_guarded_mark_is_neither_written_nor_read() {
    let marked = Browser {
        profiles_guarded: Some(crate::Guarded::Refused),
        ..browser("chrome", "C:/chrome.exe")
    };
    let json = serde_json::to_string(&marked).unwrap();
    assert!(!json.contains("guarded"), "{json}");

    let injected = r#"{"id":"chrome","name":"Chrome","exe":"c.exe","profiles_guarded":"Refused"}"#;
    let read: Browser = serde_json::from_str(injected).unwrap();
    assert_eq!(read.profiles_guarded, None);
}
