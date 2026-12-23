//! What the settings screen may change about a browser, checked before it is saved.

use std::collections::BTreeMap;

use crate::platform::{AppNames, Current};
use linkunbound_core::{Browser, Profile, usable_key};

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ColorFrom {
    Person,
    Browser,
    Tabear,
}

/// Where a browser's profiles were read, so the screen names the place it really read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ProfilesFrom {
    /// The browser's own files, found by detection.
    Detection,
    /// The Local State of the folder a browser added by hand opens, named in `profiles_file`.
    File,
    /// tabear's own list: a browser added by hand whose profiles no file gave.
    Saved,
}

#[derive(Debug, serde::Serialize)]
pub struct ProfileView {
    pub id: String,
    pub name: String,
    pub color: String,
    pub color_from: ColorFrom,
    pub initial: String,
    /// A data URL: the page cannot read a path.
    pub picture: Option<String>,
    pub is_default: bool,
    pub hidden: bool,
    pub key: Option<char>,
}

#[derive(serde::Serialize)]
pub struct BrowserView {
    pub id: String,
    pub name: String,
    /// What the picker calls it: short for a detected one, as written for one the person named.
    pub short: String,
    pub exe: String,
    pub profiles: Vec<ProfileView>,
    pub profiles_from: ProfilesFrom,
    /// The file the profiles of a browser added by hand were read from, when one gave them.
    pub profiles_file: Option<String>,
    /// Named, not just counted: a rule can point at one profile of a browser,
    /// so the screen has to be able to offer them apart.
    pub profile_names: Vec<(String, String)>,
    pub private: bool,
    pub custom: bool,
    pub hidden: bool,
    pub icon: Option<String>,
    /// Quoted back the way it has to be typed, or a value with a space in it would be split
    /// the next time the form was saved.
    pub args: String,
    pub private_flag: Option<String>,
    pub icon_path: Option<String>,
    /// The key chosen for each row, by profile id, or by "" for a browser with no profiles.
    pub keys: BTreeMap<String, char>,
    /// The key each row shows in the picker, chosen or not, so an empty box can say which it got.
    pub shown_keys: BTreeMap<String, char>,
    /// The profiles kept out of the picker, by id.
    pub hidden_profiles: Vec<String>,
    pub profiles_guarded: Option<linkunbound_core::Guarded>,
}

pub fn seen(browser: &Browser, shown_keys: BTreeMap<String, char>) -> BrowserView {
    seen_with(browser, shown_keys, picture_data)
}

pub fn seen_with(
    browser: &Browser,
    shown_keys: BTreeMap<String, char>,
    picture: impl Fn(&str) -> Option<String>,
) -> BrowserView {
    let default = browser.default_profile().map(|p| p.id.as_str());
    let profiles = browser
        .profiles
        .iter()
        .map(|p| profile_view(browser, p, default, &shown_keys, &picture))
        .collect();
    let profiles_file = browser
        .custom
        .then(|| browser.profile_sources.first())
        .flatten()
        .map(|path| path.to_string_lossy().into_owned());
    let profiles_from = match (browser.custom, &profiles_file) {
        (false, _) => ProfilesFrom::Detection,
        (true, Some(_)) => ProfilesFrom::File,
        (true, None) => ProfilesFrom::Saved,
    };
    BrowserView {
        profiles,
        profiles_from,
        profiles_file,
        profile_names: browser
            .profiles
            .iter()
            .map(|p| (p.id.clone(), p.name.clone()))
            .collect(),
        private: browser.private_flag.is_some(),
        icon: crate::icon_data(browser.icon_source(), &browser.id),
        id: browser.id.clone(),
        name: browser.name.clone(),
        short: short_of(browser),
        exe: browser.exe.clone(),
        custom: browser.custom,
        hidden: browser.hidden,
        args: linkunbound_core::join_args(&browser.extra_args),
        private_flag: browser.private_flag.clone(),
        icon_path: browser.icon_path.clone(),
        keys: browser.keys.clone(),
        shown_keys,
        hidden_profiles: browser.hidden_profiles.iter().cloned().collect(),
        profiles_guarded: browser.profiles_guarded,
    }
}

fn short_of(browser: &Browser) -> String {
    if browser.renamed || browser.custom {
        browser.name.trim().to_owned()
    } else {
        linkunbound_shell::short_name(&browser.name)
    }
}

fn profile_view(
    browser: &Browser,
    profile: &Profile,
    default: Option<&str>,
    shown_keys: &BTreeMap<String, char>,
    picture: &impl Fn(&str) -> Option<String>,
) -> ProfileView {
    let chosen = browser.profile_colors.get(&profile.id).and_then(|c| hex(c));
    let own = profile.color.as_deref().and_then(hex);
    let color_from = match (&chosen, &own) {
        (Some(_), _) => ColorFrom::Person,
        (None, Some(_)) => ColorFrom::Browser,
        (None, None) => ColorFrom::Tabear,
    };
    ProfileView {
        id: profile.id.clone(),
        name: profile.name.clone(),
        color: browser.badge_color(profile),
        color_from,
        initial: profile.initial(),
        picture: profile.picture.as_deref().and_then(picture),
        is_default: default == Some(profile.id.as_str()),
        hidden: browser.hidden_profiles.contains(&profile.id),
        key: shown_keys.get(&profile.id).copied(),
    }
}

/// The core's own rule, which it keeps private.
fn hex(raw: &str) -> Option<String> {
    let digits = raw.trim().strip_prefix('#')?;
    (digits.len() == 6 && digits.bytes().all(|b| b.is_ascii_hexdigit()))
        .then(|| format!("#{}", digits.to_ascii_lowercase()))
}

fn picture_data(path: &str) -> Option<String> {
    use base64::Engine;
    let path = std::path::Path::new(path);
    if !path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("png"))
        || linkunbound_core::is_remote(&path.to_string_lossy())
    {
        return None;
    }
    let bytes = linkunbound_core::readable_png(path)?;
    Some(format!(
        "data:image/png;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(bytes)
    ))
}

pub fn views(all: &[Browser]) -> Vec<BrowserView> {
    let shown = linkunbound_core::picker_keys(all);
    // The picker's own names, so two alike carry the same channel or folder they carry there.
    let named: BTreeMap<String, String> = linkunbound_shell::destinations(all)
        .into_iter()
        .map(|row| (row.browser_id.clone(), row.shown_name()))
        .collect();
    all.iter()
        .zip(shown)
        .map(|(b, keys)| {
            let mut view = seen(b, keys);
            if let Some(short) = named.get(&b.id) {
                view.short.clone_from(short);
            }
            view
        })
        .collect()
}

/// What the settings screen can change about a browser it owns.
#[derive(serde::Deserialize)]
pub struct Edit {
    pub name: String,
    pub exe: String,
    /// The line as it was typed, not the words in it: a value in quotes is one argument, and
    /// deciding that in the form put the rule somewhere nothing could test it.
    pub args: String,
    pub private_flag: Option<String>,
    pub icon_path: Option<String>,
    /// What was typed for each row; an empty box leaves the row to the defaults.
    #[serde(default)]
    pub keys: BTreeMap<String, String>,
}

/// A network path is refused unread: merely asking whether it is a file signs in to its host.
pub fn readable(path: &str) -> bool {
    if linkunbound_core::is_remote(path) {
        return false;
    }
    let path = std::path::Path::new(path);
    path.is_file() || Current.is_bundle(path)
}

pub fn hidden_in(mut all: Vec<Browser>, id: &str, hidden: bool) -> Result<Vec<Browser>, String> {
    let Some(at) = all.iter().position(|b| b.id == id) else {
        return Err("browserGone".to_owned());
    };
    if hidden {
        all[at].hidden = true;
    } else {
        shown_at(&mut all, at);
    }
    Ok(all)
}

/// Hidden, its keys were free to give away; back in the picker, it lets go of those now taken.
fn shown_at(all: &mut [Browser], at: usize) {
    if !all[at].hidden {
        return;
    }
    let taken: Vec<char> = all
        .iter()
        .enumerate()
        .filter(|(i, b)| *i != at && !b.hidden)
        .flat_map(|(_, b)| {
            b.keys
                .values()
                .filter_map(|k| linkunbound_core::usable_key(*k))
        })
        .collect();
    let found = &mut all[at];
    found
        .keys
        .retain(|_, k| linkunbound_core::usable_key(*k).is_none_or(|k| !taken.contains(&k)));
    found.hidden = false;
}

/// One profile out of the picker or back in it; the browser's other rows are left as they are.
pub fn profile_hidden_in(
    mut all: Vec<Browser>,
    id: &str,
    profile: &str,
    hidden: bool,
) -> Result<Vec<Browser>, String> {
    let Some(found) = all.iter_mut().find(|b| b.id == id) else {
        return Err("browserGone".to_owned());
    };
    if found.profile(profile).is_none() {
        return Err("browserGone".to_owned());
    }
    if hidden {
        found.hidden_profiles.insert(profile.to_owned());
    } else {
        found.hidden_profiles.remove(profile);
    }
    Ok(all)
}

/// An unnamed profile goes last: one detected since the screen was drawn must not fall off.
pub fn profiles_ordered_in(
    mut all: Vec<Browser>,
    id: &str,
    profiles: &[String],
) -> Result<Vec<Browser>, String> {
    let Some(found) = all.iter_mut().find(|b| b.id == id) else {
        return Err("browserGone".to_owned());
    };
    let mut order: Vec<String> = Vec::with_capacity(found.profiles.len());
    for named in profiles.iter().chain(found.profiles.iter().map(|p| &p.id)) {
        if found.profile(named).is_some() && !order.contains(named) {
            order.push(named.clone());
        }
    }
    found.profile_order = order;
    found.put_profiles_in_order();
    Ok(all)
}

pub fn profile_colored_in(
    mut all: Vec<Browser>,
    id: &str,
    profile: &str,
    color: Option<&str>,
) -> Result<Vec<Browser>, String> {
    let Some(found) = all.iter_mut().find(|b| b.id == id) else {
        return Err("browserGone".to_owned());
    };
    if found.profile(profile).is_none() {
        return Err("browserGone".to_owned());
    }
    match color.map(str::trim).filter(|c| !c.is_empty()) {
        None => {
            found.profile_colors.remove(profile);
        }
        Some(said) => {
            let color = hex(said).ok_or_else(|| format!("colorUnusable:{said}"))?;
            found.profile_colors.insert(profile.to_owned(), color);
        }
    }
    Ok(all)
}

/// The default is the first profile shown, so a hidden one has to come back to be it.
pub fn profile_made_default_in(
    mut all: Vec<Browser>,
    id: &str,
    profile: &str,
) -> Result<Vec<Browser>, String> {
    let Some(found) = all.iter_mut().find(|b| b.id == id) else {
        return Err("browserGone".to_owned());
    };
    if found.profile(profile).is_none() {
        return Err("browserGone".to_owned());
    }
    found.hidden_profiles.remove(profile);
    profiles_ordered_in(all, id, &[profile.to_owned()])
}

pub fn all_shown(mut all: Vec<Browser>) -> Vec<Browser> {
    for at in 0..all.len() {
        shown_at(&mut all, at);
        all[at].hidden_profiles.clear();
    }
    all
}

/// A detected browser is hidden, never removed: the next scan would bring it
/// back and the deletion would look like it failed.
pub fn without(mut all: Vec<Browser>, id: &str) -> Result<Vec<Browser>, String> {
    if !all.iter().any(|b| b.id == id && b.custom) {
        return Err("browserNotYours".to_owned());
    }
    all.retain(|b| b.id != id);
    Ok(all)
}

/// Never reuses a number a live entry already holds, or editing one would
/// rename the other.
pub fn free_id(all: &[Browser]) -> String {
    (1..)
        .map(|n| format!("custom-{n}"))
        .find(|id| !all.iter().any(|b| &b.id == id))
        .unwrap_or_else(|| "custom-1".to_owned())
}

/// Whether a browser added by hand goes by this id: a number here, a name or a date in 1.x.
pub fn added_by_hand(id: &str) -> bool {
    id.starts_with("custom-")
}

pub fn added(
    mut all: Vec<Browser>,
    edit: Edit,
    exists: impl Fn(&str) -> bool,
) -> Result<Vec<Browser>, String> {
    if !exists(&edit.exe) {
        return Err("browserNoProgram".to_owned());
    }
    let id = free_id(&all);
    let keys = keyed(&all, &id, &edit.keys)?;
    let private_flag = private_flag(edit.private_flag, &edit.exe);
    let mut mine = Browser {
        id,
        name: edit.name,
        exe: edit.exe,
        extra_args: linkunbound_core::split_args(&edit.args),
        private_flag,
        icon_path: edit.icon_path.filter(|p| !p.is_empty()),
        custom: true,
        keys,
        ..Default::default()
    };
    mine.read_hand_added_profiles();
    all.push(mine);
    Ok(all)
}

pub fn edited(
    mut all: Vec<Browser>,
    id: &str,
    edit: Edit,
    exists: impl Fn(&str) -> bool,
) -> Result<Vec<Browser>, String> {
    let keys = keyed(&all, id, &edit.keys)?;
    let Some(found) = all.iter_mut().find(|b| b.id == id) else {
        return Err("browserGone".to_owned());
    };
    found.keys = keys;
    let launched_as = (found.exe.clone(), found.extra_args.clone());
    if found.custom {
        if !exists(&edit.exe) {
            return Err("browserNoProgram".to_owned());
        }
        found.exe = edit.exe;
    }
    found.name = edit.name;
    found.extra_args = linkunbound_core::split_args(&edit.args);
    // Detection knows how a browser it found opens privately, and keeps that; where it found one
    // it does not know — a family off its list — the flag is the person's to say, as for a
    // browser they added themselves.
    if found.custom || linkunbound_core::private_flag_for(&found.exe).is_none() {
        found.private_flag = private_flag(edit.private_flag, &found.exe);
    }
    found.icon_path = edit.icon_path.filter(|p| !p.is_empty());
    if found.custom {
        if launched_as != (found.exe.clone(), found.extra_args.clone()) {
            found.profiles.clear();
        }
        found.read_hand_added_profiles();
    }
    Ok(all)
}

/// The keys typed for one browser's rows. One that another row already holds is refused rather
/// than kept: the picker would give it to whichever row comes first, and the other would
/// silently lose it.
pub fn keyed(
    all: &[Browser],
    id: &str,
    typed: &BTreeMap<String, String>,
) -> Result<BTreeMap<String, char>, String> {
    let rows: Vec<String> = all.iter().find(|b| b.id == id).map_or_else(
        || vec![String::new()],
        |b| {
            b.rows()
                .iter()
                .map(|p| p.map(|p| p.id.clone()).unwrap_or_default())
                .collect()
        },
    );
    let mut keys = BTreeMap::new();
    for (row, said) in typed {
        let said = said.trim();
        if said.is_empty() || !rows.contains(row) {
            continue;
        }
        let mut chars = said.chars();
        let key = chars
            .next()
            .and_then(usable_key)
            .filter(|_| chars.next().is_none())
            .ok_or_else(|| "keyUnusable".to_owned())?;
        if keys.values().any(|k| *k == key) {
            return Err("keyTwice".to_owned());
        }
        if let Some(holder) = holder_of(all, id, key) {
            return Err(format!("keyTaken:{holder}"));
        }
        keys.insert(row.clone(), key);
    }
    Ok(keys)
}

/// The switch typed, or when the box was left empty the one the browser's family is known to use:
/// few people know `--incognito` exists, let alone that Edge spells it `-inprivate`.
fn private_flag(typed: Option<String>, exe: &str) -> Option<String> {
    typed
        .filter(|f| !f.trim().is_empty())
        .or_else(|| linkunbound_core::private_flag_for(exe).map(str::to_owned))
}

/// Who else holds a key: the browser's name, with the profile's when it is one of several.
fn holder_of(all: &[Browser], id: &str, key: char) -> Option<String> {
    all.iter()
        .filter(|b| b.id != id && !b.hidden)
        .find_map(|b| {
            let held = b
                .rows()
                .into_iter()
                .find(|p| b.key_for(p.map(|p| p.id.as_str())) == Some(key))?;
            Some(held.map_or_else(|| b.name.clone(), |p| format!("{} · {}", b.name, p.name)))
        })
}

#[cfg(test)]
mod tests {
    use super::{
        ColorFrom, Edit, ProfilesFrom, added, all_shown, edited, hidden_in, keyed, picture_data,
        profile_colored_in, profile_hidden_in, profile_made_default_in, profiles_ordered_in, seen,
        seen_with,
    };
    use linkunbound_core::{Browser, Profile};
    use std::collections::BTreeMap;

    fn browser(id: &str, profiles: &[(&str, &str)]) -> Browser {
        Browser {
            id: id.to_owned(),
            name: "Google Chrome".to_owned(),
            exe: "chrome.exe".to_owned(),
            profiles: profiles
                .iter()
                .map(|(id, name)| Profile {
                    id: (*id).to_owned(),
                    name: (*name).to_owned(),
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        }
    }

    #[test]
    fn a_browser_left_unread_reaches_the_screen_marked_so() {
        let mut guarded = browser("chrome", &[("Default", "Work")]);
        assert_eq!(seen(&guarded, BTreeMap::new()).profiles_guarded, None);

        guarded.profiles_guarded = Some(linkunbound_core::Guarded::Refused);
        let view = seen(&guarded, BTreeMap::new());
        assert_eq!(
            view.profiles_guarded,
            Some(linkunbound_core::Guarded::Refused)
        );
        assert_eq!(view.profiles.len(), 1);
        let json = serde_json::to_value(&view).unwrap();
        assert_eq!(json["profiles_guarded"], "refused");
    }

    #[test]
    fn a_detected_browser_gets_the_short_name_and_keeps_the_full_one() {
        let view = seen(&browser("chrome", &[("Default", "Work")]), BTreeMap::new());
        assert_eq!(view.short, "Chrome");
        assert_eq!(view.name, "Google Chrome");
    }

    #[test]
    fn a_renamed_browser_keeps_its_name_as_the_short_one() {
        let mut renamed = browser("chrome", &[("Default", "Work")]);
        renamed.name = "  Work Chrome ".to_owned();
        renamed.renamed = true;
        assert_eq!(seen(&renamed, BTreeMap::new()).short, "Work Chrome");
    }

    #[test]
    fn a_custom_browser_keeps_its_name_as_the_short_one() {
        let mut own = browser("mine", &[("Default", "Main")]);
        own.name = "Google Chrome".to_owned();
        own.custom = true;
        assert_eq!(seen(&own, BTreeMap::new()).short, "Google Chrome");
    }

    #[test]
    fn views_give_two_alike_browsers_the_names_the_picker_gives_them() {
        let mut second = browser("chrome-two", &[("Default", "Home")]);
        second.exe = "other/chrome.exe".to_owned();
        let all = vec![browser("chrome", &[("Default", "Work")]), second];
        let expected: Vec<(String, String)> = linkunbound_shell::destinations(&all)
            .into_iter()
            .map(|row| (row.browser_id.clone(), row.shown_name()))
            .collect();
        assert_eq!(expected.len(), 2);
        let got: Vec<(String, String)> = super::views(&all)
            .into_iter()
            .map(|v| (v.id, v.short))
            .collect();
        assert_eq!(got, expected);
    }

    #[test]
    fn a_hidden_browser_still_has_a_short_name() {
        let mut gone = browser("chrome", &[("Default", "Work")]);
        gone.hidden = true;
        let views = super::views(&[gone]);
        assert_eq!(views[0].short, "Chrome");
    }

    /// One profile leaves the picker and comes back; the others and the browser stay; a profile
    /// a scan no longer finds cannot be hidden.
    #[test]
    fn a_profile_is_hidden_and_shown_on_its_own() {
        let all = vec![browser(
            "chrome",
            &[("Default", "Work"), ("Profile 1", "Home")],
        )];
        let hidden = profile_hidden_in(all, "chrome", "Profile 1", true).expect("there to hide");
        let rows: Vec<&str> = hidden[0]
            .shown_rows()
            .iter()
            .flatten()
            .map(|p| p.name.as_str())
            .collect();
        assert_eq!(rows, ["Work"]);
        assert!(!hidden[0].hidden);
        assert!(profile_hidden_in(hidden.clone(), "chrome", "Profile 9", true).is_err());
        assert!(profile_hidden_in(hidden.clone(), "brave", "Default", true).is_err());
        let shown = profile_hidden_in(hidden, "chrome", "Profile 1", false).expect("and back");
        assert_eq!(shown[0].shown_rows().len(), 2);
    }

    fn profile_ids(browser: &Browser) -> Vec<&str> {
        browser.profiles.iter().map(|p| p.id.as_str()).collect()
    }

    /// The order is kept in `profile_order` and shown in `profiles`, with unnamed profiles last.
    #[test]
    fn profiles_are_reordered_and_the_unnamed_ones_stay_at_the_end() {
        let all = vec![browser(
            "chrome",
            &[
                ("Default", "Work"),
                ("Profile 1", "Home"),
                ("Profile 2", "Kids"),
            ],
        )];
        let names = |ids: &[&str]| ids.iter().map(|id| (*id).to_owned()).collect::<Vec<_>>();

        let moved = profiles_ordered_in(
            all,
            "chrome",
            &names(&["Profile 2", "Default", "Profile 1"]),
        )
        .expect("there to move");
        assert_eq!(
            profile_ids(&moved[0]),
            ["Profile 2", "Default", "Profile 1"]
        );
        assert_eq!(
            moved[0].profile_order,
            ["Profile 2", "Default", "Profile 1"]
        );

        let partial =
            profiles_ordered_in(moved, "chrome", &names(&["Profile 1"])).expect("partial");
        assert_eq!(
            profile_ids(&partial[0]),
            ["Profile 1", "Profile 2", "Default"]
        );
        assert_eq!(
            partial[0].profile_order,
            ["Profile 1", "Profile 2", "Default"]
        );
    }

    #[test]
    fn an_unknown_or_repeated_profile_is_ignored_when_ordering() {
        let all = vec![browser(
            "chrome",
            &[("Default", "Work"), ("Profile 1", "Home")],
        )];
        let asked = ["Profile 9", "Profile 1", "Profile 1", "Default"]
            .map(str::to_owned)
            .to_vec();

        let moved = profiles_ordered_in(all, "chrome", &asked).expect("there to move");

        assert_eq!(profile_ids(&moved[0]), ["Profile 1", "Default"]);
        assert_eq!(moved[0].profile_order, ["Profile 1", "Default"]);
    }

    #[test]
    fn ordering_the_profiles_of_a_browser_that_is_gone_fails() {
        let all = vec![browser(
            "chrome",
            &[("Default", "Work"), ("Profile 1", "Home")],
        )];
        let error = profiles_ordered_in(all, "brave", &["Default".to_owned()]).unwrap_err();
        assert_eq!(error, "browserGone");
    }

    #[test]
    fn the_profiles_of_a_custom_browser_can_be_ordered_too() {
        let mut mine = browser("custom-1", &[("a", "A"), ("b", "B")]);
        mine.custom = true;

        let moved = profiles_ordered_in(vec![mine], "custom-1", &["b".to_owned(), "a".to_owned()])
            .expect("there to move");

        assert_eq!(profile_ids(&moved[0]), ["b", "a"]);
        assert!(moved[0].custom);
    }

    fn typed(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(row, key)| ((*row).to_owned(), (*key).to_owned()))
            .collect()
    }

    /// Most people have never heard of `--incognito`: a browser added by hand whose family is
    /// known opens privately without anyone typing it, and a switch typed on purpose still wins.
    #[test]
    fn a_known_browser_brings_its_own_private_switch() {
        let add = |exe: &str, flag: &str| {
            let edit = Edit {
                name: "Mío".to_owned(),
                exe: exe.to_owned(),
                args: String::new(),
                private_flag: Some(flag.to_owned()),
                icon_path: None,
                keys: BTreeMap::new(),
            };
            added(Vec::new(), edit, |_| true).expect("there")[0]
                .private_flag
                .clone()
        };
        let chrome = "C:/Program Files/Google/Chrome/Application/chrome.exe";
        assert_eq!(add(chrome, "").as_deref(), Some("--incognito"));
        assert_eq!(
            add("C:/Edge/msedge.exe", " ").as_deref(),
            Some("-inprivate")
        );
        assert_eq!(add(chrome, "--otra").as_deref(), Some("--otra"));
        assert_eq!(add("C:/Apps/raro.exe", "").as_deref(), None);
    }

    /// A hidden browser holds no key, so another may take its key meanwhile; shown again, it lets
    /// go of that one rather than share it, and keeps the rest.
    #[test]
    fn a_browser_shown_again_lets_go_of_a_key_given_away() {
        let mut edge = browser("edge", &[]);
        edge.hidden = true;
        edge.keys.insert(String::new(), 'H');
        let mut firefox = browser("firefox", &[]);
        firefox.keys.insert(String::new(), 'H');
        let mut kept = browser("brave", &[]);
        kept.hidden = true;
        kept.keys.insert(String::new(), 'B');

        let shown = hidden_in(vec![edge, firefox, kept], "edge", false).expect("there");
        assert!(shown[0].keys.is_empty(), "Firefox has H now");
        assert_eq!(shown[1].key_for(None), Some('H'));
        let back = hidden_in(shown, "brave", false).expect("there");
        assert_eq!(back[2].key_for(None), Some('B'), "nobody took B");
    }

    /// A key is one digit from 1 or one letter, kept in capitals, and only while no other row holds
    /// it: the second row would never be reached by it.
    #[test]
    fn a_key_is_kept_only_while_no_other_row_holds_it() {
        let mut chrome = browser(
            "chrome",
            &[("Default", "Personal"), ("Profile 1", "Trabajo")],
        );
        chrome.keys.insert("Profile 1".to_owned(), 'W');
        let all = vec![chrome, browser("custom-1", &[])];

        let kept = keyed(&all, "custom-1", &typed(&[("", "p"), ("other", " ")])).expect("free");
        assert_eq!(
            kept,
            BTreeMap::from([(String::new(), 'P')]),
            "a blank box is no key"
        );
        assert_eq!(
            keyed(&all, "custom-1", &typed(&[("", "w")])).unwrap_err(),
            "keyTaken:Google Chrome · Trabajo"
        );
        assert_eq!(
            keyed(&all, "custom-1", &typed(&[("", "0")])).unwrap_err(),
            "keyUnusable"
        );
        assert_eq!(
            keyed(&all, "custom-1", &typed(&[("", "ab")])).unwrap_err(),
            "keyUnusable"
        );
        assert_eq!(
            keyed(
                &all,
                "chrome",
                &typed(&[("Default", "Q"), ("Profile 1", "q")])
            )
            .unwrap_err(),
            "keyTwice",
            "two rows of one browser cannot share one either"
        );
        assert_eq!(
            keyed(&all, "chrome", &typed(&[("Profile 1", "w")])).expect("its own key"),
            BTreeMap::from([("Profile 1".to_owned(), 'W')])
        );

        let mut hidden = browser("edge", &[]);
        hidden.hidden = true;
        hidden.keys.insert(String::new(), 'H');
        let mut lower = browser("brave", &[]);
        lower.keys.insert(String::new(), 'l');
        let others = [hidden, lower];
        assert!(
            keyed(&others, "custom-1", &typed(&[("", "h")])).is_ok(),
            "a hidden browser is not in the picker and holds nothing"
        );
        assert!(
            keyed(&others, "custom-1", &typed(&[("", "L")])).is_err(),
            "a key written in lowercase by hand still holds"
        );

        assert_eq!(
            keyed(&all, "custom-1", &typed(&[("Profile 9", "z")])).expect("ignored"),
            BTreeMap::new(),
            "a row the browser does not have keeps no key"
        );

        let mut plain = browser("firefox", &[]);
        plain.name = "Firefox".to_owned();
        plain.keys.insert(String::new(), 'F');
        assert_eq!(
            keyed(&[plain], "custom-1", &typed(&[("", "F")])).unwrap_err(),
            "keyTaken:Firefox",
            "a browser with no profiles is named alone"
        );
    }

    fn keyed_browser(id: &str, hidden: bool, keys: &[(&str, char)]) -> Browser {
        Browser {
            hidden,
            keys: keys.iter().map(|(p, k)| ((*p).to_owned(), *k)).collect(),
            ..browser(id, &[("Default", "Work")])
        }
    }

    #[test]
    fn show_all_brings_back_hidden_browsers_and_hidden_profiles() {
        let mut chrome = browser("chrome", &[("Default", "Work"), ("Profile 1", "Home")]);
        chrome.hidden = true;
        chrome.hidden_profiles.insert("Profile 1".to_owned());
        let mut mine = browser("custom-1", &[("Default", "Work")]);
        mine.custom = true;
        mine.hidden = true;
        mine.hidden_profiles.insert("Default".to_owned());

        let shown = all_shown(vec![chrome, mine]);

        assert!(shown.iter().all(|b| !b.hidden));
        assert!(shown.iter().all(|b| b.hidden_profiles.is_empty()));
    }

    #[test]
    fn show_all_makes_a_returning_browser_let_go_of_keys_another_took() {
        let all = vec![
            keyed_browser("firefox", false, &[("Default", 'Q')]),
            keyed_browser("chrome", true, &[("Default", 'Q'), ("Profile 1", 'W')]),
        ];

        let shown = all_shown(all);

        assert_eq!(shown[0].keys.get("Default"), Some(&'Q'));
        assert!(!shown[1].keys.contains_key("Default"));
        assert_eq!(shown[1].keys.get("Profile 1"), Some(&'W'));
    }

    #[test]
    fn show_all_lets_the_first_of_two_hidden_browsers_keep_a_shared_key() {
        let all = vec![
            keyed_browser("chrome", true, &[("Default", 'Q')]),
            keyed_browser("brave", true, &[("Default", 'Q')]),
        ];

        let shown = all_shown(all);

        assert_eq!(shown[0].keys.get("Default"), Some(&'Q'));
        assert!(shown[1].keys.is_empty());
    }

    #[test]
    fn a_chosen_color_is_stored_in_lowercase() {
        let all = vec![browser("chrome", &[("Default", "Work")])];

        let colored =
            profile_colored_in(all, "chrome", "Default", Some("#AABBCC")).expect("a color");

        assert_eq!(
            colored[0].profile_colors.get("Default").map(String::as_str),
            Some("#aabbcc")
        );
        let view = seen(&colored[0], Default::default());
        assert_eq!(view.profiles[0].color, "#aabbcc");
        assert_eq!(view.profiles[0].color_from, ColorFrom::Person);
    }

    #[test]
    fn names_where_the_profiles_were_read() {
        let detected = browser("chrome", &[("Default", "Work")]);
        let view = seen(&detected, Default::default());
        assert_eq!(view.profiles_from, ProfilesFrom::Detection);
        assert_eq!(view.profiles_file, None);

        let mut saved = browser("custom-1", &[("Default", "Work")]);
        saved.custom = true;
        let view = seen(&saved, Default::default());
        assert_eq!(view.profiles_from, ProfilesFrom::Saved);
        assert_eq!(view.profiles_file, None);

        let mut read = saved.clone();
        read.profile_sources = vec!["C:/Apps/Thorium/User Data/Local State".into()];
        let view = seen(&read, Default::default());
        assert_eq!(view.profiles_from, ProfilesFrom::File);
        assert_eq!(
            view.profiles_file.as_deref(),
            Some("C:/Apps/Thorium/User Data/Local State")
        );
    }

    #[test]
    fn clearing_a_color_falls_back_to_the_browser_one_or_to_tabear() {
        for clear in [None, Some("  ")] {
            let mut own = browser("chrome", &[("Default", "Work"), ("Profile 1", "Home")]);
            own.profiles[0].color = Some("#112233".to_owned());
            let colored = profile_colored_in(vec![own], "chrome", "Default", Some("#aabbcc"))
                .and_then(|all| profile_colored_in(all, "chrome", "Profile 1", Some("#ddeeff")))
                .expect("colors");

            let cleared = profile_colored_in(colored, "chrome", "Default", clear)
                .and_then(|all| profile_colored_in(all, "chrome", "Profile 1", clear))
                .expect("cleared");

            assert!(cleared[0].profile_colors.is_empty());
            let view = seen(&cleared[0], Default::default());
            assert_eq!(view.profiles[0].color_from, ColorFrom::Browser);
            assert_eq!(view.profiles[0].color, "#112233");
            assert_eq!(view.profiles[1].color_from, ColorFrom::Tabear);
        }
    }

    #[test]
    fn a_color_that_is_not_a_hex_is_refused_and_unknown_targets_are_gone() {
        let all = vec![browser("chrome", &[("Default", "Work")])];

        let bad = profile_colored_in(all.clone(), "chrome", "Default", Some("red"))
            .expect_err("not a color");
        assert!(bad.starts_with("colorUnusable:"), "{bad}");
        let short = profile_colored_in(all.clone(), "chrome", "Default", Some("#abc"))
            .expect_err("too short");
        assert!(short.starts_with("colorUnusable:"), "{short}");
        assert_eq!(
            profile_colored_in(all.clone(), "brave", "Default", Some("#aabbcc")).unwrap_err(),
            "browserGone"
        );
        assert_eq!(
            profile_colored_in(all, "chrome", "Profile 9", Some("#aabbcc")).unwrap_err(),
            "browserGone"
        );
    }

    #[test]
    fn making_a_profile_the_default_puts_it_first_and_brings_it_back_if_hidden() {
        let mut chrome = browser(
            "chrome",
            &[
                ("Default", "Work"),
                ("Profile 1", "Home"),
                ("Profile 2", "Kids"),
            ],
        );
        chrome.hidden_profiles.insert("Profile 2".to_owned());

        let made = profile_made_default_in(vec![chrome], "chrome", "Profile 2").expect("default");

        assert_eq!(
            made[0].profile_order.first().map(String::as_str),
            Some("Profile 2")
        );
        assert_eq!(profile_ids(&made[0])[0], "Profile 2");
        assert!(made[0].hidden_profiles.is_empty());
        let view = seen(&made[0], Default::default());
        let defaults: Vec<&str> = view
            .profiles
            .iter()
            .filter(|p| p.is_default)
            .map(|p| p.id.as_str())
            .collect();
        assert_eq!(defaults, ["Profile 2"]);
    }

    #[test]
    fn making_an_unknown_profile_the_default_is_gone() {
        let all = vec![browser("chrome", &[("Default", "Work")])];

        assert_eq!(
            profile_made_default_in(all.clone(), "brave", "Default").unwrap_err(),
            "browserGone"
        );
        assert_eq!(
            profile_made_default_in(all, "chrome", "Profile 9").unwrap_err(),
            "browserGone"
        );
    }

    #[test]
    fn a_profile_view_carries_the_picture_initial_hidden_and_key() {
        let mut chrome = browser("chrome", &[("Default", "work"), ("Profile 1", "Home")]);
        chrome.profiles[0].picture = Some("C:/pics/a.png".to_owned());
        chrome.hidden_profiles.insert("Profile 1".to_owned());
        let keys = BTreeMap::from([("Default".to_owned(), 'Q')]);

        let view = seen_with(&chrome, keys, |path| Some(format!("data:{path}")));

        assert_eq!(
            view.profiles[0].picture.as_deref(),
            Some("data:C:/pics/a.png")
        );
        assert_eq!(view.profiles[1].picture, None);
        assert_eq!(view.profiles[0].initial, "W");
        assert!(!view.profiles[0].hidden);
        assert!(view.profiles[1].hidden);
        assert_eq!(view.profiles[0].key, Some('Q'));
        assert_eq!(view.profiles[1].key, None);
    }

    const ONE_RED_PIXEL: [u8; 70] = [
        0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44,
        0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1f,
        0x15, 0xc4, 0x89, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0xf8,
        0xcf, 0xc0, 0xf0, 0x1f, 0x00, 0x05, 0x00, 0x01, 0xff, 0x89, 0x99, 0x3d, 0x1d, 0x00, 0x00,
        0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
    ];

    #[test]
    fn a_picture_is_read_only_from_a_local_png() {
        let dir = tempfile::tempdir().expect("a temp dir");
        let png = dir.path().join("a.png");
        let txt = dir.path().join("a.txt");
        std::fs::write(&png, ONE_RED_PIXEL).expect("write png");
        std::fs::write(&txt, ONE_RED_PIXEL).expect("write txt");

        let data = picture_data(&png.to_string_lossy()).expect("a data url");
        assert!(data.starts_with("data:image/png;base64,iVBORw0KGgo"));
        for broken in [&[][..], &[1u8, 2, 3][..], &ONE_RED_PIXEL[..40]] {
            std::fs::write(&png, broken).expect("write a broken png");
            assert_eq!(picture_data(&png.to_string_lossy()), None);
        }
        assert_eq!(picture_data(&txt.to_string_lossy()), None);
        assert_eq!(
            picture_data(&dir.path().join("missing.png").to_string_lossy()),
            None
        );
        assert_eq!(picture_data("https://example.com/a.png"), None);
        let big = dir.path().join("big.png");
        std::fs::write(&big, vec![0u8; 1024 * 1024 + 1]).expect("write big png");
        assert_eq!(picture_data(&big.to_string_lossy()), None);
    }
    fn user_data_beside(exe_dir: &std::path::Path) {
        let data = exe_dir.join("User Data");
        std::fs::create_dir_all(&data).unwrap();
        let state = serde_json::json!({"profile": {"info_cache": {
            "Default": {"name": "Main"},
            "Profile 1": {"name": "Work"}
        }}});
        std::fs::write(data.join("Local State"), state.to_string()).unwrap();
    }

    fn hand_added(exe: &str, args: &str) -> Edit {
        Edit {
            name: "Mine".to_owned(),
            exe: exe.to_owned(),
            args: args.to_owned(),
            private_flag: None,
            icon_path: None,
            keys: BTreeMap::new(),
        }
    }

    #[test]
    fn an_added_browser_with_a_data_folder_beside_it_comes_with_its_profiles() {
        let tmp = tempfile::tempdir().unwrap();
        user_data_beside(tmp.path());
        let exe = tmp.path().join("chrome.exe").to_str().unwrap().to_owned();

        let all = added(Vec::new(), hand_added(&exe, ""), |_| true).expect("added");

        let ids: Vec<&str> = all[0].profiles.iter().map(|p| p.id.as_str()).collect();
        assert_eq!(ids, ["Default", "Profile 1"]);
        assert!(all[0].profiles[0].args[0].starts_with("--user-data-dir="));
    }

    #[test]
    fn an_edited_browser_reads_its_profiles_again_from_a_typed_user_data_dir() {
        let tmp = tempfile::tempdir().unwrap();
        let elsewhere = tmp.path().join("elsewhere");
        user_data_beside(&elsewhere.join("inner"));
        let data = elsewhere.join("inner").join("User Data");
        let exe = tmp.path().join("chrome.exe").to_str().unwrap().to_owned();
        let all = added(Vec::new(), hand_added(&exe, ""), |_| true).expect("added");
        assert!(all[0].profiles.is_empty());
        let id = all[0].id.clone();

        let line = format!("--user-data-dir=\"{}\"", data.to_str().unwrap());
        let all = edited(all, &id, hand_added(&exe, &line), |_| true).expect("edited");

        let ids: Vec<&str> = all[0].profiles.iter().map(|p| p.id.as_str()).collect();
        assert_eq!(ids, ["Default", "Profile 1"]);
        assert_eq!(all[0].profiles[0].args[0], "--profile-directory=Default");
    }
}
