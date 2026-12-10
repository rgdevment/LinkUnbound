use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LaunchRefused {
    #[error("the profile {0} is no longer there")]
    ProfileGone(String),
    #[error("this browser cannot open a private window")]
    PrivateImpossible,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub args: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// Never read back from the saved file, which could point it anywhere; every scan finds it.
    #[serde(skip)]
    pub picture: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_default: bool,
}

pub const BADGE_COLORS: [&str; 8] = [
    "#3b74f2", "#1c9366", "#d96f1e", "#c2489b", "#7a5be0", "#0b8f9e", "#a8860a", "#cf4040",
];

impl Profile {
    #[must_use]
    pub fn initial(&self) -> String {
        let first = |text: &str| text.chars().find(|c| c.is_alphanumeric());
        first(&self.name)
            .or_else(|| first(&self.id))
            .and_then(|c| c.to_uppercase().next())
            .map(String::from)
            .unwrap_or_default()
    }

    #[must_use]
    pub fn derived_color(&self) -> &'static str {
        BADGE_COLORS[stable_fnv1a(&self.id) as usize % BADGE_COLORS.len()]
    }
}

fn stable_fnv1a(text: &str) -> u32 {
    text.bytes().fold(0x811c_9dc5, |hash, byte| {
        (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193)
    })
}

#[must_use]
pub fn hex_color(raw: &str) -> Option<String> {
    let digits = raw.trim().strip_prefix('#')?;
    (digits.len() == 6 && digits.bytes().all(|b| b.is_ascii_hexdigit()))
        .then(|| format!("#{}", digits.to_ascii_lowercase()))
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Browser {
    pub id: String,
    pub name: String,
    pub exe: String,
    #[serde(default)]
    pub profiles: Vec<Profile>,
    #[serde(default)]
    pub extra_args: Vec<String>,
    /// Declared at detection, never guessed: browsers treat an unknown switch as a URL.
    #[serde(default)]
    pub private_flag: Option<String>,
    /// Where to read the icon from when it is not the executable itself.
    #[serde(default)]
    pub icon_path: Option<String>,
    /// Added by hand, so the registry cannot confirm or refresh it.
    #[serde(default)]
    pub custom: bool,
    /// Kept out of the picker without being forgotten.
    #[serde(default)]
    pub hidden: bool,
    /// The key the person gave each row in the picker, by profile id, or by "" for a browser with
    /// none. Kept here rather than on the profile, which every scan rebuilds.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub keys: std::collections::BTreeMap<String, char>,
    /// The profiles kept out of the picker, by id; like the keys, kept off the profiles a scan
    /// rebuilds.
    #[serde(default, skip_serializing_if = "std::collections::BTreeSet::is_empty")]
    pub hidden_profiles: std::collections::BTreeSet<String>,
    /// The profiles by id in the person's order; detection sorts them by name on every scan.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub profile_order: Vec<String>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub profile_colors: std::collections::BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detected_name: Option<String>,
    /// Names older detections gave this id, for files saved before `detected_name` existed.
    #[serde(skip)]
    pub former_names: Vec<String>,
    #[serde(skip)]
    pub renamed: bool,
    #[serde(skip)]
    pub profile_sources: Vec<std::path::PathBuf>,
}

/// A key a person may give a row of the picker: a digit from 1 or a letter, in either case.
#[must_use]
pub fn usable_key(key: char) -> Option<char> {
    let key = key.to_ascii_uppercase();
    (key.is_ascii_uppercase() || ('1'..='9').contains(&key)).then_some(key)
}

/// The keys the rows answer to unless the person chose one: the digits, then the three rows of
/// letters under them.
pub const KEYS: &str = "123456789QWERTYASDFGHZXCVBN";

/// The key each row shows, from the ones chosen in order of the rows: a chosen key stands unless
/// an earlier row holds it already, the others take the first of the defaults nobody took, and
/// past the defaults a row has none and opens with the pointer.
#[must_use]
pub fn assigned_keys(chosen: impl IntoIterator<Item = Option<char>>) -> Vec<Option<char>> {
    let mut given: Vec<Option<char>> = Vec::new();
    for key in chosen {
        let key = key.and_then(usable_key);
        given.push(key.filter(|k| !given.contains(&Some(*k))));
    }
    let spare: Vec<char> = KEYS
        .chars()
        .filter(|k| !given.contains(&Some(*k)))
        .collect();
    let mut spare = spare.into_iter();
    given
        .into_iter()
        .map(|key| key.or_else(|| spare.next()))
        .collect()
}

/// The keys the picker gives each browser's rows, by profile id or "" as in [`Browser::keys`]: the
/// hidden ones are not in the picker and have none.
#[must_use]
pub fn picker_keys(browsers: &[Browser]) -> Vec<std::collections::BTreeMap<String, char>> {
    let rows: Vec<(usize, String, Option<char>)> = browsers
        .iter()
        .enumerate()
        .filter(|(_, b)| !b.hidden)
        .flat_map(|(at, b)| {
            b.shown_rows().into_iter().map(move |profile| {
                let id = profile.map(|p| p.id.as_str());
                (at, id.unwrap_or_default().to_owned(), b.key_for(id))
            })
        })
        .collect();
    let keys = assigned_keys(rows.iter().map(|(_, _, key)| *key));
    let mut out = vec![std::collections::BTreeMap::new(); browsers.len()];
    for ((at, row, _), key) in rows.into_iter().zip(keys) {
        if let Some(key) = key {
            out[at].insert(row, key);
        }
    }
    out
}

/// What the registry finds is the truth about paths and profiles; what the user
/// saved is the truth about order, hiding and their own entries. A saved entry
/// that detection no longer sees was uninstalled and goes.
#[must_use]
pub fn merge(detected: Vec<Browser>, saved: &[Browser]) -> Vec<Browser> {
    let mut out: Vec<Browser> = Vec::with_capacity(detected.len() + saved.len());
    for kept in saved {
        if kept.custom {
            let mut mine = Browser {
                renamed: true,
                ..kept.clone()
            };
            mine.read_hand_added_profiles();
            out.push(mine);
        } else if let Some(found) = detected.iter().find(|d| d.id == kept.id) {
            let (name, detected_name) = chosen_name(kept, found);
            // What the user edited wins; what detection owns is the path, the
            // profiles and whether the browser can open privately at all.
            out.push(Browser {
                hidden: kept.hidden,
                renamed: name != found.name,
                name,
                detected_name,
                extra_args: kept.extra_args.clone(),
                private_flag: kept.private_flag.clone(),
                icon_path: kept.icon_path.clone(),
                keys: kept.keys.clone(),
                hidden_profiles: kept.hidden_profiles.clone(),
                profile_order: kept.profile_order.clone(),
                profile_colors: kept.profile_colors.clone(),
                ..found.clone()
            });
            if let Some(last) = out.last_mut() {
                last.settle_profile_order();
                last.hand_the_browser_key_to_its_default_profile();
                last.forget_gone_keys();
            }
        }
    }
    for found in detected {
        let added_by_hand = out
            .iter_mut()
            .find(|b| b.custom && b.extra_args.is_empty() && same_program(&b.exe, &found.exe));
        if let Some(mine) = added_by_hand {
            mine.icon_path = mine.icon_path.take().or(found.icon_path);
            mine.private_flag = mine.private_flag.take().or(found.private_flag);
        } else if !out.iter().any(|b| b.id == found.id) {
            let mut new = Browser {
                detected_name: Some(found.name.clone()),
                ..found
            };
            new.settle_profile_order();
            out.push(new);
        }
    }
    out
}

/// A guess on a file without `detected_name` is never saved as one, so it stays a guess.
fn chosen_name(kept: &Browser, found: &Browser) -> (String, Option<String>) {
    let typed = match &kept.detected_name {
        Some(base) => kept.name != *base,
        None => kept.name != found.name && !found.former_names.contains(&kept.name),
    };
    if !typed {
        (found.name.clone(), Some(found.name.clone()))
    } else if kept.detected_name.is_some() {
        (kept.name.clone(), Some(found.name.clone()))
    } else {
        (kept.name.clone(), None)
    }
}

/// A browser the user added by hand before detection could see it, as a Store one, is the same
/// program and is not offered twice; a copy with its own arguments is a variant and stays apart.
fn same_program(one: &str, other: &str) -> bool {
    let plain = |path: &str| {
        path.trim()
            .trim_matches('"')
            .replace('/', "\\")
            .to_lowercase()
    };
    plain(one) == plain(other)
}

impl Browser {
    /// Where the icon comes from: the override when set, the executable otherwise.
    #[must_use]
    pub fn icon_source(&self) -> &str {
        self.icon_path.as_deref().unwrap_or(&self.exe)
    }

    /// A copy the user can change without touching the original, which is how
    /// one browser becomes two profiles of the same binary.
    #[must_use]
    pub fn duplicated(&self, id: String, named: &str) -> Self {
        Self {
            id,
            name: named.to_owned(),
            custom: true,
            hidden: false,
            keys: Default::default(),
            hidden_profiles: Default::default(),
            profile_order: Default::default(),
            profile_colors: Default::default(),
            profiles: Vec::new(),
            profile_sources: Vec::new(),
            detected_name: None,
            former_names: Vec::new(),
            renamed: true,
            ..self.clone()
        }
    }

    /// The rows it puts in the picker: one per profile, or the browser itself when it has none.
    #[must_use]
    pub fn rows(&self) -> Vec<Option<&Profile>> {
        if self.profiles.is_empty() {
            vec![None]
        } else {
            self.profiles.iter().map(Some).collect()
        }
    }

    /// The key the person gave the row of this profile, or of the browser when it has none.
    #[must_use]
    pub fn key_for(&self, profile: Option<&str>) -> Option<char> {
        self.keys
            .get(profile.unwrap_or_default())
            .copied()
            .and_then(usable_key)
    }

    /// Profiles never placed go last in detection's order, the browser's own default first.
    pub fn put_profiles_in_order(&mut self) {
        let order = &self.profile_order;
        self.profiles.sort_by_key(|p| {
            let placed = order.iter().position(|id| *id == p.id);
            (placed.unwrap_or(usize::MAX), !p.is_default)
        });
    }

    /// No registry speaks for a browser added by hand, so its own data folder is read on every load.
    pub fn read_hand_added_profiles(&mut self) {
        match crate::detect::hand_added_chromium_profiles(&self.exe, &self.extra_args) {
            Some(found) => {
                self.profiles = found.profiles;
                self.profile_sources = found.sources;
            }
            None => self.forget_profiles_read_beside_the_program(),
        }
        self.settle_profile_order();
        self.hand_the_browser_key_to_its_default_profile();
        self.forget_gone_keys();
    }

    /// Profiles saved by hand stay; the ones a folder beside the program gave go with it.
    fn forget_profiles_read_beside_the_program(&mut self) {
        let inferred = |arg: &String| arg.starts_with("--user-data-dir=");
        self.profiles
            .retain(|p| !p.args.first().is_some_and(inferred));
        self.profile_sources.clear();
    }

    /// Detection seeds the order once; later scans only add their new profiles at the end.
    fn settle_profile_order(&mut self) {
        self.put_profiles_in_order();
        self.profile_order = self.profiles.iter().map(|p| p.id.clone()).collect();
    }

    /// A browser that gains profiles keeps the key its single row had, on the profile it opens.
    fn hand_the_browser_key_to_its_default_profile(&mut self) {
        if self.profiles.is_empty() {
            return;
        }
        let Some(id) = self.default_profile().map(|p| p.id.clone()) else {
            return;
        };
        if let Some(key) = self.keys.remove("") {
            self.keys.entry(id).or_insert(key);
        }
    }

    /// The person's order decides it: the first profile they did not hide.
    #[must_use]
    pub fn default_profile(&self) -> Option<&Profile> {
        self.shown_rows().into_iter().flatten().next()
    }

    #[must_use]
    pub fn badge_color(&self, profile: &Profile) -> String {
        let chosen = self.profile_colors.get(&profile.id);
        chosen
            .and_then(|color| hex_color(color))
            .or_else(|| profile.color.as_deref().and_then(hex_color))
            .unwrap_or_else(|| profile.derived_color().to_owned())
    }

    /// A scan can take a profile away, or give profiles to a browser that had none: a key left on
    /// a row nobody sees would still count as taken, with no box in settings to clear it. A
    /// browser left with one profile shows no profile switches, so none of its rows stays hidden.
    fn forget_gone_keys(&mut self) {
        let live: Vec<String> = self
            .rows()
            .iter()
            .map(|p| p.map(|p| p.id.clone()).unwrap_or_default())
            .collect();
        self.keys.retain(|row, _| live.contains(row));
        self.profile_colors.retain(|row, _| live.contains(row));
        self.profile_order.retain(|row| live.contains(row));
        if live.len() < 2 {
            self.hidden_profiles.clear();
        } else {
            self.hidden_profiles.retain(|row| live.contains(row));
        }
    }

    /// The rows the picker shows: [`Browser::rows`] without the profiles the person hid. A
    /// browser whose every profile is hidden shows none.
    #[must_use]
    pub fn shown_rows(&self) -> Vec<Option<&Profile>> {
        self.rows()
            .into_iter()
            .filter(|p| p.is_none_or(|p| !self.hidden_profiles.contains(&p.id)))
            .collect()
    }

    pub fn profile(&self, id: &str) -> Option<&Profile> {
        self.profiles.iter().find(|p| p.id == id)
    }

    pub fn supports_private(&self) -> bool {
        self.private_flag
            .as_deref()
            .is_some_and(|f| !f.trim().is_empty())
    }

    /// Never degrades quietly: a rule asking for a profile that is gone, or for
    /// a private window a browser cannot open, is a promise this cannot keep,
    /// and opening the link anyway sends it somewhere the user did not choose.
    pub fn launch(
        &self,
        profile: Option<&str>,
        private: bool,
        url: &str,
    ) -> Result<Vec<String>, LaunchRefused> {
        let mut args = self.extra_args.clone();

        if let Some(id) = profile {
            let known = self
                .profile(id)
                .ok_or_else(|| LaunchRefused::ProfileGone(id.to_owned()))?;
            args.extend(known.args.iter().cloned());
        }

        if private {
            let flag = self
                .private_flag
                .as_ref()
                .ok_or(LaunchRefused::PrivateImpossible)?;
            args.push(flag.clone());
        }

        args.push(url.to_owned());
        Ok(args)
    }
}

#[cfg(test)]
mod tests {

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
    use super::*;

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
}

#[cfg(test)]
mod hand_added;

#[cfg(test)]
mod merging {
    use super::{BADGE_COLORS, Browser, Profile, hex_color, merge, usable_key};

    fn browser(id: &str, exe: &str) -> Browser {
        Browser {
            id: id.to_owned(),
            name: id.to_owned(),
            exe: exe.to_owned(),
            ..Default::default()
        }
    }

    /// An update moves the executable, so a saved path must never win.
    #[test]
    fn detection_decides_the_path_and_the_saved_entry_decides_the_rest() {
        let detected = vec![browser("chrome", "C:/New/chrome.exe")];
        let saved = vec![Browser {
            hidden: true,
            keys: Default::default(),
            hidden_profiles: Default::default(),
            profile_order: Default::default(),
            extra_args: vec!["--foo".to_owned()],
            ..browser("chrome", "C:/Old/chrome.exe")
        }];
        let out = merge(detected, &saved);
        assert_eq!(out[0].exe, "C:/New/chrome.exe");
        assert!(out[0].hidden);
        assert_eq!(out[0].extra_args, ["--foo"]);
    }

    #[test]
    fn a_browser_added_by_hand_survives_without_the_registry() {
        let mine = Browser {
            custom: true,
            ..browser("mine", "C:/Apps/odd.exe")
        };
        let out = merge(Vec::new(), &[mine]);
        assert_eq!(out.len(), 1);
        assert!(out[0].custom);
    }

    /// The issue's case: Firefox from the Store, added by hand through its alias, then detected.
    #[test]
    fn a_browser_added_by_hand_is_not_offered_again_once_detected() {
        let alias = r"C:\Users\U\AppData\Local\Microsoft\WindowsApps\Mozilla.Firefox_n80bbvh6b1yt2\firefox.exe";
        let mine = Browser {
            custom: true,
            ..browser("custom-1", &alias.replace(r"\", "/").to_uppercase())
        };
        let variant = Browser {
            custom: true,
            extra_args: vec!["-P".to_owned(), "work".to_owned()],
            ..browser("custom-2", "C:/Apps/chrome.exe")
        };
        let store = Browser {
            private_flag: Some("-private-window".to_owned()),
            ..browser("mozilla-firefox-n80bbvh6b1yt2", alias)
        };
        let detected = vec![store, browser("chrome", r"C:\Apps\chrome.exe")];
        let merged = merge(detected, &[mine, variant]);
        let ids: Vec<&str> = merged.iter().map(|b| b.id.as_str()).collect();
        assert_eq!(ids, ["custom-1", "custom-2", "chrome"]);
        assert_eq!(
            merged[0].private_flag.as_deref(),
            Some("-private-window"),
            "what detection knows fills what the hand-made entry left empty"
        );
    }

    #[test]
    fn a_detected_browser_that_vanished_is_dropped() {
        let out = merge(Vec::new(), &[browser("gone", "C:/Gone/x.exe")]);
        assert!(out.is_empty());
    }

    #[test]
    fn something_newly_installed_shows_up_at_the_end() {
        let saved = vec![browser("chrome", "C:/C/chrome.exe")];
        let detected = vec![
            browser("firefox", "C:/F/firefox.exe"),
            browser("chrome", "C:/C/chrome.exe"),
        ];
        let ids: Vec<String> = merge(detected, &saved).into_iter().map(|b| b.id).collect();
        assert_eq!(ids, ["chrome", "firefox"]);
    }

    #[test]
    fn a_custom_icon_survives_a_path_that_detection_moved() {
        let detected = vec![browser("chrome", "C:/New/chrome.exe")];
        let saved = vec![Browser {
            icon_path: Some("C:/mine/icon.ico".to_owned()),
            ..browser("chrome", "C:/Old/chrome.exe")
        }];
        let out = merge(detected, &saved);
        assert_eq!(out[0].icon_source(), "C:/mine/icon.ico");
    }

    #[test]
    fn without_an_override_the_icon_comes_from_the_executable() {
        assert_eq!(browser("chrome", "C:/c.exe").icon_source(), "C:/c.exe");
    }

    /// The copy has to be editable, so it is the user's even when the original
    /// came from the registry, and it starts with no profiles of its own.
    #[test]
    fn a_duplicate_belongs_to_the_user_and_keeps_the_binary() {
        let original = Browser {
            private_flag: Some("--incognito".to_owned()),
            profiles: vec![super::Profile {
                id: "Default".to_owned(),
                name: "Personal".to_owned(),
                ..Default::default()
            }],
            ..browser("chrome", "C:/c.exe")
        };
        let copy = original.duplicated("custom-1".to_owned(), "Original (copy)");
        assert_eq!(copy.id, "custom-1");
        assert_eq!(copy.exe, "C:/c.exe");
        assert_eq!(copy.private_flag.as_deref(), Some("--incognito"));
        assert!(copy.custom);
        assert!(copy.profiles.is_empty());
        assert_eq!(
            copy.name, "Original (copy)",
            "the name is the caller's, worded in its language"
        );
    }

    /// The keys are the person's, like the name: a rescan rebuilds the profiles but not them, and
    /// a copy starts with none, or it would fight its original for the same key.
    #[test]
    fn the_keys_survive_a_scan_and_stay_off_a_copy() {
        let detected = vec![browser("chrome", "C:/real/chrome.exe")];
        let mut mine = browser("chrome", "C:/real/chrome.exe");
        mine.keys.insert("Default".to_owned(), 'W');
        mine.keys.insert(String::new(), 'F');
        mine.keys.insert("Gone".to_owned(), 'G');
        let mut detected = detected;
        detected[0].profiles = vec![super::Profile {
            id: "Default".to_owned(),
            name: "Personal".to_owned(),
            ..Default::default()
        }];
        let merged = merge(detected, &[mine]);
        assert_eq!(merged[0].key_for(Some("Default")), Some('W'));
        assert_eq!(
            merged[0].keys.len(),
            1,
            "the rows the scan took away let go of their keys"
        );
        assert_eq!(merged[0].key_for(None), None);
        assert!(
            merged[0]
                .duplicated("custom-1".to_owned(), "x")
                .keys
                .is_empty()
        );
    }

    /// Settings shows the key each row gets on its own, so it has to be the picker's: the chosen
    /// ones stand, the rest take the free defaults in order, and a hidden browser gets none.
    #[test]
    fn every_row_shown_gets_the_key_the_picker_gives_it() {
        let mut chrome = browser("chrome", "chrome.exe");
        chrome.profiles = ["Default", "Work"]
            .map(|id| super::Profile {
                id: id.to_owned(),
                name: id.to_owned(),
                ..Default::default()
            })
            .to_vec();
        chrome.keys.insert("Work".to_owned(), '1');
        let mut hidden = browser("edge", "edge.exe");
        hidden.hidden = true;
        let firefox = browser("firefox", "firefox.exe");

        let keys = super::picker_keys(&[chrome, hidden, firefox]);
        assert_eq!(keys[0].get("Default"), Some(&'2'));
        assert_eq!(keys[0].get("Work"), Some(&'1'));
        assert!(keys[1].is_empty(), "hidden, so not in the picker");
        assert_eq!(keys[2].get(""), Some(&'3'));
    }

    #[test]
    fn only_a_digit_from_one_or_a_letter_is_a_key() {
        assert_eq!(usable_key('w'), Some('W'));
        assert_eq!(usable_key('7'), Some('7'));
        assert_eq!(usable_key('0'), None);
        assert_eq!(usable_key('ñ'), None);
        assert_eq!(usable_key(' '), None);
    }

    /// A hidden profile has no row and no key, survives the next scan, and is let go of once the
    /// scan no longer finds it.
    #[test]
    fn a_hidden_profile_stays_out_of_the_picker_across_scans() {
        let profile = |id: &str| super::Profile {
            id: id.to_owned(),
            name: id.to_owned(),
            ..Default::default()
        };
        let mut chrome = browser("chrome", "chrome.exe");
        chrome.profiles = vec![profile("Default"), profile("Work")];
        let detected = chrome.clone();
        chrome.hidden_profiles.insert("Work".to_owned());

        let keys = super::picker_keys(std::slice::from_ref(&chrome));
        assert_eq!(keys[0].get("Default"), Some(&'1'));
        assert!(!keys[0].contains_key("Work"));

        let merged = merge(vec![detected.clone()], std::slice::from_ref(&chrome));
        assert_eq!(merged[0].shown_rows(), [Some(&profile("Default"))]);

        let mut fewer = detected;
        fewer.profiles.pop();
        let merged = merge(vec![fewer], &[chrome]);
        assert!(merged[0].hidden_profiles.is_empty());
    }

    /// The hidden profile can end up the only one left; with no switch in Settings to bring it
    /// back, it comes back on its own instead of taking the browser out of the picker.
    #[test]
    fn a_hidden_profile_left_alone_comes_back() {
        let profile = |id: &str| super::Profile {
            id: id.to_owned(),
            name: id.to_owned(),
            ..Default::default()
        };
        let mut chrome = browser("chrome", "chrome.exe");
        chrome.profiles = vec![profile("Default"), profile("Work")];
        chrome.hidden_profiles.insert("Work".to_owned());
        let mut alone = chrome.clone();
        alone.profiles = vec![profile("Work")];
        alone.hidden_profiles.clear();

        let merged = merge(vec![alone], &[chrome]);

        assert!(merged[0].hidden_profiles.is_empty());
        assert_eq!(merged[0].shown_rows(), [Some(&profile("Work"))]);
        assert_eq!(super::picker_keys(&merged)[0].get("Work"), Some(&'1'));
    }

    /// With three profiles, losing a visible one keeps the hidden one hidden; losing it unhides.
    #[test]
    fn a_hidden_profile_among_three_follows_what_the_scan_finds() {
        let profile = |id: &str| super::Profile {
            id: id.to_owned(),
            name: id.to_owned(),
            ..Default::default()
        };
        let mut chrome = browser("chrome", "chrome.exe");
        chrome.profiles = vec![profile("Default"), profile("Work"), profile("Home")];
        let detected = chrome.clone();
        chrome.hidden_profiles.insert("Work".to_owned());

        let mut without_home = detected.clone();
        without_home.profiles.pop();
        let merged = merge(vec![without_home], std::slice::from_ref(&chrome));
        assert!(merged[0].hidden_profiles.contains("Work"));
        assert_eq!(merged[0].shown_rows(), [Some(&profile("Default"))]);

        let mut without_work = detected;
        without_work.profiles = vec![profile("Default"), profile("Home")];
        let merged = merge(vec![without_work], &[chrome]);
        assert!(merged[0].hidden_profiles.is_empty());
        assert_eq!(
            merged[0].shown_rows(),
            [Some(&profile("Default")), Some(&profile("Home"))]
        );
    }

    /// Settings lets a detected browser be renamed and given a private switch.
    /// Handing those fields back to detection on read undoes the edit in the
    /// same render that saved it.
    #[test]
    fn renaming_a_detected_browser_survives_the_next_merge() {
        let detected = vec![Browser {
            private_flag: Some("--incognito".to_owned()),
            ..browser("chrome", "C:/real/chrome.exe")
        }];
        let saved = vec![Browser {
            name: "Chrome del trabajo".to_owned(),
            private_flag: Some("--muy-privado".to_owned()),
            ..browser("chrome", "C:/stale/chrome.exe")
        }];

        let merged = merge(detected, &saved);
        assert_eq!(merged[0].name, "Chrome del trabajo", "the edit wins");
        assert_eq!(merged[0].private_flag.as_deref(), Some("--muy-privado"));
        assert_eq!(
            merged[0].exe, "C:/real/chrome.exe",
            "but the path stays detection's to own"
        );
    }

    #[test]
    fn the_saved_order_is_the_order_that_comes_back() {
        let saved = vec![browser("b", "C:/b.exe"), browser("a", "C:/a.exe")];
        let detected = vec![browser("a", "C:/a.exe"), browser("b", "C:/b.exe")];
        let ids: Vec<String> = merge(detected, &saved).into_iter().map(|b| b.id).collect();
        assert_eq!(ids, ["b", "a"]);
    }

    fn three_profiles() -> Browser {
        let profile = |id: &str| super::Profile {
            id: id.to_owned(),
            name: id.to_owned(),
            ..Default::default()
        };
        Browser {
            profiles: vec![profile("Alpha"), profile("Beta"), profile("Gamma")],
            ..browser("chrome", "chrome.exe")
        }
    }

    fn profile_ids(browser: &Browser) -> Vec<&str> {
        browser.profiles.iter().map(|p| p.id.as_str()).collect()
    }

    #[test]
    fn the_saved_profile_order_wins_over_the_alphabetical_one_of_a_scan() {
        let detected = three_profiles();
        let saved = Browser {
            profile_order: vec!["Gamma".to_owned(), "Alpha".to_owned(), "Beta".to_owned()],
            ..three_profiles()
        };

        let merged = merge(vec![detected], &[saved]);

        assert_eq!(profile_ids(&merged[0]), ["Gamma", "Alpha", "Beta"]);
    }

    #[test]
    fn a_newly_detected_profile_goes_last() {
        let mut detected = three_profiles();
        detected.profiles.insert(
            0,
            super::Profile {
                id: "Aaa".to_owned(),
                name: "Aaa".to_owned(),
                ..Default::default()
            },
        );
        let saved = Browser {
            profile_order: vec!["Gamma".to_owned(), "Beta".to_owned(), "Alpha".to_owned()],
            ..three_profiles()
        };

        let merged = merge(vec![detected], &[saved]);

        assert_eq!(profile_ids(&merged[0]), ["Gamma", "Beta", "Alpha", "Aaa"]);
    }

    #[test]
    fn a_profile_no_longer_detected_leaves_the_profile_order() {
        let mut detected = three_profiles();
        detected.profiles.remove(1);
        let saved = Browser {
            profile_order: vec!["Gamma".to_owned(), "Beta".to_owned(), "Alpha".to_owned()],
            ..three_profiles()
        };

        let merged = merge(vec![detected], &[saved]);

        assert_eq!(merged[0].profile_order, ["Gamma", "Alpha"]);
        assert_eq!(profile_ids(&merged[0]), ["Gamma", "Alpha"]);
    }

    fn scan_with(ids: &[&str], default: Option<&str>) -> Browser {
        Browser {
            profiles: ids
                .iter()
                .map(|id| super::Profile {
                    id: (*id).to_owned(),
                    name: (*id).to_owned(),
                    is_default: Some(*id) == default,
                    ..Default::default()
                })
                .collect(),
            ..browser("chrome", "chrome.exe")
        }
    }

    fn reread(browsers: &[Browser]) -> Vec<Browser> {
        serde_json::from_str(&serde_json::to_string(browsers).unwrap()).unwrap()
    }

    #[test]
    fn an_old_store_without_profile_order_is_seeded_once_from_the_scan() {
        let old_store: Vec<Browser> =
            serde_json::from_str(&serde_json::to_string(&[three_profiles()]).unwrap()).unwrap();
        assert!(old_store[0].profile_order.is_empty());

        let first = merge(
            vec![scan_with(&["Beta", "Gamma", "Alpha"], None)],
            &old_store,
        );
        assert_eq!(first[0].profile_order, ["Beta", "Gamma", "Alpha"]);
        assert_eq!(profile_ids(&first[0]), ["Beta", "Gamma", "Alpha"]);

        let second = merge(
            vec![scan_with(&["Gamma", "Alpha", "Beta"], None)],
            &reread(&first),
        );
        assert_eq!(profile_ids(&second[0]), ["Beta", "Gamma", "Alpha"]);
        assert_eq!(second[0].profile_order, ["Beta", "Gamma", "Alpha"]);
    }

    #[test]
    fn new_profiles_stay_where_they_were_first_placed_when_a_later_scan_reorders_them() {
        let saved = Browser {
            profile_order: vec!["Gamma".to_owned(), "Alpha".to_owned()],
            ..scan_with(&["Gamma", "Alpha"], None)
        };

        let first = merge(
            vec![scan_with(&["Alpha", "Zed", "Yak", "Gamma"], None)],
            &[saved],
        );
        assert_eq!(profile_ids(&first[0]), ["Gamma", "Alpha", "Zed", "Yak"]);
        assert_eq!(first[0].profile_order, ["Gamma", "Alpha", "Zed", "Yak"]);

        let second = merge(
            vec![scan_with(&["Yak", "Zed", "Alpha", "Gamma"], None)],
            &reread(&first),
        );
        assert_eq!(profile_ids(&second[0]), ["Gamma", "Alpha", "Zed", "Yak"]);
        assert_eq!(second[0].profile_order, ["Gamma", "Alpha", "Zed", "Yak"]);
    }

    #[test]
    fn a_browser_detected_for_the_first_time_gets_its_profile_order_filled() {
        let merged = merge(
            vec![scan_with(&["Beta", "Alpha", "Gamma"], Some("Gamma"))],
            &[],
        );

        assert_eq!(merged[0].profile_order, ["Gamma", "Beta", "Alpha"]);
        assert_eq!(profile_ids(&merged[0]), ["Gamma", "Beta", "Alpha"]);
    }

    #[test]
    fn a_browser_detected_without_profiles_keeps_an_empty_profile_order_out_of_the_json() {
        let merged = merge(vec![browser("chrome", "chrome.exe")], &[]);

        assert!(merged[0].profile_order.is_empty());
        assert!(
            !serde_json::to_string(&merged[0])
                .unwrap()
                .contains("profile_order")
        );
    }

    #[test]
    fn a_default_flag_that_moves_to_another_profile_does_not_reorder_a_seeded_browser() {
        let first = merge(
            vec![scan_with(&["Alpha", "Beta", "Gamma"], Some("Alpha"))],
            &[],
        );
        assert_eq!(profile_ids(&first[0]), ["Alpha", "Beta", "Gamma"]);

        let second = merge(
            vec![scan_with(&["Gamma", "Beta", "Alpha"], Some("Gamma"))],
            &reread(&first),
        );
        assert_eq!(profile_ids(&second[0]), ["Alpha", "Beta", "Gamma"]);
        assert_eq!(second[0].profile_order, ["Alpha", "Beta", "Gamma"]);
    }

    #[test]
    fn the_profile_moved_first_gets_the_first_key_of_the_picker() {
        let saved = Browser {
            profile_order: vec!["Gamma".to_owned(), "Alpha".to_owned(), "Beta".to_owned()],
            ..three_profiles()
        };

        let merged = merge(vec![three_profiles()], &[saved]);
        let keys = super::picker_keys(&merged);

        assert_eq!(keys[0].get("Gamma"), Some(&'1'));
        assert_eq!(keys[0].get("Alpha"), Some(&'2'));
        assert_eq!(keys[0].get("Beta"), Some(&'3'));
    }

    #[test]
    fn an_empty_profile_order_is_not_written_and_its_absence_reads_back() {
        let json = serde_json::to_string(&three_profiles()).unwrap();
        assert!(!json.contains("profile_order"));
        let back: Browser = serde_json::from_str(&json).unwrap();
        assert!(back.profile_order.is_empty());

        let ordered = Browser {
            profile_order: vec!["Beta".to_owned()],
            ..three_profiles()
        };
        let json = serde_json::to_string(&ordered).unwrap();
        assert!(json.contains("profile_order"));
    }

    fn profile(id: &str, name: &str) -> Profile {
        Profile {
            id: id.to_owned(),
            name: name.to_owned(),
            ..Default::default()
        }
    }

    fn with_profiles(profiles: Vec<Profile>) -> Browser {
        Browser {
            profiles,
            ..browser("chrome", "chrome.exe")
        }
    }

    #[test]
    fn a_name_the_person_changed_is_flagged_as_renamed() {
        let saved = Browser {
            name: "Work".to_owned(),
            ..browser("chrome", "chrome.exe")
        };
        let renamed = merge(vec![browser("chrome", "chrome.exe")], &[saved]);
        assert!(renamed[0].renamed);

        let same = merge(
            vec![browser("chrome", "chrome.exe")],
            &[browser("chrome", "chrome.exe")],
        );
        assert!(!same[0].renamed);
    }

    #[test]
    fn a_custom_browser_counts_as_renamed_and_a_new_one_does_not() {
        let custom = Browser {
            custom: true,
            ..browser("mine", "mine.exe")
        };
        let merged = merge(vec![browser("chrome", "chrome.exe")], &[custom]);

        assert!(merged[0].renamed);
        assert_eq!(merged[1].id, "chrome");
        assert!(!merged[1].renamed);
    }

    /// The colors are saved nowhere, so a change of hash would repaint every badge.
    #[test]
    fn the_derived_color_is_the_same_on_every_run() {
        assert_eq!(profile("Default", "").derived_color(), "#a8860a");
        assert_eq!(profile("Profile 1", "").derived_color(), "#1c9366");
        assert_eq!(profile("Profile 2", "").derived_color(), "#3b74f2");
        for id in ["", "a", "Default", "Profile 9", "ñandú", "😀"] {
            assert!(BADGE_COLORS.contains(&profile(id, "").derived_color()));
        }
    }

    #[test]
    fn the_badge_color_prefers_the_person_then_the_browser_then_the_hash() {
        let mut one = profile("Default", "Work");
        one.color = Some("#ABCDEF".to_owned());
        let mut chrome = with_profiles(vec![one.clone()]);
        assert_eq!(chrome.badge_color(&one), "#abcdef");

        chrome
            .profile_colors
            .insert("Default".to_owned(), "#00FF00".to_owned());
        assert_eq!(chrome.badge_color(&one), "#00ff00");

        for bad in ["red", "#12345", "javascript:x", ""] {
            chrome
                .profile_colors
                .insert("Default".to_owned(), bad.to_owned());
            assert_eq!(chrome.badge_color(&one), "#abcdef", "{bad}");
        }

        one.color = Some("blue".to_owned());
        assert_eq!(chrome.badge_color(&one), "#a8860a");
    }

    #[test]
    fn only_a_six_digit_hex_color_is_accepted() {
        assert_eq!(hex_color("#AbCdEf").as_deref(), Some("#abcdef"));
        assert_eq!(hex_color("  #123456 ").as_deref(), Some("#123456"));
        for bad in [
            "",
            "#",
            "123456",
            "#12345",
            "#1234567",
            "#12345g",
            "#fff",
            "rgb(1,2,3)",
            "# 12345",
            "#ééééé",
        ] {
            assert_eq!(hex_color(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn the_initial_is_the_first_letter_or_digit_uppercased() {
        assert_eq!(profile("x", "trabajo").initial(), "T");
        assert_eq!(profile("x", "  ñandú").initial(), "Ñ");
        assert_eq!(profile("x", "😀 Work").initial(), "W");
        assert_eq!(profile("x", "7 days").initial(), "7");
        assert_eq!(profile("x", "ßtudio").initial(), "S");
        assert_eq!(profile("profile 2", "").initial(), "P");
        assert_eq!(profile("Default", "😀 --").initial(), "D");
        assert_eq!(profile("", "").initial(), "");
    }

    #[test]
    fn the_key_of_a_browser_without_profiles_goes_to_the_profile_detected_as_default() {
        let saved = Browser {
            keys: [(String::new(), 'F')].into(),
            ..browser("chrome", "chrome.exe")
        };
        let mut b = profile("B", "B");
        b.is_default = true;
        let detected = with_profiles(vec![profile("A", "A"), b]);

        let merged = merge(vec![detected], &[saved]);

        assert_eq!(profile_ids(&merged[0]), ["B", "A"]);
        assert_eq!(merged[0].keys, [("B".to_owned(), 'F')].into());
    }

    #[test]
    fn the_key_of_a_browser_without_profiles_never_replaces_one_the_profile_has() {
        let saved = Browser {
            keys: [(String::new(), 'F'), ("B".to_owned(), 'W')].into(),
            ..browser("chrome", "chrome.exe")
        };
        let mut b = profile("B", "B");
        b.is_default = true;
        let detected = with_profiles(vec![profile("A", "A"), b]);

        let merged = merge(vec![detected], &[saved]);

        assert_eq!(merged[0].keys, [("B".to_owned(), 'W')].into());
    }

    #[test]
    fn the_key_of_a_browser_without_profiles_follows_the_saved_order() {
        let saved = Browser {
            keys: [(String::new(), 'F')].into(),
            profile_order: vec!["A".to_owned()],
            ..browser("chrome", "chrome.exe")
        };
        let mut b = profile("B", "B");
        b.is_default = true;
        let detected = with_profiles(vec![profile("A", "A"), b]);

        let merged = merge(vec![detected], &[saved]);

        assert_eq!(merged[0].keys, [("A".to_owned(), 'F')].into());
    }

    #[test]
    fn an_unplaced_default_goes_first_among_the_unplaced_and_after_the_placed() {
        let mut b = profile("B", "B");
        b.is_default = true;
        let mut chrome = with_profiles(vec![
            profile("A", "A"),
            b,
            profile("C", "C"),
            profile("D", "D"),
        ]);
        chrome.profile_order = vec!["D".to_owned()];

        chrome.put_profiles_in_order();

        assert_eq!(profile_ids(&chrome), ["D", "B", "A", "C"]);
    }

    #[test]
    fn without_a_saved_order_the_default_leads_and_the_rest_keep_detection_order() {
        let mut c = profile("C", "C");
        c.is_default = true;
        let mut chrome = with_profiles(vec![profile("A", "A"), profile("B", "B"), c]);

        chrome.put_profiles_in_order();

        assert_eq!(profile_ids(&chrome), ["C", "A", "B"]);
        assert_eq!(chrome.default_profile().map(|p| p.id.as_str()), Some("C"));
    }

    #[test]
    fn the_default_profile_is_the_first_one_not_hidden() {
        let mut chrome = three_profiles();
        chrome.hidden_profiles.insert("Alpha".to_owned());
        assert_eq!(
            chrome.default_profile().map(|p| p.id.as_str()),
            Some("Beta")
        );

        chrome.hidden_profiles = ["Alpha", "Beta", "Gamma"].map(str::to_owned).into();
        assert!(chrome.default_profile().is_none());
    }

    #[test]
    fn chosen_colors_survive_a_scan_for_live_profiles_only() {
        let saved = Browser {
            profile_colors: [
                ("Alpha".to_owned(), "#112233".to_owned()),
                ("Gone".to_owned(), "#445566".to_owned()),
            ]
            .into(),
            ..three_profiles()
        };

        let merged = merge(vec![three_profiles()], &[saved]);

        assert_eq!(
            merged[0].profile_colors,
            [("Alpha".to_owned(), "#112233".to_owned())].into()
        );
    }

    #[test]
    fn a_duplicate_starts_without_chosen_colors_or_sources() {
        let original = Browser {
            profile_colors: [("Alpha".to_owned(), "#112233".to_owned())].into(),
            profile_sources: vec!["C:/a".into()],
            ..three_profiles()
        };

        let copy = original.duplicated("copy".to_owned(), "Copy");

        assert!(copy.profile_colors.is_empty());
        assert!(copy.profile_sources.is_empty());
        assert!(copy.renamed);
    }

    #[test]
    fn an_old_browser_file_reads_and_writes_back_without_new_keys() {
        let old = serde_json::json!({
            "id": "chrome",
            "name": "Chrome",
            "exe": "chrome.exe",
            "profiles": [{ "id": "Default", "name": "Me", "args": ["--profile-directory=Default"] }],
            "extra_args": [],
            "private_flag": null,
            "icon_path": null,
            "custom": false,
            "hidden": false
        });

        let read: Browser = serde_json::from_value(old.clone()).unwrap();
        let written = serde_json::to_value(&read).unwrap();

        assert_eq!(written, old);
        assert!(read.profiles[0].color.is_none());
        assert!(!read.profiles[0].is_default);
        assert!(!read.renamed);
    }

    #[test]
    fn what_a_scan_owns_is_never_read_from_nor_written_to_the_file() {
        let raw = serde_json::json!({
            "id": "chrome",
            "name": "Chrome",
            "exe": "chrome.exe",
            "profiles": [{
                "id": "Default", "name": "Me", "args": [],
                "picture": "C:/evil.png"
            }],
            "renamed": true,
            "profile_sources": ["C:/x"]
        });

        let read: Browser = serde_json::from_value(raw).unwrap();
        assert_eq!(read.profiles[0].picture, None);
        assert!(!read.renamed);
        assert!(read.profile_sources.is_empty());

        let mut loaded = read.clone();
        loaded.profiles[0].picture = Some("C:/a.png".to_owned());
        loaded.renamed = true;
        loaded.profile_sources = vec!["C:/x".into()];
        let text = serde_json::to_string(&loaded).unwrap();
        for key in [
            "picture",
            "renamed",
            "profile_sources",
            "color",
            "is_default",
        ] {
            assert!(!text.contains(key), "{key}");
        }
        assert!(!text.contains("profile_colors"));
    }

    #[test]
    fn color_default_and_chosen_colors_are_written_only_when_set() {
        let mut one = profile("Default", "Me");
        one.color = Some("#abcdef".to_owned());
        one.is_default = true;
        let chrome = Browser {
            profile_colors: [("Default".to_owned(), "#123456".to_owned())].into(),
            ..with_profiles(vec![one])
        };

        let value = serde_json::to_value(&chrome).unwrap();
        assert_eq!(value["profiles"][0]["color"], "#abcdef");
        assert_eq!(value["profiles"][0]["is_default"], true);
        assert_eq!(value["profile_colors"]["Default"], "#123456");

        let back: Browser = serde_json::from_value(value).unwrap();
        assert_eq!(back, chrome);
    }

    fn named(id: &str, name: &str) -> Browser {
        Browser {
            name: name.to_owned(),
            ..browser(id, "C:/chrome.exe")
        }
    }

    fn saved_with_base(name: &str, base: &str) -> Browser {
        Browser {
            detected_name: Some(base.to_owned()),
            ..named("chrome", name)
        }
    }

    #[test]
    fn a_new_detected_name_replaces_the_one_nobody_changed() {
        let saved = [saved_with_base("Chrome", "Chrome")];
        let out = merge(vec![named("chrome", "Google Chrome")], &saved);

        assert_eq!(out[0].name, "Google Chrome");
        assert!(!out[0].renamed);
        assert_eq!(out[0].detected_name.as_deref(), Some("Google Chrome"));
    }

    #[test]
    fn a_new_detected_name_does_not_replace_the_one_the_person_typed() {
        let saved = [saved_with_base("Chrome del trabajo", "Chrome")];
        let out = merge(vec![named("chrome", "Google Chrome")], &saved);

        assert_eq!(out[0].name, "Chrome del trabajo");
        assert!(out[0].renamed);
        assert_eq!(out[0].detected_name.as_deref(), Some("Google Chrome"));
    }

    #[test]
    fn typing_the_detected_name_back_clears_the_rename() {
        let saved = [saved_with_base("Google Chrome", "Chrome")];
        let out = merge(vec![named("chrome", "Google Chrome")], &saved);

        assert_eq!(out[0].name, "Google Chrome");
        assert!(!out[0].renamed);
    }

    #[test]
    fn an_old_file_with_the_detected_name_seeds_the_base() {
        let out = merge(
            vec![named("chrome", "Chrome")],
            &[named("chrome", "Chrome")],
        );

        assert_eq!(out[0].name, "Chrome");
        assert!(!out[0].renamed);
        assert_eq!(out[0].detected_name.as_deref(), Some("Chrome"));
    }

    #[test]
    fn an_old_file_with_another_name_keeps_it_without_guessing_a_base() {
        let out = merge(
            vec![named("chrome", "Google Chrome")],
            &[named("chrome", "Chrome del trabajo")],
        );

        assert_eq!(out[0].name, "Chrome del trabajo");
        assert!(out[0].renamed);
        assert_eq!(out[0].detected_name, None);
    }

    #[test]
    fn an_old_file_with_a_former_detected_name_adopts_the_new_one() {
        let found = Browser {
            former_names: vec!["Chrome".to_owned()],
            ..named("chrome", "Google Chrome")
        };
        let out = merge(vec![found], &[named("chrome", "Chrome")]);

        assert_eq!(out[0].name, "Google Chrome");
        assert!(!out[0].renamed);
        assert_eq!(out[0].detected_name.as_deref(), Some("Google Chrome"));
    }

    #[test]
    fn a_json_file_without_the_base_gets_it_after_a_merge() {
        let old = serde_json::json!({ "id": "chrome", "name": "Chrome", "exe": "chrome.exe" });
        let saved: Browser = serde_json::from_value(old).unwrap();
        assert_eq!(saved.detected_name, None);

        let out = merge(vec![named("chrome", "Chrome")], &[saved]);
        let written = serde_json::to_value(&out[0]).unwrap();

        assert_eq!(written["detected_name"], "Chrome");
    }

    #[test]
    fn a_file_an_old_version_rewrote_without_the_base_keeps_a_real_rename() {
        let rewritten = serde_json::json!({
            "id": "chrome", "name": "Chrome del trabajo", "exe": "chrome.exe"
        });
        let saved: Browser = serde_json::from_value(rewritten).unwrap();

        let out = merge(vec![named("chrome", "Google Chrome")], &[saved]);

        assert_eq!(out[0].name, "Chrome del trabajo");
        assert!(out[0].renamed);
        assert!(
            serde_json::to_value(&out[0])
                .unwrap()
                .get("detected_name")
                .is_none()
        );
    }

    #[test]
    fn former_names_are_never_read_from_nor_written_to_the_file() {
        let raw = serde_json::json!({
            "id": "chrome", "name": "Chrome", "exe": "chrome.exe",
            "former_names": ["Old"]
        });
        let read: Browser = serde_json::from_value(raw).unwrap();
        assert!(read.former_names.is_empty());

        let loaded = Browser {
            former_names: vec!["Old".to_owned()],
            ..read
        };
        let written = serde_json::to_value(&loaded).unwrap();
        assert!(written.get("former_names").is_none());
    }

    #[test]
    fn a_browser_detected_for_the_first_time_records_its_name() {
        let out = merge(vec![named("chrome", "Chrome")], &[]);

        assert_eq!(out[0].detected_name.as_deref(), Some("Chrome"));
        assert!(!out[0].renamed);
    }

    #[test]
    fn a_duplicate_has_no_detected_name_and_counts_as_renamed() {
        let original = saved_with_base("Chrome", "Chrome");
        let copy = original.duplicated("chrome-2".to_owned(), "Chrome 2");

        assert_eq!(copy.detected_name, None);
        assert!(copy.former_names.is_empty());
        assert!(copy.renamed);
    }
}
