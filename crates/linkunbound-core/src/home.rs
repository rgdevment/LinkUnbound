//! One folder every build reads, where a build's own folder is not shared with the others.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::store::{OWN, guarded, renamed_with_patience, written_through};

pub const HOME: &str = ".tabear";
pub const STORE_FAMILY: &str = "rgdevment.LinkUnbound-BrowserPicker_kdjgfdc2rb3gc";
const STORE_PREFIX: &str = "rgdevment.LinkUnbound-BrowserPicker_";

pub const POINTER: &str = "lives-in.txt";
pub const MOVED: &str = "MOVED.txt";
pub const LEDGER: &str = ".sources.json";
pub const EARLIER: &str = "earlier";
pub const TUCKED: &str = ".tucked";

pub const SETTINGS: [&str; 8] = [
    "rules.json",
    "preferences.json",
    "browsers.json",
    "shortcut",
    "theme",
    "locale",
    "edge_warning_dismissed",
    "global_hotkey",
];
const PICKED: &str = "picked";
pub const WITH_THEM: [&str; 2] = [PICKED, crate::APPS_SEEN];
pub const CARRIED: [&str; 7] = [
    crate::JOURNAL,
    crate::journal::LOG,
    crate::journal::ROTATED,
    crate::runs::RUNS,
    "rules.1x.json",
    "browsers.1x.json",
    "preferences.unread.json",
];
pub const ICONS: &str = "icons";
const OLD_RULES_AND_BROWSERS: [&str; 2] = ["rules.1x.json", "browsers.1x.json"];
const GUARDED: [&str; 3] = ["rules.json", "preferences.json", "browsers.json"];

const LANDING_TRIES: u32 = 10;
const LANDING_PAUSE: Duration = Duration::from_millis(200);
const LEFT_BEHIND: Duration = Duration::from_secs(10 * 60);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Flavor {
    Local,
    Store,
}

impl Flavor {
    #[must_use]
    pub fn of(packaged: bool) -> Self {
        if packaged { Self::Store } else { Self::Local }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Local => "local",
            Self::Store => "store",
        }
    }

    fn other(self) -> Self {
        match self {
            Self::Local => Self::Store,
            Self::Store => Self::Local,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    pub flavor: Flavor,
    pub layers: Vec<PathBuf>,
}

impl Source {
    fn file(&self, name: &str) -> Option<PathBuf> {
        self.layers
            .iter()
            .map(|layer| layer.join(name))
            .find(|at| at.is_file())
    }

    fn own(&self) -> Option<&Path> {
        self.layers.first().map(PathBuf::as_path)
    }

    fn holds(&self) -> bool {
        self.own().is_some_and(holds_ours)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Settled {
    Fresh,
    Moved,
    AlreadyThere,
    Failed(String),
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Ledger {
    moved_at: u64,
    #[serde(default)]
    open: Vec<Flavor>,
    #[serde(default)]
    kept: BTreeMap<Flavor, u64>,
}

#[must_use]
pub fn holds_ours(dir: &Path) -> bool {
    SETTINGS.iter().any(|name| dir.join(name).is_file())
}

/// Moved in, or written to as the home: a folder holding only a cache or a log is neither.
fn settled_in(new: &Path) -> bool {
    new.join(LEDGER).is_file() || holds_ours(new)
}

pub fn usual_of(new: &Path, old: &Path, store: impl FnOnce() -> Option<PathBuf>) -> PathBuf {
    if settled_in(new) {
        return new.to_path_buf();
    }
    if holds_ours(old) || store().is_some_and(|store| holds_ours(&store)) {
        return old.to_path_buf();
    }
    new.to_path_buf()
}

#[must_use]
pub fn store_dir_in(local: &Path) -> Option<PathBuf> {
    let inside = |package: PathBuf| package.join("LocalCache").join("Local").join(OWN);
    let packages = local.join("Packages");
    let exact = inside(packages.join(STORE_FAMILY));
    if exact.is_dir() {
        return Some(exact);
    }
    let prefix = STORE_PREFIX.to_ascii_lowercase();
    fs::read_dir(&packages)
        .ok()?
        .filter_map(Result::ok)
        .filter(|one| {
            one.file_name()
                .to_string_lossy()
                .to_ascii_lowercase()
                .starts_with(&prefix)
        })
        .map(|one| inside(one.path()))
        .find(|at| at.is_dir())
}

/// A packaged build sees its container over the old folder as one; the installer sees both.
#[must_use]
pub fn sources_of(old: &Path, store: Option<&Path>, packaged: bool) -> Vec<Source> {
    if packaged {
        return vec![Source {
            flavor: Flavor::Store,
            layers: vec![old.to_path_buf()],
        }];
    }
    let local = Source {
        flavor: Flavor::Local,
        layers: vec![old.to_path_buf()],
    };
    let store = store.map(|store| Source {
        flavor: Flavor::Store,
        layers: vec![store.to_path_buf(), old.to_path_buf()],
    });
    std::iter::once(local).chain(store).collect()
}

pub fn settle(
    new: &Path,
    sources: &[Source],
    own: Flavor,
    at: SystemTime,
    say: &dyn Fn(&str),
) -> Settled {
    let settled = if settled_in(new) {
        Settled::AlreadyThere
    } else {
        moved_in(new, sources, own, at)
    };
    if settled == Settled::AlreadyThere {
        let closing = guarded(&new.join(LEDGER), || {
            closed(new, sources, own, at, say);
            Ok(())
        });
        if let Err(why) = closing {
            say(&format!("the copies left behind were not looked at: {why}"));
        }
    }
    settled
}

fn moved_in(new: &Path, sources: &[Source], own: Flavor, at: SystemTime) -> Settled {
    let (Some(parent), Some(leaf)) = (new.parent(), new.file_name()) else {
        return Settled::Failed("the shared folder has no parent".to_owned());
    };
    let leaf = leaf.to_string_lossy();
    parts_swept(parent, &leaf);
    let part = parent.join(format!("{leaf}.part-{}", std::process::id()));
    let _ = fs::remove_dir_all(&part);
    let bare = parent.join(format!("{leaf}.part-bare-{}", std::process::id()));
    let set_aside = new.is_dir();
    if set_aside && let Err(why) = fs::rename(new, &bare) {
        return if settled_in(new) {
            Settled::AlreadyThere
        } else {
            Settled::Failed(why.to_string())
        };
    }
    let holders: Vec<&Source> = sources.iter().filter(|one| one.holds()).collect();
    let settled = match gathered(&part, &holders, own, at).and_then(|()| landed(&part, new)) {
        Ok(()) if holders.is_empty() => Settled::Fresh,
        Ok(()) => Settled::Moved,
        Err(why) => {
            let _ = fs::remove_dir_all(&part);
            if new.is_dir() {
                Settled::AlreadyThere
            } else {
                Settled::Failed(why.to_string())
            }
        }
    };
    if set_aside {
        brought_back(&bare, new);
    }
    settled
}

fn brought_back(bare: &Path, new: &Path) {
    if new.is_dir() {
        let _ = missing_copied(bare, new);
        let _ = fs::remove_dir_all(bare);
    } else {
        let _ = fs::rename(bare, new);
    }
}

fn gathered(part: &Path, holders: &[&Source], own: Flavor, at: SystemTime) -> std::io::Result<()> {
    fs::create_dir_all(part)?;
    let winner = holders
        .iter()
        .max_by_key(|one| (last_used(one), one.flavor == own))
        .copied();
    if let Some(winner) = winner {
        for name in SETTINGS.iter().chain(&WITH_THEM).chain(&CARRIED) {
            if let Some(from) = winner.file(name) {
                fs::copy(from, part.join(name))?;
            }
        }
        for layer in &winner.layers {
            missing_copied(&layer.join(ICONS), &part.join(ICONS))?;
        }
        for loser in holders.iter().filter(|one| one.flavor != winner.flavor) {
            kept_aside(loser, part, loser.flavor.name(), at)?;
        }
    }
    let ledger = Ledger {
        moved_at: millis(at),
        open: vec![own.other()],
        kept: BTreeMap::new(),
    };
    written(&part.join(LEDGER), &ledger)
}

fn closed(new: &Path, sources: &[Source], own: Flavor, at: SystemTime, say: &dyn Fn(&str)) {
    let Some(mut ledger) = fs::read(new.join(LEDGER))
        .ok()
        .and_then(|raw| serde_json::from_slice::<Ledger>(&raw).ok())
    else {
        return;
    };
    let mut touched = false;
    let open = ledger.open.clone();
    for source in sources.iter().filter(|one| open.contains(&one.flavor)) {
        let changed = source
            .own()
            .and_then(newest_setting)
            .filter(|&since| since > ledger.moved_at);
        if source.flavor == own {
            if changed.is_none() || taken_last_used(new, source, at, say) {
                ledger.open.retain(|one| *one != own);
                touched = true;
            }
        } else if let Some(since) = changed
            && ledger.kept.get(&source.flavor) < Some(&since)
        {
            match kept_aside(source, new, source.flavor.name(), at) {
                Ok(dir) => {
                    say(&format!(
                        "the {} copy changed after the move; kept in {}",
                        source.flavor.name(),
                        dir.display()
                    ));
                    ledger.kept.insert(source.flavor, since);
                    touched = true;
                }
                Err(why) => say(&format!("a changed copy could not be kept: {why}")),
            }
        }
    }
    if touched && let Err(why) = written(&new.join(LEDGER), &ledger) {
        say(&format!("what was looked at could not be noted: {why}"));
    }
}

fn taken_last_used(new: &Path, source: &Source, at: SystemTime, say: &dyn Fn(&str)) -> bool {
    let home = Source {
        flavor: source.flavor.other(),
        layers: vec![new.to_path_buf()],
    };
    let source_wins = last_used(source) > last_used(&home);
    let (aside, label) = if source_wins {
        (&home, "shared")
    } else {
        (source, source.flavor.name())
    };
    let kept = match kept_aside(aside, new, label, at) {
        Ok(dir) => dir,
        Err(why) => {
            say(&format!(
                "the {label} copy could not be kept, so nothing was replaced: {why}"
            ));
            return false;
        }
    };
    if !source_wins {
        say(&format!(
            "the {} copy changed after the move but was not the last used; kept in {}",
            source.flavor.name(),
            kept.display()
        ));
        return true;
    }
    let mut whole = true;
    let (last, rest): (Vec<&str>, Vec<&str>) = SETTINGS
        .iter()
        .chain(&WITH_THEM)
        .partition(|name| **name == PICKED);
    for name in rest.into_iter().chain(last) {
        if !whole && name == PICKED {
            break;
        }
        if let Err(why) = replaced(new, name, source.file(name).as_deref()) {
            say(&format!("{name} was not brought over: {why}"));
            whole = false;
        }
    }
    say(&format!(
        "the {} copy was used last and is in use now; the one before is in {}",
        source.flavor.name(),
        kept.display()
    ));
    whole
}

fn replaced(new: &Path, name: &str, from: Option<&Path>) -> Result<(), crate::StoreError> {
    let target = new.join(name);
    let put = || {
        let Some(from) = from else {
            return match fs::remove_file(&target) {
                Err(why) if why.kind() != std::io::ErrorKind::NotFound => Err(why),
                _ => Ok(()),
            };
        };
        let staging = target.with_extension(format!("{}.tmp", std::process::id()));
        let done = fs::copy(from, &staging).and_then(|_| renamed_with_patience(&staging, &target));
        if done.is_err() {
            let _ = fs::remove_file(&staging);
        }
        done
    };
    let fail = |source| crate::StoreError::Write {
        path: target.clone(),
        source,
    };
    if GUARDED.contains(&name) {
        guarded(&target, || put().map_err(fail))
    } else {
        put().map_err(fail)
    }
}

fn last_used(source: &Source) -> u64 {
    source
        .file(PICKED)
        .and_then(|at| fs::read_to_string(at).ok())
        .and_then(|said| said.trim().parse::<u64>().ok())
        .map(|seconds| seconds.saturating_mul(1000))
        .or_else(|| {
            SETTINGS
                .iter()
                .filter_map(|name| source.file(name))
                .filter_map(|at| modified(&at))
                .max()
        })
        .unwrap_or(0)
}

fn newest_setting(dir: &Path) -> Option<u64> {
    SETTINGS
        .iter()
        .filter_map(|name| modified(&dir.join(name)))
        .max()
}

fn modified(at: &Path) -> Option<u64> {
    Some(millis(fs::metadata(at).ok()?.modified().ok()?))
}

fn millis(at: SystemTime) -> u64 {
    at.duration_since(UNIX_EPOCH).map_or(0, |since| {
        u64::try_from(since.as_millis()).unwrap_or(u64::MAX)
    })
}

fn kept_aside(
    source: &Source,
    home: &Path,
    label: &str,
    at: SystemTime,
) -> std::io::Result<PathBuf> {
    let earlier = home.join(EARLIER);
    let stem = format!("{}-{label}", day_of(at));
    let dir = (1..1000)
        .map(|nth| match nth {
            1 => earlier.join(&stem),
            _ => earlier.join(format!("{stem}-{nth}")),
        })
        .find(|dir| !dir.exists())
        .ok_or_else(|| std::io::Error::other("no free name to keep a copy under"))?;
    fs::create_dir_all(&dir)?;
    for name in SETTINGS.iter().chain(&WITH_THEM) {
        if let Some(from) = source.file(name) {
            fs::copy(from, dir.join(name))?;
        }
    }
    Ok(dir)
}

fn day_of(at: SystemTime) -> String {
    let days = i64::try_from(millis(at) / 86_400_000).unwrap_or(0);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

fn written(at: &Path, ledger: &Ledger) -> std::io::Result<()> {
    let said = serde_json::to_string(ledger).map_err(std::io::Error::other)?;
    let staging = at.with_extension(format!("{}.tmp", std::process::id()));
    let done = written_through(&staging, &said).and_then(|()| renamed_with_patience(&staging, at));
    if done.is_err() {
        let _ = fs::remove_file(&staging);
    }
    done
}

pub fn fence_all(new: &Path, fences: &[PathBuf], say: &dyn Fn(&str)) {
    let Some(said) = new.to_str() else {
        return;
    };
    for dir in fences.iter().filter(|dir| dir.is_dir()) {
        if let Err(why) = fence(dir, said) {
            say(&format!(
                "{} could not be told where the data lives now: {why}",
                dir.display()
            ));
        }
    }
}

fn fence(dir: &Path, said: &str) -> std::io::Result<()> {
    let pointer = dir.join(POINTER);
    if fs::read_to_string(&pointer).map_or(true, |was| was.trim() != said) {
        fs::write(&pointer, said)?;
    }
    let note = dir.join(MOVED);
    if !note.exists() {
        fs::write(
            note,
            format!(
                "{} keeps its settings in {said} now.\r\nWhat is left here is a copy from before, left as it was.\r\n",
                crate::APP_NAME
            ),
        )?;
    }
    Ok(())
}

fn missing_copied(from: &Path, into: &Path) -> std::io::Result<()> {
    let Ok(entries) = fs::read_dir(from) else {
        return Ok(());
    };
    fs::create_dir_all(into)?;
    for entry in entries.filter_map(Result::ok) {
        let kind = entry.file_type()?;
        let landing = into.join(entry.file_name());
        if kind.is_dir() {
            missing_copied(&entry.path(), &landing)?;
        } else if kind.is_file() && !landing.exists() {
            fs::copy(entry.path(), &landing)?;
        }
    }
    Ok(())
}

fn parts_swept(parent: &Path, leaf: &str) {
    let prefix = format!("{leaf}.part-");
    let mine = format!("{prefix}{}", std::process::id());
    let Ok(entries) = fs::read_dir(parent) else {
        return;
    };
    for entry in entries.filter_map(Result::ok) {
        let name = entry.file_name().to_string_lossy().into_owned();
        let stale = fs::metadata(entry.path())
            .and_then(|meta| meta.modified())
            .ok()
            .and_then(|when| when.elapsed().ok())
            .is_some_and(|since| since >= LEFT_BEHIND);
        if name.starts_with(&prefix) && name != mine && stale {
            let _ = fs::remove_dir_all(entry.path());
        }
    }
}

fn landed(part: &Path, new: &Path) -> std::io::Result<()> {
    let mut last = None;
    for _ in 0..LANDING_TRIES {
        if new.exists() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::AlreadyExists,
                "another start made it first",
            ));
        }
        match fs::rename(part, new) {
            Ok(()) => return Ok(()),
            Err(why) => last = Some(why),
        }
        std::thread::sleep(LANDING_PAUSE);
    }
    Err(last.unwrap_or_else(|| std::io::Error::other("the rename never ran")))
}

/// What a reset promises gone: the copies of rules and browsers set aside, and the pictures. The
/// folders a build moved out of still hold the rules themselves.
pub fn forget_what_was_set_aside(home: &Path, former: &[PathBuf]) -> std::io::Result<()> {
    for dir in std::iter::once(home).chain(former.iter().map(PathBuf::as_path)) {
        for name in OLD_RULES_AND_BROWSERS {
            gone(fs::remove_file(dir.join(name)))?;
        }
        gone(fs::remove_dir_all(dir.join(EARLIER)))?;
        // A picture being read right now is only a cache, and no reason to call the reset failed.
        let _ = fs::remove_dir_all(dir.join(ICONS));
    }
    for dir in former.iter().filter(|dir| *dir != home) {
        for name in ["rules.json", "browsers.json", crate::APPS_SEEN] {
            gone(fs::remove_file(dir.join(name)))?;
        }
    }
    Ok(())
}

fn gone(removed: std::io::Result<()>) -> std::io::Result<()> {
    match removed {
        Err(why) if why.kind() != std::io::ErrorKind::NotFound => Err(why),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Store;
    use crate::rule::{Rule, Scope, Target};
    use std::cell::{Cell, RefCell};

    struct Scratch(PathBuf);

    impl Scratch {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("lu-home-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).expect("a place to work");
            Self(dir)
        }

        fn at(&self, name: &str) -> PathBuf {
            self.0.join(name)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn put(dir: &Path, name: &str, body: &str) {
        let at = dir.join(name);
        fs::create_dir_all(at.parent().expect("a parent")).expect("a folder");
        fs::write(at, body).expect("written");
    }

    fn read(dir: &Path, name: &str) -> String {
        fs::read_to_string(dir.join(name)).expect("a file to read")
    }

    fn stamp(at: &Path, when: SystemTime) {
        fs::OpenOptions::new()
            .write(true)
            .open(at)
            .expect("opened to set its time")
            .set_modified(when)
            .expect("time set");
    }

    fn ahead(seconds: u64) -> SystemTime {
        SystemTime::now() + Duration::from_secs(seconds)
    }

    fn behind(seconds: u64) -> SystemTime {
        SystemTime::now() - Duration::from_secs(seconds)
    }

    fn silent(_: &str) {}

    fn ledger_of(new: &Path) -> Ledger {
        serde_json::from_slice(&fs::read(new.join(LEDGER)).expect("a ledger"))
            .expect("a readable ledger")
    }

    fn earlier_names(new: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(new.join(EARLIER))
            .map(|entries| {
                entries
                    .flatten()
                    .map(|one| one.file_name().to_string_lossy().into_owned())
                    .collect()
            })
            .unwrap_or_default();
        names.sort();
        names
    }

    fn parts_in(parent: &Path) -> Vec<String> {
        fs::read_dir(parent)
            .expect("a folder")
            .flatten()
            .map(|one| one.file_name().to_string_lossy().into_owned())
            .filter(|name| name.contains(".part-"))
            .collect()
    }

    fn local_only(old: &Path) -> Vec<Source> {
        sources_of(old, None, false)
    }

    fn store_only(store: &Path, old: &Path) -> Vec<Source> {
        vec![Source {
            flavor: Flavor::Store,
            layers: vec![store.to_path_buf(), old.to_path_buf()],
        }]
    }

    fn the_two(root: &Scratch) -> (PathBuf, PathBuf, PathBuf) {
        (root.at(HOME), root.at("old"), root.at("store"))
    }

    fn moved_as_local(root: &Scratch, at: SystemTime) -> (PathBuf, PathBuf, PathBuf) {
        let (new, old, store) = the_two(root);
        put(&old, "rules.json", "SHARED");
        put(&old, "picked", "1000");
        fs::create_dir_all(&store).expect("a store folder");
        let settled = settle(&new, &local_only(&old), Flavor::Local, at, &silent);
        assert_eq!(settled, Settled::Moved);
        assert_eq!(ledger_of(&new).open, vec![Flavor::Store]);
        (new, old, store)
    }

    fn changed_store(store: &Path, picked: &str, when: SystemTime) {
        put(store, "rules.json", "STORE");
        put(store, "picked", picked);
        stamp(&store.join("rules.json"), when);
    }

    #[test]
    fn a_shared_folder_that_exists_is_the_usual_one() {
        let root = Scratch::new("usual-new");
        let (new, old, _) = the_two(&root);
        put(&new, "rules.json", "{}");
        put(&old, "rules.json", "{}");

        assert_eq!(usual_of(&new, &old, || None), new);
    }

    #[test]
    fn an_old_folder_with_settings_is_the_usual_one_until_the_shared_one_exists() {
        let root = Scratch::new("usual-old");
        let (new, old, _) = the_two(&root);
        put(&old, "preferences.json", "{}");
        let asked = Cell::new(false);

        let usual = usual_of(&new, &old, || {
            asked.set(true);
            None
        });

        assert_eq!(usual, old);
        assert!(
            !asked.get(),
            "the store is not looked at when the old holds"
        );
    }

    #[test]
    fn a_legacy_theme_file_alone_makes_the_old_folder_hold() {
        let root = Scratch::new("usual-theme");
        let (new, old, _) = the_two(&root);
        put(&old, "theme", "dark");

        assert!(holds_ours(&old));
        assert_eq!(usual_of(&new, &old, || None), old);
    }

    #[test]
    fn only_the_store_folder_holding_settings_still_points_at_the_old_one() {
        let root = Scratch::new("usual-store");
        let (new, old, store) = the_two(&root);
        put(&store, "rules.json", "{}");

        assert_eq!(usual_of(&new, &old, || Some(store.clone())), old);
    }

    #[test]
    fn nothing_anywhere_points_at_the_new_folder() {
        let root = Scratch::new("usual-nothing");
        let (new, old, store) = the_two(&root);

        assert_eq!(usual_of(&new, &old, || None), new);
        assert_eq!(usual_of(&new, &old, || Some(store.clone())), new);
    }

    #[test]
    fn a_folder_with_only_what_is_not_a_setting_does_not_hold() {
        let root = Scratch::new("holds-not");
        let (new, old, _) = the_two(&root);
        put(&old, "picked", "1");
        put(&old, crate::JOURNAL, "x");
        put(&old, "icons/a.png", "x");

        assert!(!holds_ours(&old));
        assert!(!holds_ours(&root.at("missing")));
        assert_eq!(usual_of(&new, &old, || None), new);
    }

    #[test]
    fn the_store_folder_is_found_by_its_exact_family() {
        let root = Scratch::new("store-exact");
        let inside = root
            .at("Packages")
            .join(STORE_FAMILY)
            .join("LocalCache")
            .join("Local")
            .join("LinkUnbound");
        fs::create_dir_all(&inside).expect("package");

        assert_eq!(store_dir_in(&root.0), Some(inside));
    }

    #[test]
    fn the_exact_family_wins_over_another_publisher_suffix() {
        let root = Scratch::new("store-both");
        let tail = Path::new("LocalCache").join("Local").join("LinkUnbound");
        let exact = root.at("Packages").join(STORE_FAMILY).join(&tail);
        let other = root
            .at("Packages")
            .join("rgdevment.LinkUnbound-BrowserPicker_abc123")
            .join(&tail);
        fs::create_dir_all(&exact).expect("exact");
        fs::create_dir_all(&other).expect("other");

        assert_eq!(store_dir_in(&root.0), Some(exact));
    }

    #[test]
    fn a_test_signed_package_is_found_by_prefix_whatever_the_case() {
        let root = Scratch::new("store-prefix");
        let package = root
            .at("Packages")
            .join("RGDevment.LINKUNBOUND-browserpicker_abc123");
        let inside = package.join("LocalCache").join("Local").join("LinkUnbound");
        fs::create_dir_all(&inside).expect("package");
        fs::create_dir_all(root.at("Packages").join("Contoso.Other_xyz")).expect("another");

        assert_eq!(store_dir_in(&root.0), Some(inside));
    }

    #[test]
    fn a_package_without_the_data_folder_is_none_and_skipped_for_the_next_one() {
        let root = Scratch::new("store-skip");
        let empty = root
            .at("Packages")
            .join("rgdevment.LinkUnbound-BrowserPicker_aaa");
        fs::create_dir_all(empty.join("LocalState")).expect("empty package");
        assert_eq!(store_dir_in(&root.0), None);

        let inside = root
            .at("Packages")
            .join("rgdevment.LinkUnbound-BrowserPicker_zzz")
            .join("LocalCache")
            .join("Local")
            .join("LinkUnbound");
        fs::create_dir_all(&inside).expect("second package");
        assert_eq!(store_dir_in(&root.0), Some(inside));
    }

    #[test]
    fn no_packages_folder_means_no_store_folder() {
        let root = Scratch::new("store-none");

        assert_eq!(store_dir_in(&root.0), None);
    }

    #[test]
    fn a_packaged_build_has_one_store_source_made_of_the_old_folder() {
        let old = Path::new("old");
        let store = Path::new("store");

        let sources = sources_of(old, Some(store), true);

        assert_eq!(
            sources,
            vec![Source {
                flavor: Flavor::Store,
                layers: vec![old.to_path_buf()],
            }]
        );
    }

    #[test]
    fn an_unpackaged_build_with_a_store_folder_sees_both_flavors() {
        let old = Path::new("old");
        let store = Path::new("store");

        let sources = sources_of(old, Some(store), false);

        assert_eq!(
            sources,
            vec![
                Source {
                    flavor: Flavor::Local,
                    layers: vec![old.to_path_buf()],
                },
                Source {
                    flavor: Flavor::Store,
                    layers: vec![store.to_path_buf(), old.to_path_buf()],
                },
            ]
        );
    }

    #[test]
    fn an_unpackaged_build_without_a_store_folder_sees_only_the_local_one() {
        let sources = sources_of(Path::new("old"), None, false);

        assert_eq!(sources.len(), 1);
        assert_eq!(sources[0].flavor, Flavor::Local);
        assert_eq!(Flavor::of(true), Flavor::Store);
        assert_eq!(Flavor::of(false), Flavor::Local);
    }

    #[test]
    fn nothing_anywhere_settles_as_fresh_with_a_ledger_and_no_part_folder() {
        let root = Scratch::new("fresh");
        let (new, old, _) = the_two(&root);

        let settled = settle(
            &new,
            &local_only(&old),
            Flavor::Local,
            SystemTime::now(),
            &silent,
        );

        assert_eq!(settled, Settled::Fresh);
        assert!(new.is_dir());
        assert!(new.join(LEDGER).is_file());
        assert_eq!(ledger_of(&new).open, vec![Flavor::Store]);
        assert_eq!(parts_in(&root.0), Vec::<String>::new());
    }

    #[test]
    fn the_ledger_lists_the_local_build_as_open_when_the_store_one_moved() {
        let root = Scratch::new("ledger-store");
        let (new, old, _) = the_two(&root);
        put(&old, "rules.json", "{}");

        let sources = sources_of(&old, None, true);
        let settled = settle(&new, &sources, Flavor::Store, SystemTime::now(), &silent);

        assert_eq!(settled, Settled::Moved);
        assert_eq!(ledger_of(&new).open, vec![Flavor::Local]);
    }

    #[test]
    fn a_local_only_copy_is_moved_whole_and_the_old_folder_is_left_alone() {
        let root = Scratch::new("moved");
        let (new, old, _) = the_two(&root);
        let names: Vec<&str> = SETTINGS
            .iter()
            .chain(&WITH_THEM)
            .chain(&CARRIED)
            .copied()
            .collect();
        for name in &names {
            put(&old, name, name);
        }
        put(&old, "icons/a.png", "A");
        put(&old, "icons/apps/x.png", "X");

        let settled = settle(
            &new,
            &local_only(&old),
            Flavor::Local,
            SystemTime::now(),
            &silent,
        );

        assert_eq!(settled, Settled::Moved);
        for name in &names {
            assert_eq!(&read(&new, name), name, "{name} is copied");
            assert_eq!(&read(&old, name), name, "{name} is still in the old folder");
        }
        assert_eq!(read(&new, "icons/a.png"), "A");
        assert_eq!(read(&new, "icons/apps/x.png"), "X");
        assert_eq!(read(&old, "icons/apps/x.png"), "X");
        assert!(!new.join(EARLIER).exists());
        assert_eq!(parts_in(&root.0), Vec::<String>::new());
    }

    #[test]
    fn what_is_not_a_setting_is_not_carried() {
        let root = Scratch::new("not-carried");
        let (new, old, _) = the_two(&root);
        put(&old, "rules.json", "{}");
        put(&old, "something-else.txt", "x");

        settle(
            &new,
            &local_only(&old),
            Flavor::Local,
            SystemTime::now(),
            &silent,
        );

        assert!(!new.join("something-else.txt").exists());
    }

    #[test]
    fn two_copies_with_data_keep_the_one_picked_last_whole_when_it_is_the_store_one() {
        let root = Scratch::new("both-store-wins");
        let (new, old, store) = the_two(&root);
        put(&old, "rules.json", "OLD");
        put(&old, "theme", "light");
        put(&old, "picked", "100");
        put(&store, "rules.json", "STORE");
        put(&store, "picked", "200");
        let at = SystemTime::now();
        let sources = sources_of(&old, Some(&store), false);

        let settled = settle(&new, &sources, Flavor::Local, at, &silent);

        assert_eq!(settled, Settled::Moved);
        assert_eq!(read(&new, "rules.json"), "STORE");
        assert_eq!(read(&new, "picked"), "200");
        assert_eq!(read(&new, "theme"), "light", "falls back to the old layer");
        let kept = new.join(EARLIER).join(format!("{}-local", day_of(at)));
        assert_eq!(read(&kept, "rules.json"), "OLD");
        assert_eq!(read(&kept, "picked"), "100");
        assert_eq!(earlier_names(&new).len(), 1);
    }

    #[test]
    fn two_copies_with_data_keep_the_one_picked_last_whole_when_it_is_the_local_one() {
        let root = Scratch::new("both-local-wins");
        let (new, old, store) = the_two(&root);
        put(&old, "rules.json", "OLD");
        put(&old, "theme", "light");
        put(&old, "picked", "300");
        put(&store, "rules.json", "STORE");
        put(&store, "picked", "50");
        let at = SystemTime::now();
        let sources = sources_of(&old, Some(&store), false);

        let settled = settle(&new, &sources, Flavor::Store, at, &silent);

        assert_eq!(settled, Settled::Moved);
        assert_eq!(read(&new, "rules.json"), "OLD");
        assert_eq!(read(&new, "picked"), "300");
        let kept = new.join(EARLIER).join(format!("{}-store", day_of(at)));
        assert_eq!(read(&kept, "rules.json"), "STORE");
        assert_eq!(read(&kept, "picked"), "50");
        assert_eq!(read(&kept, "theme"), "light", "read through its layers");
    }

    #[test]
    fn a_tie_on_picked_prefers_the_own_flavor() {
        for (own, winner, loser) in [
            (Flavor::Local, "OLD", "-store"),
            (Flavor::Store, "STORE", "-local"),
        ] {
            let root = Scratch::new(&format!("tie-{}", own.name()));
            let (new, old, store) = the_two(&root);
            put(&old, "rules.json", "OLD");
            put(&old, "picked", "100");
            put(&store, "rules.json", "STORE");
            put(&store, "picked", "100");
            let at = SystemTime::now();

            settle(
                &new,
                &sources_of(&old, Some(&store), false),
                own,
                at,
                &silent,
            );

            assert_eq!(read(&new, "rules.json"), winner);
            assert_eq!(earlier_names(&new), vec![format!("{}{loser}", day_of(at))]);
        }
    }

    #[test]
    fn without_picked_the_newest_settings_file_decides_for_the_store_copy() {
        let root = Scratch::new("mtime-store");
        let (new, old, store) = the_two(&root);
        put(&old, "rules.json", "OLD");
        put(&store, "rules.json", "STORE");
        stamp(&old.join("rules.json"), behind(7200));
        stamp(&store.join("rules.json"), behind(60));
        let sources = sources_of(&old, Some(&store), false);

        settle(&new, &sources, Flavor::Local, SystemTime::now(), &silent);

        assert_eq!(read(&new, "rules.json"), "STORE");
    }

    #[test]
    fn without_picked_the_newest_settings_file_decides_for_the_local_copy() {
        let root = Scratch::new("mtime-local");
        let (new, old, store) = the_two(&root);
        put(&old, "rules.json", "OLD");
        put(&store, "rules.json", "STORE");
        stamp(&old.join("rules.json"), behind(60));
        stamp(&store.join("rules.json"), behind(7200));
        let sources = sources_of(&old, Some(&store), false);

        settle(&new, &sources, Flavor::Store, SystemTime::now(), &silent);

        assert_eq!(read(&new, "rules.json"), "OLD");
    }

    #[test]
    fn a_new_folder_that_cannot_be_made_fails_and_leaves_nothing_behind() {
        let root = Scratch::new("failed");
        let (_, old, _) = the_two(&root);
        put(&old, "rules.json", "{}");
        put(&root.0, "blocker", "a file where a folder should be");
        let new = root.at("blocker").join(HOME);

        let settled = settle(
            &new,
            &local_only(&old),
            Flavor::Local,
            SystemTime::now(),
            &silent,
        );

        assert!(matches!(settled, Settled::Failed(_)), "{settled:?}");
        assert!(!new.exists());
        assert!(root.at("blocker").is_file());
        assert_eq!(parts_in(&root.0), Vec::<String>::new());
    }

    #[test]
    fn a_recent_part_folder_of_another_process_and_unrelated_ones_are_left_alone() {
        let root = Scratch::new("sweep");
        let (new, _, _) = the_two(&root);
        let recent = root.at(".tabear.part-4000000002");
        let unrelated = root.at("other.part-4000000003");
        for dir in [&recent, &unrelated] {
            put(dir, "rules.json", "{}");
        }

        let settled = settle(&new, &[], Flavor::Local, SystemTime::now(), &silent);

        assert_eq!(settled, Settled::Fresh);
        assert!(recent.exists(), "a recent one may be a start in progress");
        assert!(
            unrelated.exists(),
            "only part folders of this one are swept"
        );
    }

    #[test]
    fn a_swap_cut_short_leaves_picked_and_the_ledger_so_the_next_start_finishes_it() {
        let root = Scratch::new("closing-cut-short");
        let base = ahead(3600);
        let (new, old, store) = moved_as_local(&root, base);
        changed_store(&store, "2000", base + Duration::from_secs(3600));
        let blocker = new.join("browsers.json");
        put(&blocker, "inside", "held");
        let at = base + Duration::from_secs(7200);

        settle(&new, &store_only(&store, &old), Flavor::Store, at, &silent);

        assert_eq!(
            read(&new, "picked"),
            "1000",
            "the swap is not marked as done"
        );
        assert_eq!(ledger_of(&new).open, vec![Flavor::Store]);

        fs::remove_dir_all(&blocker).expect("the blocker goes");
        settle(&new, &store_only(&store, &old), Flavor::Store, at, &silent);

        assert_eq!(read(&new, "rules.json"), "STORE");
        assert_eq!(read(&new, "picked"), "2000");
        assert!(ledger_of(&new).open.is_empty());
    }

    #[test]
    fn closing_the_store_build_used_last_takes_its_set_and_keeps_the_shared_one() {
        let root = Scratch::new("closing-store-wins");
        let base = ahead(3600);
        let (new, old, store) = moved_as_local(&root, base);
        changed_store(&store, "2000", base + Duration::from_secs(3600));
        let at = base + Duration::from_secs(7200);

        let settled = settle(&new, &store_only(&store, &old), Flavor::Store, at, &silent);

        assert_eq!(settled, Settled::AlreadyThere);
        let kept = new.join(EARLIER).join(format!("{}-shared", day_of(at)));
        assert_eq!(read(&kept, "rules.json"), "SHARED");
        assert_eq!(read(&kept, "picked"), "1000");
        assert_eq!(read(&new, "rules.json"), "STORE");
        assert_eq!(read(&new, "picked"), "2000");
        assert!(ledger_of(&new).open.is_empty());
        assert_eq!(earlier_names(&new).len(), 1);

        let third = settle(&new, &store_only(&store, &old), Flavor::Store, at, &silent);

        assert_eq!(third, Settled::AlreadyThere);
        assert_eq!(earlier_names(&new).len(), 1, "no new copy");
        assert_eq!(read(&new, "rules.json"), "STORE");
        assert_eq!(read(&new, "picked"), "2000");
        assert!(ledger_of(&new).open.is_empty());
    }

    #[test]
    fn closing_when_the_shared_folder_was_used_later_keeps_the_store_set_aside() {
        let root = Scratch::new("closing-shared-wins");
        let base = ahead(3600);
        let (new, old, store) = moved_as_local(&root, base);
        changed_store(&store, "500", base + Duration::from_secs(3600));
        let at = base + Duration::from_secs(7200);

        settle(&new, &store_only(&store, &old), Flavor::Store, at, &silent);

        let kept = new.join(EARLIER).join(format!("{}-store", day_of(at)));
        assert_eq!(read(&kept, "rules.json"), "STORE");
        assert_eq!(read(&kept, "picked"), "500");
        assert_eq!(read(&new, "rules.json"), "SHARED");
        assert_eq!(read(&new, "picked"), "1000");
        assert!(ledger_of(&new).open.is_empty());
        assert_eq!(earlier_names(&new).len(), 1);
    }

    #[test]
    fn closing_a_source_that_did_not_change_makes_no_copy_and_leaves_the_ledger() {
        let root = Scratch::new("closing-unchanged");
        let (new, old, store) = the_two(&root);
        put(&old, "rules.json", "SHARED");
        put(&store, "rules.json", "STORE");
        let base = ahead(3600);
        settle(&new, &local_only(&old), Flavor::Local, base, &silent);
        assert_eq!(ledger_of(&new).open, vec![Flavor::Store]);

        let later = base + Duration::from_secs(60);
        let settled = settle(
            &new,
            &store_only(&store, &old),
            Flavor::Store,
            later,
            &silent,
        );

        assert_eq!(settled, Settled::AlreadyThere);
        assert!(!new.join(EARLIER).exists());
        assert_eq!(read(&new, "rules.json"), "SHARED");
        assert!(ledger_of(&new).open.is_empty());
    }

    #[test]
    fn a_build_that_is_not_the_owner_keeps_the_other_changed_copy_once() {
        let root = Scratch::new("not-owner");
        let base = ahead(3600);
        let (new, old, store) = moved_as_local(&root, base);
        changed_store(&store, "2000", base + Duration::from_secs(3600));
        let sources = sources_of(&old, Some(&store), false);
        let at = base + Duration::from_secs(7200);

        settle(&new, &sources, Flavor::Local, at, &silent);

        let first = earlier_names(&new);
        assert_eq!(first, vec![format!("{}-store", day_of(at))]);
        assert_eq!(read(&new, "rules.json"), "SHARED", "not replaced");
        assert_eq!(ledger_of(&new).open, vec![Flavor::Store], "it stays open");

        settle(&new, &sources, Flavor::Local, at, &silent);

        assert_eq!(earlier_names(&new), first, "no change since, no other copy");

        stamp(&store.join("rules.json"), base + Duration::from_secs(5400));
        settle(&new, &sources, Flavor::Local, at, &silent);

        assert_eq!(earlier_names(&new).len(), 2, "a later change is kept again");
    }

    #[test]
    fn fence_all_writes_the_pointer_and_the_note_and_skips_what_is_not_there() {
        let root = Scratch::new("fence");
        let new = root.at(HOME);
        let said = new.to_str().expect("a path").to_owned();
        let fresh = root.at("fresh");
        let elsewhere = root.at("elsewhere");
        let right = root.at("right");
        let noted = root.at("noted");
        let missing = root.at("missing");
        for dir in [&fresh, &elsewhere, &right, &noted] {
            fs::create_dir_all(dir).expect("a folder");
        }
        put(&elsewhere, POINTER, "somewhere-else");
        put(&right, POINTER, &format!("{said}\n"));
        put(&noted, MOVED, "my own words");
        let heard = RefCell::new(Vec::new());
        let say = |what: &str| heard.borrow_mut().push(what.to_owned());
        let fences = vec![
            fresh.clone(),
            elsewhere.clone(),
            right.clone(),
            noted.clone(),
            missing.clone(),
        ];

        fence_all(&new, &fences, &say);

        assert_eq!(read(&fresh, POINTER), said);
        assert!(read(&fresh, MOVED).contains(&said));
        assert_eq!(read(&elsewhere, POINTER), said);
        assert_eq!(read(&right, POINTER), format!("{said}\n"));
        assert_eq!(read(&noted, MOVED), "my own words");
        assert_eq!(read(&noted, POINTER), said);
        assert!(!missing.exists());
        assert!(heard.borrow().is_empty());
    }

    fn bare_home(new: &Path) {
        put(new, "icons/a.png", "ICON");
        put(new, "errors.log", "LOG");
    }

    #[test]
    fn a_bare_shared_folder_is_not_the_usual_one_while_the_old_holds() {
        let root = Scratch::new("usual-bare-old");
        let (new, old, _) = the_two(&root);
        bare_home(&new);
        put(&old, "rules.json", "{}");

        assert_eq!(usual_of(&new, &old, || None), old);
    }

    #[test]
    fn a_bare_shared_folder_is_the_usual_one_when_nothing_is_anywhere() {
        let root = Scratch::new("usual-bare-nothing");
        let (new, old, _) = the_two(&root);
        bare_home(&new);

        assert_eq!(usual_of(&new, &old, || None), new);
    }

    #[test]
    fn a_bare_shared_folder_is_moved_into_and_gets_back_what_it_had() {
        let root = Scratch::new("bare-moved");
        let (new, old, _) = the_two(&root);
        bare_home(&new);
        put(&old, "rules.json", "OLD");

        let settled = settle(
            &new,
            &local_only(&old),
            Flavor::Local,
            SystemTime::now(),
            &silent,
        );

        assert_eq!(settled, Settled::Moved);
        assert_eq!(read(&new, "rules.json"), "OLD");
        assert_eq!(read(&new, "icons/a.png"), "ICON");
        assert_eq!(read(&new, "errors.log"), "LOG");
        assert!(new.join(LEDGER).is_file());
        assert_eq!(parts_in(&root.0), Vec::<String>::new());
    }

    #[test]
    fn a_bare_shared_folder_with_nothing_to_migrate_settles_as_fresh_and_keeps_its_icons() {
        let root = Scratch::new("bare-fresh");
        let (new, old, _) = the_two(&root);
        bare_home(&new);

        let settled = settle(
            &new,
            &local_only(&old),
            Flavor::Local,
            SystemTime::now(),
            &silent,
        );

        assert_eq!(settled, Settled::Fresh);
        assert_eq!(read(&new, "icons/a.png"), "ICON");
        assert!(new.join(LEDGER).is_file());
        assert_eq!(parts_in(&root.0), Vec::<String>::new());
    }

    #[test]
    fn a_shared_folder_with_settings_and_no_ledger_counts_as_settled_and_is_untouched() {
        let root = Scratch::new("settled-no-ledger");
        let (new, old, _) = the_two(&root);
        put(&new, "rules.json", "NEW");
        put(&old, "rules.json", "OLD");

        let settled = settle(
            &new,
            &local_only(&old),
            Flavor::Local,
            SystemTime::now(),
            &silent,
        );

        assert_eq!(settled, Settled::AlreadyThere);
        assert_eq!(read(&new, "rules.json"), "NEW");
        assert!(!new.join(LEDGER).exists());
        assert!(!new.join(EARLIER).exists());
        assert_eq!(parts_in(&root.0), Vec::<String>::new());
    }

    #[test]
    fn the_day_is_read_from_the_seconds_since_the_epoch() {
        let on = |seconds: u64| day_of(UNIX_EPOCH + Duration::from_secs(seconds));

        assert_eq!(day_of(UNIX_EPOCH), "1970-01-01");
        assert_eq!(on(86_399), "1970-01-01");
        assert_eq!(on(86_400), "1970-01-02");
        assert_eq!(on(946_598_400), "1999-12-31");
        assert_eq!(on(951_868_800), "2000-03-01");
        assert_eq!(on(1_709_164_800), "2024-02-29");
        assert_eq!(on(1_796_601_600), "2026-12-07");
        assert_eq!(on(1_796_601_600 + 86_399), "2026-12-07");
    }

    fn a_rule() -> Rule {
        Rule {
            id: "r1".to_owned(),
            scope: Scope::Site("github.com".to_owned()),
            source_app: None,
            target: Target {
                browser_id: "firefox".to_owned(),
                profile_id: None,
            },
            private: false,
        }
    }

    #[test]
    fn what_the_store_writes_is_what_the_new_folder_reads_after_the_move() {
        let root = Scratch::new("store-api");
        let (new, old, _) = the_two(&root);
        let before = Store::at(&old);
        let mut rules = crate::RuleSet {
            schema_version: crate::SCHEMA_VERSION,
            rules: Vec::new(),
        };
        rules.upsert(a_rule());
        before.save_rules(&rules).expect("rules saved");
        before
            .edit_prefs(|prefs| {
                prefs.welcomed = true;
                prefs.here_since = Some(1_700_000_000);
                true
            })
            .expect("prefs saved");
        let mut browsers = crate::BrowserConfig::default();
        browsers.browsers.push(crate::Browser {
            id: "chrome".to_owned(),
            name: "Google Chrome".to_owned(),
            exe: "chrome.exe".to_owned(),
            private_flag: Some("--incognito".to_owned()),
            custom: true,
            ..Default::default()
        });
        before.save_browsers(&browsers).expect("browsers saved");
        before.hold_shortcut(Some("Alt+Shift+L"));
        before.note_picked();
        assert!(before.picked_at().is_some());

        let sources = local_only(&old);
        let settled = settle(&new, &sources, Flavor::Local, SystemTime::now(), &silent);

        assert_eq!(settled, Settled::Moved);
        let after = Store::at(&new);
        let read_rules = after.rules().expect("rules read");
        assert_eq!(read_rules.rules.len(), 1);
        assert_eq!(
            read_rules.rules[0].scope,
            Scope::Site("github.com".to_owned())
        );
        let prefs = after.prefs();
        assert!(prefs.welcomed);
        assert_eq!(prefs.here_since, Some(1_700_000_000));
        let read_browsers = after.browsers().expect("browsers read");
        assert_eq!(read_browsers.browsers.len(), 1);
        assert_eq!(read_browsers.browsers[0].id, "chrome");
        assert_eq!(after.shortcut_held(), Some("Alt+Shift+L".to_owned()));
        assert_eq!(after.picked_at(), before.picked_at());
    }
}
