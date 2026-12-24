use linkunbound_core::{Browser, merge};

pub struct Found {
    pub browsers: Vec<Browser>,
    pub added: usize,
    pub removed: usize,
}

pub fn rescanned(detected: Vec<Browser>, saved: &[Browser]) -> Found {
    let known = |id: &str| saved.iter().any(|b| b.id == id);
    let removed = saved
        .iter()
        .filter(|b| !b.custom && !detected.iter().any(|d| d.id == b.id))
        .count();
    let mut browsers = merge(detected.clone(), saved);
    // With no detected browser saved, the list on screen was detection itself: nothing is new.
    // Counted on what the list shows: a browser already added by hand is folded in, not new.
    let added = if saved.iter().any(|b| !b.custom) {
        browsers.iter().filter(|b| !known(&b.id)).count()
    } else {
        0
    };
    for browser in browsers.iter_mut().filter(|b| !b.custom) {
        // Detection owns whether a known browser opens privately, and the form hides the field
        // once it has a value: a wrong one could otherwise only be cleared by resetting everything.
        if let Some(known) = detected
            .iter()
            .find(|d| d.id == browser.id)
            .and_then(|d| d.private_flag.clone())
        {
            browser.private_flag = Some(known);
        }
    }
    Found {
        browsers,
        added,
        removed,
    }
}

#[cfg(test)]
mod tests {
    use super::rescanned;
    use crate::tests::{custom, detected};
    use crate::{keep_in, save_in};
    use linkunbound_core::{Profile, Store};

    /// Forgetting every detected entry would take the name, arguments, icon and
    /// place the person had given each one, and what they hid stays hidden.
    #[test]
    fn a_rescan_keeps_what_was_hidden_and_everything_else_the_person_set() {
        let mut chrome = detected("chrome");
        chrome.name = "Work".to_owned();
        chrome.extra_args = vec!["--new-window".to_owned()];
        chrome.hidden = true;
        let saved = vec![
            detected("firefox"),
            chrome,
            custom("custom-1"),
            detected("gone"),
        ];

        let found = rescanned(
            vec![detected("chrome"), detected("firefox"), detected("brave")],
            &saved,
        );

        let ids: Vec<&str> = found.browsers.iter().map(|b| b.id.as_str()).collect();
        assert_eq!(
            ids,
            ["firefox", "chrome", "custom-1", "brave"],
            "order is kept"
        );
        let chrome = &found.browsers[1];
        assert_eq!(chrome.name, "Work");
        assert_eq!(chrome.extra_args, ["--new-window"]);
        assert!(chrome.hidden);
        assert_eq!((found.added, found.removed), (1, 1));

        let first = rescanned(vec![detected("chrome"), detected("firefox")], &[]);
        assert_eq!(
            (first.added, first.removed),
            (0, 0),
            "nothing saved, nothing new"
        );
        let (mut mine, mut store) = (custom("custom-1"), detected("store"));
        (mine.exe, store.exe) = ("C:/Apps/s.exe".to_owned(), r"C:\Apps\s.exe".to_owned());
        let folded = rescanned(vec![detected("chrome"), store], &[detected("chrome"), mine]);
        assert_eq!(
            (folded.browsers.len(), folded.added),
            (2, 0),
            "added by hand"
        );

        let only_mine = rescanned(vec![detected("chrome")], &[custom("custom-1")]);
        assert_eq!(
            only_mine.added, 0,
            "only my own browsers saved, nothing detected"
        );

        let mut typed = detected("chrome");
        typed.private_flag = Some("--private".to_owned());
        let fixed = rescanned(vec![detected("chrome")], &[typed]);
        assert_eq!(
            fixed.browsers[0].private_flag.as_deref(),
            Some("--incognito")
        );

        let mut unknown = detected("comet");
        unknown.private_flag = None;
        let mut mine = detected("comet");
        mine.private_flag = Some("--incognito".to_owned());
        let kept = rescanned(vec![unknown], &[mine]);
        assert_eq!(
            kept.browsers[0].private_flag.as_deref(),
            Some("--incognito"),
            "what detection does not know stays as the person typed it"
        );
    }

    #[test]
    fn a_rescan_keeps_the_order_of_the_profiles_the_person_set() {
        let profile = |id: &str| Profile {
            id: id.to_owned(),
            name: id.to_owned(),
            ..Default::default()
        };
        let mut chrome = detected("chrome");
        chrome.profiles = vec![profile("Alpha"), profile("Beta")];
        let mut saved = chrome.clone();
        saved.profile_order = vec!["Beta".to_owned(), "Alpha".to_owned()];

        let found = rescanned(vec![chrome], &[saved]);

        assert_eq!(found.browsers[0].profile_order, ["Beta", "Alpha"]);
        let ids: Vec<&str> = found.browsers[0]
            .profiles
            .iter()
            .map(|p| p.id.as_str())
            .collect();
        assert_eq!(ids, ["Beta", "Alpha"]);
    }

    #[test]
    fn a_rescan_keeps_a_hidden_profile_hidden() {
        let mut chrome = detected("chrome");
        chrome.profiles.push(Profile {
            id: "Profile 1".to_owned(),
            name: "Home".to_owned(),
            ..Default::default()
        });
        chrome.hidden_profiles.insert("Profile 1".to_owned());

        let found = rescanned(
            vec![{
                let mut fresh = chrome.clone();
                fresh.hidden_profiles.clear();
                fresh
            }],
            &[chrome],
        );

        assert!(found.browsers[0].hidden_profiles.contains("Profile 1"));
    }

    #[test]
    fn a_color_the_person_chose_survives_a_detection() {
        let saved = crate::editing::profile_colored_in(
            vec![detected("chrome")],
            "chrome",
            "Default",
            Some("#AABBCC"),
        )
        .expect("a color");

        let found = rescanned(vec![detected("chrome")], &saved);
        let merged = linkunbound_core::merge(vec![detected("chrome")], &saved);

        for browsers in [&found.browsers, &merged] {
            assert_eq!(
                browsers[0]
                    .profile_colors
                    .get("Default")
                    .map(String::as_str),
                Some("#aabbcc")
            );
        }
    }

    #[test]
    fn a_browser_missing_from_the_list_stays_saved_until_the_person_looks_again() {
        let dir = tempfile::tempdir().expect("a folder");
        let store = Store::at(dir.path());
        let renamed = linkunbound_core::Browser {
            name: "Work".to_owned(),
            detected_name: Some("Google Chrome".to_owned()),
            renamed: true,
            extra_args: vec!["--new-window".to_owned()],
            keys: [(String::new(), 'W')].into(),
            ..detected("chrome")
        };
        let mut config = store.browsers().expect("should read");
        config.browsers = vec![renamed.clone()];
        store.save_browsers(&config).expect("should save");
        let before = store.browsers().expect("should read").browsers;

        keep_in(&store, Vec::new()).expect("should save");

        let saved = store.browsers().expect("should read").browsers;
        assert_eq!(saved, before);
        let back = linkunbound_core::merge(vec![detected("chrome")], &saved);
        assert_eq!(back[0].name, "Work");
        assert_eq!(back[0].extra_args, ["--new-window"]);

        save_in(&store, |_| Vec::new()).expect("should save");
        assert!(store.browsers().expect("should read").browsers.is_empty());
    }
}
