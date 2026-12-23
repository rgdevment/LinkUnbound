use super::{Browser, Profile, merge_on, with_the_unseen_on};
use linkunbound_platform::fake::{MacLike, System};

const ARC: &str = "/Applications/Arc.app";

fn with_a_profile(id: &str, exe: &str) -> Browser {
    Browser {
        id: id.to_owned(),
        name: id.to_owned(),
        exe: exe.to_owned(),
        private_flag: Some("--incognito".to_owned()),
        profiles: vec![Profile {
            id: "Default".to_owned(),
            name: "Mine".to_owned(),
            args: vec!["--profile-directory=Default".to_owned()],
            ..Default::default()
        }],
        keys: [("Default".to_owned(), 'A')].into(),
        ..Default::default()
    }
}

fn system() -> System<MacLike> {
    System::new().with_only_links(ARC)
}

#[test]
fn saved_with_a_profile_and_a_private_flag_it_is_one_row_on_the_same_key() {
    let found = Browser {
        private_flag: None,
        profiles: Vec::new(),
        ..with_a_profile("arc", ARC)
    };
    for saved_at in [ARC, "/Users/ana/Downloads/Arc.app"] {
        let saved = with_a_profile("arc", saved_at);
        let arc = merge_on(&system(), vec![found.clone()], &[saved]).remove(0);
        assert_eq!(arc.exe, ARC);
        assert!(arc.profiles.is_empty(), "{saved_at}");
        assert!(!arc.supports_private(), "{saved_at}");
        assert_eq!(arc.key_for(None), Some('A'), "{saved_at}");
        assert_eq!(arc.keys.len(), 1, "{saved_at}");
    }
}

#[test]
fn found_for_the_first_time_or_added_by_hand_it_offers_no_profile_and_no_private_window() {
    let new = merge_on(&system(), vec![with_a_profile("arc", ARC)], &[]).remove(0);
    let mine = Browser {
        custom: true,
        ..with_a_profile("mine", ARC)
    };
    let mine = merge_on(&system(), Vec::new(), &[mine]).remove(0);
    for arc in [new, mine] {
        assert!(arc.profiles.is_empty(), "{}", arc.id);
        assert!(!arc.supports_private(), "{}", arc.id);
    }
}

#[test]
fn every_other_browser_keeps_its_profiles_and_its_private_window() {
    for exe in [
        "/Applications/Dia.app",
        "/Applications/Google Chrome.app",
        "/Applications/Firefox.app",
    ] {
        let kept = with_a_profile("other", exe);
        let other = merge_on(&system(), vec![kept.clone()], &[kept]).remove(0);
        assert_eq!(other.profiles.len(), 1, "{exe}");
        assert!(other.supports_private(), "{exe}");
        assert_eq!(other.key_for(Some("Default")), Some('A'), "{exe}");
    }
}

#[test]
fn saved_and_not_found_it_stays_one_row_offered_nowhere_and_comes_back_on_its_key() {
    let other = Browser {
        keys: Default::default(),
        ..with_a_profile("other", "/Applications/Firefox.app")
    };
    let saved = [with_a_profile("arc", ARC), other.clone()];

    let listed = merge_on(&system(), vec![other.clone()], &saved);
    assert!(listed.iter().all(|b| b.id != "arc"), "not offered");

    let kept = with_the_unseen_on(&system(), listed, &saved);
    assert_eq!(kept[0].id, "arc", "in its place");
    assert!(kept[0].profiles.is_empty());
    assert!(!kept[0].supports_private());
    assert_eq!(kept[0].keys, [(String::new(), 'A')].into());

    let found = with_a_profile("arc", ARC);
    let back = merge_on(&system(), vec![found, other], &kept);
    assert_eq!(back[0].id, "arc");
    assert!(back[0].profiles.is_empty());
    assert!(!back[0].supports_private());
    assert_eq!(back[0].key_for(None), Some('A'));
}

/// With the app gone from the disk nothing says it is one, and what was saved waits as it was.
#[test]
fn gone_from_the_disk_and_back_it_is_one_row_on_its_key() {
    let saved = [with_a_profile("arc", ARC)];
    let gone = System::<MacLike>::new();

    let listed = merge_on(&gone, Vec::new(), &saved);
    assert!(listed.is_empty(), "not offered");
    let kept = with_the_unseen_on(&gone, listed, &saved);
    assert_eq!(kept, saved);

    let back = merge_on(&system(), vec![with_a_profile("arc", ARC)], &kept).remove(0);
    assert!(back.profiles.is_empty());
    assert!(!back.supports_private());
    assert_eq!(back.key_for(None), Some('A'));
}

#[test]
fn a_key_of_its_profile_given_away_while_it_was_missing_stays_with_the_other() {
    let other = Browser {
        profiles: Vec::new(),
        keys: [(String::new(), 'A')].into(),
        ..with_a_profile("other", "/Applications/Firefox.app")
    };

    let kept = with_the_unseen_on(&system(), vec![other], &[with_a_profile("arc", ARC)]);

    assert!(kept[0].keys.is_empty());
    assert_eq!(kept[1].key_for(None), Some('A'));
}
