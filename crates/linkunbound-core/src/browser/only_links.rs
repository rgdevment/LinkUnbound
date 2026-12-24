use super::{Browser, Profile, merge_on};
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
