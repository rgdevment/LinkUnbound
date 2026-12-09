//! What each row of the picker says: its names, its profile's badge and its group.

use linkunbound_core::Browser;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Listed {
    pub browser_id: String,
    pub profile_id: Option<String>,
    /// Never shortened: «Open with» compares by it and the notices say it.
    pub name: String,
    pub short: String,
    pub profile: String,
    pub initial: String,
    pub color: String,
    pub picture: Option<String>,
    pub icon: Option<String>,
    pub can_private: bool,
    /// The key the person gave this row, if any.
    pub key: Option<char>,
    pub first_of_group: bool,
    pub siblings: usize,
    pub only_browser: bool,
}

impl Listed {
    #[must_use]
    pub fn shown_name(&self) -> String {
        if self.short.is_empty() {
            short_name(&self.name)
        } else {
            self.short.clone()
        }
    }

    fn profile_on_top(&self) -> bool {
        self.only_browser && !self.profile.is_empty()
    }

    #[must_use]
    pub fn title(&self) -> String {
        if self.profile_on_top() {
            self.profile.clone()
        } else {
            self.shown_name()
        }
    }

    #[must_use]
    pub fn under(&self) -> String {
        if self.profile_on_top() {
            self.shown_name()
        } else {
            self.profile.clone()
        }
    }
}

#[must_use]
pub fn destinations(browsers: &[Browser]) -> Vec<Listed> {
    let shown: Vec<&Browser> = browsers
        .iter()
        .filter(|b| !b.hidden && !b.shown_rows().is_empty())
        .collect();
    let shorts = short_names(&shown);
    let only_browser = shown.len() == 1;
    shown
        .iter()
        .zip(shorts)
        .flat_map(|(browser, short)| {
            let base = Listed {
                browser_id: browser.id.clone(),
                name: browser.name.clone(),
                short,
                can_private: browser.supports_private(),
                key: browser.key_for(None),
                first_of_group: true,
                only_browser,
                ..Listed::default()
            };
            let rows = browser.shown_rows();
            let siblings = rows.len().saturating_sub(1);
            rows.into_iter()
                .enumerate()
                .map(|(at, profile)| match profile {
                    None => base.clone(),
                    Some(profile) => Listed {
                        profile_id: Some(profile.id.clone()),
                        profile: profile.name.clone(),
                        initial: profile.initial(),
                        color: browser.badge_color(profile),
                        picture: profile.picture.clone(),
                        key: browser.key_for(Some(&profile.id)),
                        first_of_group: at == 0,
                        siblings,
                        ..base.clone()
                    },
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

/// A name the person wrote stays as written; two detected browsers alike say how each came.
fn short_names(browsers: &[&Browser]) -> Vec<String> {
    let plain: Vec<String> = browsers
        .iter()
        .map(|b| {
            if b.renamed {
                b.name.trim().to_owned()
            } else {
                short_name(&b.name)
            }
        })
        .collect();
    let by_channel = tagged(browsers, &plain, &plain, |b| {
        channel_of(b).map(str::to_owned)
    });
    tagged(browsers, &plain, &by_channel, |b| install_folder(&b.exe))
}

fn tagged(
    browsers: &[&Browser],
    plain: &[String],
    names: &[String],
    tag: impl Fn(&Browser) -> Option<String>,
) -> Vec<String> {
    let alike = |at: usize| {
        names
            .iter()
            .enumerate()
            .any(|(other, name)| other != at && name.eq_ignore_ascii_case(&names[at]))
    };
    (0..names.len())
        .map(|at| match tag(browsers[at]) {
            Some(tag) if !browsers[at].renamed && alike(at) => format!("{} ({tag})", plain[at]),
            _ => names[at].clone(),
        })
        .collect()
}

fn channel_of(browser: &Browser) -> Option<&'static str> {
    let exe = browser.exe.replace('\\', "/").to_lowercase();
    let through_flatpak = exe.rsplit('/').next() == Some("flatpak")
        || browser.extra_args.iter().any(|a| a == "flatpak");
    if exe.contains("/windowsapps/") {
        Some("Store")
    } else if exe.contains("/flatpak/") || through_flatpak {
        Some("Flatpak")
    } else if exe.starts_with("/snap/") || exe.contains("/snap/bin/") {
        Some("Snap")
    } else if exe.ends_with(".appimage") {
        Some("AppImage")
    } else {
        None
    }
}

fn install_folder(exe: &str) -> Option<String> {
    const EVERY_INSTALL: [&str; 9] = [
        "application",
        "bin",
        "sbin",
        "macos",
        "contents",
        "usr",
        "local",
        "lib",
        "lib64",
    ];
    let path = exe.trim().trim_matches('"').replace('\\', "/");
    let bundle = path.to_lowercase().ends_with(".app");
    let folders: Vec<&str> = path
        .split('/')
        .rev()
        .skip(usize::from(!bundle))
        .filter(|f| !f.is_empty() && !f.ends_with(':'))
        .collect();
    let telling = folders
        .iter()
        .find(|f| !EVERY_INSTALL.contains(&f.to_lowercase().as_str()))
        .map(|f| f.strip_suffix(".app").unwrap_or(f).to_owned());
    telling.or_else(|| {
        let parent = path.rsplit_once('/')?.0;
        (!folders.is_empty()).then(|| parent.to_owned())
    })
}

/// The names the maker-less rule below would get wrong.
const SHORT_NAMES: [(&str, &str); 8] = [
    ("Firefox Developer Edition", "Firefox Dev"),
    ("Nightly", "Firefox Nightly"),
    ("Brave Browser Beta", "Brave Beta"),
    ("Brave Browser Nightly", "Brave Nightly"),
    ("Brave Browser Dev", "Brave Dev"),
    ("Opera Stable", "Opera"),
    ("Opera Internet Browser", "Opera"),
    ("Opera GX Stable", "Opera GX"),
];

/// What a detected browser is called among friends; a name the person wrote never comes here.
#[must_use]
pub fn short_name(name: &str) -> String {
    let known = |name: &str| {
        SHORT_NAMES
            .iter()
            .find(|(full, _)| full.eq_ignore_ascii_case(name))
            .map(|(_, short)| (*short).to_owned())
    };
    let name = name.trim();
    let bare = ["Google ", "Mozilla ", "Microsoft "]
        .iter()
        .find_map(|maker| name.strip_prefix(maker))
        .map_or(name, str::trim);
    known(name).or_else(|| known(bare)).unwrap_or_else(|| {
        let short = [" Web Browser", " Browser"]
            .iter()
            .find_map(|tail| bare.strip_suffix(tail))
            .unwrap_or(bare)
            .trim();
        if short.is_empty() { name } else { short }.to_owned()
    })
}

#[cfg(test)]
mod tests {
    use super::{Listed, destinations, short_name};
    use crate::show_rows;
    use linkunbound_core::{Browser, Profile};

    fn headless() {
        i_slint_backend_testing::init_no_event_loop();
    }

    #[test]
    fn a_browser_goes_by_its_own_name() {
        for (full, short) in [
            ("Google Chrome", "Chrome"),
            ("Mozilla Firefox", "Firefox"),
            ("Microsoft Edge", "Edge"),
            ("Brave Browser", "Brave"),
            ("Vivaldi", "Vivaldi"),
            ("Google Chrome Beta", "Chrome Beta"),
            ("Opera GX", "Opera GX"),
        ] {
            assert_eq!(short_name(full), short, "{full}");
        }
    }

    #[test]
    fn the_table_and_the_maker_less_rule_name_every_known_browser() {
        for (full, short) in [
            ("Google Chrome", "Chrome"),
            ("Google Chrome Beta", "Chrome Beta"),
            ("Microsoft Edge Dev", "Edge Dev"),
            ("Mozilla Firefox ESR", "Firefox ESR"),
            ("Firefox Developer Edition", "Firefox Dev"),
            ("Nightly", "Firefox Nightly"),
            ("Brave Browser Nightly", "Brave Nightly"),
            ("Opera Stable", "Opera"),
            ("Opera GX Stable", "Opera GX"),
            ("Opera Internet Browser", "Opera"),
            ("Firefox Web Browser", "Firefox"),
            ("Zen Browser", "Zen"),
            ("Tor Browser", "Tor"),
            ("Vivaldi", "Vivaldi"),
            ("Arc", "Arc"),
        ] {
            assert_eq!(short_name(full), short, "{full}");
        }
    }

    #[test]
    fn a_name_that_would_shorten_to_nothing_stays_whole() {
        assert_eq!(short_name("Browser"), "Browser");
        assert_eq!(short_name("Google "), "Google");
        assert_eq!(short_name("   "), "");
    }

    fn browser(id: &str, profiles: &[&str], private: bool) -> Browser {
        Browser {
            id: id.to_owned(),
            name: id.to_owned(),
            exe: format!("{id}.exe"),
            profiles: profiles
                .iter()
                .map(|p| Profile {
                    id: (*p).to_owned(),
                    name: (*p).to_owned(),
                    ..Default::default()
                })
                .collect(),
            private_flag: private.then(|| "--incognito".to_owned()),
            ..Default::default()
        }
    }

    #[test]
    fn a_browser_with_profiles_becomes_one_row_each() {
        let rows = destinations(&[browser("chrome", &["Default", "Work"], true)]);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[1].profile, "Work");
        assert_eq!(rows[1].profile_id.as_deref(), Some("Work"));
    }

    #[test]
    fn a_browser_without_profiles_is_a_single_row() {
        let rows = destinations(&[browser("firefox", &[], true)]);
        assert_eq!(rows.len(), 1);
        assert!(rows[0].profile_id.is_none());
    }

    #[test]
    fn a_hidden_browser_never_reaches_the_picker() {
        let hidden = Browser {
            hidden: true,
            keys: Default::default(),
            hidden_profiles: Default::default(),
            profile_order: Default::default(),
            ..browser("edge", &[], true)
        };
        assert!(destinations(&[hidden]).is_empty());
    }

    #[test]
    fn a_browser_that_cannot_open_privately_says_so_up_front() {
        let rows = destinations(&[browser("odd", &[], false)]);
        assert!(!rows[0].can_private);
    }

    fn named(id: &str, name: &str, exe: &str, profiles: &[&str]) -> Browser {
        Browser {
            name: name.to_owned(),
            exe: exe.to_owned(),
            ..browser(id, profiles, true)
        }
    }

    fn shown_by_slint(rows: &[Listed]) -> Vec<crate::Destination> {
        use slint::Model;

        headless();
        let window = crate::Picker::new().expect("a window");
        show_rows(&window, rows);
        window.get_rows().iter().collect()
    }

    #[test]
    fn a_name_the_person_wrote_is_never_shortened() {
        let mine = Browser {
            renamed: true,
            ..named("chrome", " Google trabajo ", "chrome.exe", &[])
        };
        let rows = destinations(&[mine]);
        assert_eq!(rows[0].short, "Google trabajo");
        assert_eq!(rows[0].title(), "Google trabajo");
        let slint = shown_by_slint(&rows);
        assert_eq!(slint[0].short, "Google trabajo");
        assert_eq!(slint[0].title, "Google trabajo");
    }

    #[test]
    fn a_profile_named_like_a_maker_is_shown_untouched() {
        let mut one = named("chrome", "Google Chrome", "chrome.exe", &[]);
        one.profiles = vec![Profile {
            id: "p".to_owned(),
            name: "Google trabajo".to_owned(),
            ..Default::default()
        }];
        let rows = destinations(&[one]);
        assert_eq!(rows[0].profile, "Google trabajo");
        assert_eq!(rows[0].title(), "Google trabajo");
        assert_eq!(shown_by_slint(&rows)[0].title, "Google trabajo");
    }

    #[test]
    fn a_detected_developer_edition_comes_out_as_firefox_dev() {
        let dev = named("dev", "Firefox Developer Edition", "dev.exe", &[]);
        let rows = destinations(&[dev]);
        assert_eq!(rows[0].short, "Firefox Dev");
        assert_eq!(rows[0].shown_name(), "Firefox Dev");
    }

    fn colors_of(browser: &Browser) -> Vec<(String, String)> {
        destinations(std::slice::from_ref(browser))
            .into_iter()
            .map(|r| (r.profile_id.expect("a profile"), r.color))
            .collect()
    }

    #[test]
    fn a_profile_has_the_same_color_on_every_detection() {
        let first = browser("chrome", &["Default", "Work", "Gym"], true);
        let mut again = browser("chrome", &["Gym", "Default", "Work"], true);
        again.profiles.reverse();
        let mut one = colors_of(&first);
        let mut other = colors_of(&again);
        one.sort();
        other.sort();
        assert_eq!(one, other);
        assert!(one.iter().all(|(_, color)| color.starts_with('#')));
    }

    #[test]
    fn the_color_the_person_chose_beats_the_browsers_and_that_beats_the_derived_one() {
        let mut one = browser("chrome", &["Default", "Work", "Gym"], true);
        one.profiles[0].color = Some("#112233".to_owned());
        one.profiles[1].color = Some("#445566".to_owned());
        one.profile_colors
            .insert("Work".to_owned(), "#AABBCC".to_owned());
        let derived = one.profiles[2].derived_color();

        let rows = destinations(&[one]);
        assert_eq!(rows[0].color, "#112233");
        assert_eq!(rows[1].color, "#aabbcc");
        assert_eq!(rows[2].color, derived);

        let slint = shown_by_slint(&rows);
        assert_eq!(slint[0].color, slint::Color::from_rgb_u8(0x11, 0x22, 0x33));
        assert_eq!(slint[1].color, slint::Color::from_rgb_u8(0xaa, 0xbb, 0xcc));
    }

    #[test]
    fn with_one_browser_the_profile_is_the_title() {
        let rows = destinations(&[named(
            "chrome",
            "Google Chrome",
            "chrome.exe",
            &["Personal", "Work"],
        )]);
        assert!(rows.iter().all(|r| r.only_browser));
        assert_eq!(rows[1].title(), "Work");
        assert_eq!(rows[1].under(), "Chrome");
        let slint = shown_by_slint(&rows);
        assert_eq!(slint[1].title, "Work");
        assert_eq!(slint[1].under, "Chrome");
        assert!(slint[1].only_browser);
    }

    #[test]
    fn a_single_browser_with_a_single_profile_still_shows_the_profile() {
        let rows = destinations(&[named(
            "chrome",
            "Google Chrome",
            "chrome.exe",
            &["Personal"],
        )]);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].title(), "Personal");
        assert_eq!(rows[0].under(), "Chrome");
    }

    #[test]
    fn with_two_browsers_the_title_is_the_browser_and_the_profile_goes_under() {
        let rows = destinations(&[
            named("chrome", "Google Chrome", "chrome.exe", &["Personal"]),
            named("edge", "Microsoft Edge", "edge.exe", &["Work"]),
        ]);
        assert!(rows.iter().all(|r| !r.only_browser));
        assert_eq!(rows[0].title(), "Chrome");
        assert_eq!(rows[0].under(), "Personal");
        let slint = shown_by_slint(&rows);
        assert_eq!(slint[1].title, "Edge");
        assert_eq!(slint[1].under, "Work");
    }

    #[test]
    fn a_lone_browser_without_profiles_is_titled_by_its_name() {
        let rows = destinations(&[named("firefox", "Mozilla Firefox", "firefox.exe", &[])]);
        assert_eq!(rows[0].title(), "Firefox");
        assert_eq!(rows[0].under(), "");
    }

    #[test]
    fn the_first_row_of_a_browser_opens_its_group_and_counts_the_visible_siblings() {
        let mut chrome = browser("chrome", &["A", "B", "C"], true);
        chrome.hidden_profiles.insert("B".to_owned());
        let rows = destinations(&[chrome, browser("firefox", &[], true)]);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0].profile, "A");
        assert!(rows[0].first_of_group);
        assert_eq!(rows[0].siblings, 1);
        assert_eq!(rows[1].profile, "C");
        assert!(!rows[1].first_of_group);
        assert_eq!(rows[1].siblings, 1);
        assert!(rows[2].first_of_group);
        assert_eq!(rows[2].siblings, 0);

        let slint = shown_by_slint(&rows);
        assert!(slint[0].first);
        assert!(!slint[1].first);
        assert_eq!(slint[1].siblings, 1);
        assert_eq!(slint[2].siblings, 0);
    }

    #[test]
    fn a_store_copy_next_to_an_installed_one_says_how_it_came() {
        let rows = destinations(&[
            named(
                "a",
                "Mozilla Firefox",
                r"C:\Program Files\Mozilla Firefox\firefox.exe",
                &[],
            ),
            named(
                "b",
                "Firefox",
                r"C:\Program Files\WindowsApps\Mozilla.Firefox_1.0_x64__n80bbvh6b1yt2\VFS\ProgramFiles\Firefox Package Root\firefox.exe",
                &[],
            ),
        ]);
        assert_eq!(rows[0].short, "Firefox");
        assert_eq!(rows[1].short, "Firefox (Store)");
    }

    #[test]
    fn two_copies_of_unknown_origin_fall_back_to_their_install_folder() {
        let rows = destinations(&[
            named(
                "a",
                "Mozilla Firefox",
                r"C:\Program Files\Mozilla Firefox\firefox.exe",
                &[],
            ),
            named("b", "Firefox", r"D:\Apps\Firefox Portable\firefox.exe", &[]),
        ]);
        assert_eq!(rows[0].short, "Firefox (Mozilla Firefox)");
        assert_eq!(rows[1].short, "Firefox (Firefox Portable)");
    }

    #[test]
    fn a_renamed_browser_in_a_collision_keeps_its_name() {
        let mine = Browser {
            renamed: true,
            ..named("a", "Firefox", r"C:\Mine\firefox.exe", &[])
        };
        let store = named(
            "b",
            "Mozilla Firefox",
            r"C:\Program Files\WindowsApps\Mozilla.Firefox_1\firefox.exe",
            &[],
        );
        let rows = destinations(&[mine, store]);
        assert_eq!(rows[0].short, "Firefox");
        assert_eq!(rows[1].short, "Firefox (Store)");
    }

    #[test]
    fn a_detected_copy_alike_a_renamed_one_says_where_it_lives() {
        let mine = Browser {
            renamed: true,
            ..named("a", "Firefox", r"C:\Mine\firefox.exe", &[])
        };
        let found = named(
            "b",
            "Mozilla Firefox",
            r"C:\Program Files\Mozilla Firefox\firefox.exe",
            &[],
        );
        let rows = destinations(&[mine, found]);
        assert_eq!(rows[0].short, "Firefox");
        assert_eq!(rows[1].short, "Firefox (Mozilla Firefox)");
    }

    #[test]
    fn two_copies_in_folders_every_install_has_are_told_apart_by_their_path() {
        let rows = destinations(&[
            named("a", "Firefox", "/usr/bin/firefox", &[]),
            named("b", "Firefox", "/usr/local/bin/firefox", &[]),
        ]);
        assert_eq!(rows[0].short, "Firefox (/usr/bin)");
        assert_eq!(rows[1].short, "Firefox (/usr/local/bin)");
    }

    #[test]
    fn two_mac_bundles_alike_are_told_apart_by_the_bundle() {
        let rows = destinations(&[
            named("a", "Firefox", "/Applications/Firefox.app", &[]),
            named("b", "Firefox", "/Applications/Firefox Copy.app", &[]),
        ]);
        assert_eq!(rows[0].short, "Firefox (Firefox)");
        assert_eq!(rows[1].short, "Firefox (Firefox Copy)");
    }

    #[test]
    fn two_copies_from_the_same_channel_fall_back_to_their_folder() {
        let rows = destinations(&[
            named(
                "a",
                "Firefox",
                r"C:\Program Files\WindowsApps\Mozilla.Firefox_1\firefox.exe",
                &[],
            ),
            named(
                "b",
                "Firefox",
                r"C:\Program Files\WindowsApps\Mozilla.Firefox_2\firefox.exe",
                &[],
            ),
        ]);
        assert_eq!(rows[0].short, "Firefox (Mozilla.Firefox_1)");
        assert_eq!(rows[1].short, "Firefox (Mozilla.Firefox_2)");
    }

    #[test]
    fn flatpak_and_snap_copies_are_named_by_their_channel() {
        let rows = destinations(&[
            named("a", "Mozilla Firefox", "/usr/bin/firefox", &[]),
            named("b", "Firefox", "/usr/bin/flatpak", &[]),
            named("c", "Firefox Web Browser", "/snap/bin/firefox", &[]),
        ]);
        assert_eq!(rows[0].short, "Firefox");
        assert_eq!(rows[1].short, "Firefox (Flatpak)");
        assert_eq!(rows[2].short, "Firefox (Snap)");
    }

    #[test]
    fn an_app_row_keeps_the_maker_less_name() {
        let app = Listed {
            name: "Microsoft Word".into(),
            first_of_group: true,
            ..Default::default()
        };
        assert_eq!(app.shown_name(), "Word");
        assert_eq!(app.title(), "Word");
        assert_eq!(app.under(), "");
    }

    #[test]
    fn a_row_without_a_profile_has_no_badge_and_no_picture() {
        let rows = destinations(&[named("firefox", "Mozilla Firefox", "firefox.exe", &[])]);
        assert_eq!(rows[0].initial, "");
        assert_eq!(rows[0].color, "");
        assert!(rows[0].picture.is_none());
        let slint = shown_by_slint(&rows);
        assert_eq!(slint[0].picture.size().width, 0);
        assert_eq!(slint[0].initial, "");
    }

    #[test]
    fn a_destination_carries_the_profile_the_launcher_will_need() {
        let rows: Vec<Listed> = destinations(&[browser("chrome", &["Work"], true)]);
        assert_eq!(rows[0].browser_id, "chrome");
        assert_eq!(rows[0].profile_id.as_deref(), Some("Work"));
    }
}
