use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::config::{
    BrowserConfig, ConfigError, read_browsers, read_rules, write_browsers, write_rules,
};
use crate::rule::RuleSet;
use linkunbound_platform::{Current, Facts, Folders};

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("could not read {path}: {source}")]
    Read {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("could not save {path}: {source}")]
    Write {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("{path}: {source}")]
    Content { path: PathBuf, source: ConfigError },
}

/// Writes through a sibling temporary file and renames over the target. A crash
/// or a full disk mid-write then leaves the previous rules intact rather than a
/// half-written file that reads as no rules at all.
pub(crate) fn save_atomically(path: &Path, body: &str) -> Result<(), StoreError> {
    let fail = |source| StoreError::Write {
        path: path.to_path_buf(),
        source,
    };

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(fail)?;
    }
    // Named after this process: two of them sharing one staging file meant each
    // truncating what the other was still writing, and the loser renamed the
    // mixture over the real one.
    let staging = path.with_extension(format!("{}.tmp", std::process::id()));
    let saved =
        written_through(&staging, body).and_then(|()| renamed_with_patience(&staging, path));
    if saved.is_err() {
        let _ = fs::remove_file(&staging);
    }
    saved.map_err(fail)
}

/// On disk before the rename, not in the cache: after a power cut a renamed file whose
/// contents never landed comes back empty, and an empty rules file reads as no rules at all.
pub(crate) fn written_through(path: &Path, body: &str) -> std::io::Result<()> {
    use std::io::Write;
    let mut file = fs::File::create(path)?;
    file.write_all(body.as_bytes())?;
    match file.sync_all() {
        Err(why) if !cannot_sync(&why) => Err(why),
        _ => Ok(()),
    }
}

/// A Mac network home (SMB, WebDAV) refuses F_FULLFSYNC, which is what `sync_all` is there; the
/// file is still whole, only less sure to outlive a power cut. A disk failing to write is not that.
fn cannot_sync(why: &std::io::Error) -> bool {
    const ENOTTY: i32 = 25;
    const EINVAL: i32 = 22;
    why.kind() == std::io::ErrorKind::Unsupported
        || matches!(why.raw_os_error(), Some(ENOTTY | EINVAL))
}

/// An antivirus or the search indexer opening the file a moment refuses the rename on Windows,
/// and the choice the person just made would not be remembered.
pub(crate) fn renamed_with_patience(from: &Path, to: &Path) -> std::io::Result<()> {
    let mut tries = 0;
    loop {
        match fs::rename(from, to) {
            Ok(()) => return Ok(()),
            Err(why) if tries < 20 && held_open::<Current>(&why) => {
                tries += 1;
                std::thread::sleep(Duration::from_millis(25));
            }
            Err(why) => return Err(why),
        }
    }
}

/// Access denied or a sharing violation: what a handle someone else holds looks like. Anything
/// else will not clear by waiting, and the person would wait half a second to be told so.
fn held_open<F: Facts>(why: &std::io::Error) -> bool {
    F::LOCKS_OPEN_FILES
        && (why.kind() == std::io::ErrorKind::PermissionDenied || why.raw_os_error() == Some(32))
}

/// Past this the other process is not letting go, and giving up is the safe answer: going ahead
/// unguarded is what corrupts.
const WAITED_FOR_THE_LOCK: Duration = Duration::from_secs(2);

/// Holds the whole read-modify-write, not just the write. Both binaries edit the
/// same set, and an atomic save alone still loses whichever change was read
/// before the other process saved.
///
/// The system's own file lock, not a file's presence: it goes with the process that held it,
/// so one that died never locks the set out, and nothing has to guess from a date when a lock
/// was abandoned.
pub(crate) fn guarded<T>(
    path: &Path,
    work: impl FnOnce() -> Result<T, StoreError>,
) -> Result<T, StoreError> {
    let lock = path.with_extension("lock");
    let fail = |source| StoreError::Write {
        path: lock.clone(),
        source,
    };
    if let Some(parent) = lock.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let held = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&lock)
        .map_err(fail)?;
    let deadline = std::time::Instant::now() + WAITED_FOR_THE_LOCK;
    loop {
        match held.try_lock() {
            Ok(()) => return work(),
            Err(fs::TryLockError::WouldBlock) if std::time::Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(5));
            }
            Err(fs::TryLockError::WouldBlock) => {
                return Err(fail(std::io::Error::new(
                    std::io::ErrorKind::TimedOut,
                    "another process is holding the file",
                )));
            }
            // A share that knows no locks cannot be guarded at all; refusing would leave
            // the person unable to save anything there.
            Err(fs::TryLockError::Error(why)) if why.kind() == std::io::ErrorKind::Unsupported => {
                return work();
            }
            Err(fs::TryLockError::Error(why)) => return Err(fail(why)),
        }
    }
}

/// `serde_json` refuses the mark Windows editors prepend, which would discard a
/// whole file over three invisible bytes.
#[must_use]
pub fn unmarked(raw: &str) -> &str {
    raw.strip_prefix('\u{feff}').unwrap_or(raw)
}

/// The 1.x line cannot read what this writes: it finds no rules and resets the browsers. A copy
/// in the shape the file had is kept once, before the first write in the new one, so that going
/// back is a rename and not a loss.
fn keep_the_old_shape(path: &Path) {
    let aside = path.with_extension("1x.json");
    if aside.exists() {
        return;
    }
    let Ok(raw) = fs::read_to_string(path) else {
        return;
    };
    if crate::config::is_the_old_shape(unmarked(&raw)) {
        let _ = fs::copy(path, aside);
    }
}

/// A preferences file this build cannot read — edited by hand, or written by a later build — is
/// read as the defaults so the window opens, and the next save puts those over it. The file is
/// kept as it was beside the one that replaces it.
fn keep_the_unread(path: &Path) {
    let Ok(raw) = fs::read_to_string(path) else {
        return;
    };
    if serde_json::from_str::<crate::Preferences>(unmarked(&raw)).is_err() {
        let _ = fs::copy(path, path.with_extension("unread.json"));
    }
}

fn load<T>(path: &Path, parse: impl Fn(&str) -> Result<T, ConfigError>) -> Result<T, StoreError>
where
    T: Default,
{
    let raw = match fs::read_to_string(path) {
        Ok(raw) => raw,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(T::default()),
        Err(source) => {
            return Err(StoreError::Read {
                path: path.to_path_buf(),
                source,
            });
        }
    };
    parse(unmarked(&raw)).map_err(|source| StoreError::Content {
        path: path.to_path_buf(),
        source,
    })
}

#[must_use]
pub fn seconds_now() -> Option<u64> {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .map(|since| since.as_secs())
}

pub(crate) const OWN: &str = "LinkUnbound";

/// The folder every build shares once it is there; until then the one 1.x and 2.x kept.
#[must_use]
pub fn data_dir() -> PathBuf {
    static SHARED: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    if let Some(shared) = SHARED.get() {
        return shared.clone();
    }
    let found = data_dir_on(&Current);
    if shared_home_on(&Current).is_some_and(|shared| shared == found) && found.is_dir() {
        let _ = SHARED.set(found.clone());
    }
    found
}

/// This build's own folder, which no other build reads: a Store build's lands in its package.
#[must_use]
pub fn own_dir() -> PathBuf {
    under(Current.data_base())
}

#[must_use]
pub fn shared_home() -> Option<PathBuf> {
    shared_home_on(&Current)
}

#[must_use]
pub fn store_dir() -> Option<PathBuf> {
    Current
        .data_base()
        .and_then(|local| crate::home::store_dir_in(&local))
}

fn shared_home_on(system: &impl Folders) -> Option<PathBuf> {
    system
        .shared_base()
        .map(|base| base.join(crate::home::HOME))
}

fn data_dir_on(system: &impl Folders) -> PathBuf {
    let own = under(system.data_base());
    let Some(shared) = shared_home_on(system) else {
        return own;
    };
    crate::home::usual_of(&shared, &own, || {
        system
            .data_base()
            .and_then(|local| crate::home::store_dir_in(&local))
    })
}

fn under(base: Option<PathBuf>) -> PathBuf {
    base.unwrap_or_else(std::env::temp_dir).join(OWN)
}

#[derive(Debug, Clone)]
pub struct Store {
    dir: PathBuf,
}

impl Store {
    #[must_use]
    pub fn at(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }

    #[must_use]
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    fn rules_path(&self) -> PathBuf {
        self.dir.join("rules.json")
    }

    fn prefs_path(&self) -> PathBuf {
        self.dir.join("preferences.json")
    }

    fn held_path(&self) -> PathBuf {
        self.dir.join("shortcut")
    }

    #[must_use]
    pub fn shortcut_held(&self) -> Option<String> {
        let said = fs::read_to_string(self.held_path()).ok()?;
        let said = said.trim();
        (!said.is_empty()).then(|| said.to_owned())
    }

    pub fn hold_shortcut(&self, held: Option<&str>) {
        match held {
            Some(said) => {
                let _ = save_atomically(&self.held_path(), said);
            }
            None => {
                let _ = fs::remove_file(self.held_path());
            }
        }
    }

    fn picked_path(&self) -> PathBuf {
        self.dir.join("picked")
    }

    /// When the resident last opened a link, never which one: all the welcome needs to know.
    pub fn note_picked(&self) {
        if let Some(now) = seconds_now() {
            self.note_picked_at(now);
        }
    }

    /// Takes the moment, so a test reads back what it wrote rather than the clock.
    fn note_picked_at(&self, seconds: u64) {
        let _ = save_atomically(&self.picked_path(), &seconds.to_string());
    }

    #[must_use]
    pub fn picked_at(&self) -> Option<u64> {
        fs::read_to_string(self.picked_path())
            .ok()?
            .trim()
            .parse()
            .ok()
    }

    fn browsers_path(&self) -> PathBuf {
        self.dir.join("browsers.json")
    }

    /// A missing file is an empty set, not an error: that is a first run.
    pub fn rules(&self) -> Result<RuleSet, StoreError> {
        load(&self.rules_path(), read_rules)
    }

    pub fn browsers(&self) -> Result<BrowserConfig, StoreError> {
        load(&self.browsers_path(), read_browsers)
    }

    pub fn save_rules(&self, rules: &RuleSet) -> Result<(), StoreError> {
        let body = write_rules(rules).map_err(|source| StoreError::Content {
            path: self.rules_path(),
            source,
        })?;
        guarded(&self.rules_path(), || {
            keep_the_old_shape(&self.rules_path());
            save_atomically(&self.rules_path(), &body)
        })
    }

    /// Reads, edits and saves under one guard. Editing a set read before another
    /// process saved is how a rule the picker just remembered disappears when
    /// settings next writes.
    pub fn edit_rules(&self, edit: impl FnOnce(&mut RuleSet) -> bool) -> Result<bool, StoreError> {
        guarded(&self.rules_path(), || {
            let mut rules = load(&self.rules_path(), read_rules)?;
            if !edit(&mut rules) {
                return Ok(false);
            }
            let body = write_rules(&rules).map_err(|source| StoreError::Content {
                path: self.rules_path(),
                source,
            })?;
            keep_the_old_shape(&self.rules_path());
            save_atomically(&self.rules_path(), &body).map(|()| true)
        })
    }

    /// Falls back to the files 1.x left beside this one — one per setting, holding a word or the
    /// single character `1`. Reading only the theme, as this did, sent somebody who had chosen
    /// Spanish, hidden the tray and set a shortcut back to the defaults on all three.
    pub fn prefs(&self) -> crate::Preferences {
        if let Ok(raw) = fs::read_to_string(self.prefs_path())
            && let Ok(found) = serde_json::from_str::<crate::Preferences>(unmarked(&raw))
        {
            return found;
        }
        const LEGACY: [&str; 4] = ["theme", "locale", "edge_warning_dismissed", "global_hotkey"];
        LEGACY.iter().fold(
            crate::Preferences::default(),
            |said, named| match fs::read_to_string(self.dir.join(named)) {
                Ok(raw) => said.with_legacy(named, &raw),
                Err(_) => said,
            },
        )
    }

    pub fn edit_prefs(
        &self,
        edit: impl FnOnce(&mut crate::Preferences) -> bool,
    ) -> Result<bool, StoreError> {
        guarded(&self.prefs_path(), || {
            let mut prefs = self.prefs();
            if !edit(&mut prefs) {
                return Ok(false);
            }
            let body =
                serde_json::to_string_pretty(&prefs).map_err(|source| StoreError::Content {
                    path: self.prefs_path(),
                    source: crate::ConfigError::Malformed(source),
                })?;
            keep_the_unread(&self.prefs_path());
            save_atomically(&self.prefs_path(), &body).map(|()| true)
        })
    }

    pub fn save_browsers(&self, config: &BrowserConfig) -> Result<(), StoreError> {
        let body = write_browsers(config).map_err(|source| StoreError::Content {
            path: self.browsers_path(),
            source,
        })?;
        guarded(&self.browsers_path(), || {
            keep_the_old_shape(&self.browsers_path());
            save_atomically(&self.browsers_path(), &body)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::SCHEMA_VERSION;
    use linkunbound_platform::fake::{self, MacLike, OtherLike, WindowsLike};

    #[test]
    fn a_handle_someone_else_holds_is_waited_for_only_where_the_system_locks_open_files() {
        let denied = std::io::Error::from(std::io::ErrorKind::PermissionDenied);
        let sharing = std::io::Error::from_raw_os_error(32);
        let missing = std::io::Error::from(std::io::ErrorKind::NotFound);
        assert!(held_open::<fake::System<WindowsLike>>(&denied));
        assert!(held_open::<fake::System<WindowsLike>>(&sharing));
        assert!(!held_open::<fake::System<WindowsLike>>(&missing));
        assert!(!held_open::<fake::System<MacLike>>(&denied));
        assert!(!held_open::<fake::System<OtherLike>>(&sharing));
    }

    fn place(name: &str) -> PathBuf {
        let dir = scratch(name);
        fs::create_dir_all(&dir).expect("a place to write");
        dir
    }

    /// A lock file is what a process that died leaves behind; with nobody holding it, the next
    /// save goes ahead at once instead of waiting for it to look old.
    #[test]
    fn a_lock_file_nobody_holds_does_not_stand_in_the_way() {
        let dir = place("leftover-lock");
        fs::write(dir.join("rules.lock"), b"").expect("a lock left behind");
        let started = std::time::Instant::now();

        let done = guarded(&dir.join("rules.json"), || Ok(()));

        assert!(done.is_ok());
        assert!(started.elapsed() < Duration::from_millis(500));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_lock_somebody_holds_is_waited_for_and_then_refused() {
        let dir = place("held-lock");
        let held = fs::File::create(dir.join("rules.lock")).expect("a lock");
        held.lock().expect("held");

        let refused = guarded(&dir.join("rules.json"), || Ok(()));

        assert!(matches!(refused, Err(StoreError::Write { .. })));
        drop(held);
        assert!(guarded(&dir.join("rules.json"), || Ok(())).is_ok());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_save_leaves_the_whole_file_and_no_staging_copy() {
        let dir = place("save-whole");
        let path = dir.join("rules.json");
        save_atomically(&path, "{\"a\":1}").expect("saved");
        save_atomically(&path, "{\"a\":2}").expect("saved over");

        assert_eq!(fs::read_to_string(&path).expect("read"), "{\"a\":2}");
        assert_eq!(fs::read_dir(&dir).expect("listed").count(), 1);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_field_the_window_never_sends_back_survives_a_save() {
        let dir = std::env::temp_dir().join("lu-prefs-kept");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a place to write");
        let store = Store::at(&dir);

        store
            .edit_prefs(|prefs| {
                prefs.here_since = Some(1_700_000_000);
                prefs.asked_for_a_star = true;
                prefs.news_seen = Some("2.6.0".to_owned());
                prefs.welcomed = true;
                prefs.updates_automatically = Some(true);
                prefs.updates_asked_in = Some("2.11.0".to_owned());
                true
            })
            .expect("marked");

        let arriving = crate::Preferences {
            locale: crate::Locale::Code("en".to_owned()),
            ..Default::default()
        };
        let mut settled = arriving;
        store
            .edit_prefs(|kept| {
                settled.here_since = kept.here_since;
                settled.asked_for_a_star = kept.asked_for_a_star;
                settled.news_seen.clone_from(&kept.news_seen);
                settled.welcomed = kept.welcomed;
                settled.updates_automatically = kept.updates_automatically;
                settled.updates_asked_in.clone_from(&kept.updates_asked_in);
                *kept = settled.clone();
                true
            })
            .expect("saved");

        let read = Store::at(&dir).prefs();
        assert_eq!(
            read.locale,
            crate::Locale::Code("en".to_owned()),
            "the window's change"
        );
        assert_eq!(
            read.here_since,
            Some(1_700_000_000),
            "the mark it never saw"
        );
        assert!(read.asked_for_a_star, "and the answer it never saw");
        assert!(read.welcomed, "and the welcome it never showed");
        assert_eq!(
            read.news_seen.as_deref(),
            Some("2.6.0"),
            "and the news it told"
        );
        assert_eq!(
            read.updates_automatically,
            Some(true),
            "and the update answer"
        );
        assert_eq!(
            read.updates_asked_in.as_deref(),
            Some("2.11.0"),
            "and where the question was put away"
        );
    }

    #[test]
    fn a_refused_edit_writes_nothing() {
        let dir = std::env::temp_dir().join("lu-prefs-refused");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a place to write");
        let store = Store::at(&dir);

        assert!(!store.edit_prefs(|_| false).expect("asked"));
        assert!(!store.prefs_path().exists());
    }

    #[test]
    fn the_files_live_in_a_directory_of_their_own() {
        let home = under(Some(PathBuf::from("/somewhere")));
        assert_eq!(home, Path::new("/somewhere").join("LinkUnbound"));
    }

    #[test]
    fn the_data_goes_under_the_base_the_system_names() {
        let named =
            fake::System::<MacLike>::new().with_data_base("/Users/ana/Library/Application Support");
        assert_eq!(
            data_dir_on(&named),
            Path::new("/Users/ana/Library/Application Support").join("LinkUnbound")
        );
        let none = fake::System::<WindowsLike>::new();
        assert_eq!(data_dir_on(&none), std::env::temp_dir().join("LinkUnbound"));
    }

    #[test]
    fn a_system_that_names_no_home_still_yields_somewhere_absolute() {
        let nowhere = under(None);
        assert!(nowhere.is_absolute(), "{nowhere:?}");
        assert!(nowhere.ends_with("LinkUnbound"));
    }

    /// Only a file that is not there is a first run. Anything else that stops the read is a
    /// fault, and answering it with the defaults reads on screen as rules that vanished — and
    /// the next save writes the empty set over what was still on disk.
    #[test]
    fn a_read_that_fails_for_any_other_reason_is_not_a_first_run() {
        let dir = std::env::temp_dir().join("lu-unreadable-rules");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("rules.json")).expect("a directory where a file goes");

        assert!(
            Store::at(&dir).rules().is_err(),
            "a path that cannot be read is not an empty set of rules"
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Saving that answers "fine" without writing anything is the worst kind of failure: the
    /// screen shows the new value, the file still holds the old one, and the next launch
    /// silently undoes what the person did.
    #[test]
    fn what_was_saved_is_what_comes_back() {
        let dir = std::env::temp_dir().join("lu-save-roundtrip");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a place to write");
        let store = Store::at(&dir);

        let prefs = crate::Preferences {
            locale: crate::Locale::Code("en".to_owned()),
            notify_on_rule: false,
            ..Default::default()
        };
        store
            .edit_prefs(|kept| {
                *kept = prefs.clone();
                true
            })
            .expect("saved");
        let read = Store::at(&dir).prefs();
        assert!(!read.notify_on_rule, "the file has to carry it");
        assert_eq!(read.locale, crate::Locale::Code("en".to_owned()));

        let mut browsers = crate::BrowserConfig::default();
        browsers.browsers.push(crate::Browser {
            id: "chrome".to_owned(),
            name: "Google Chrome".to_owned(),
            exe: "chrome.exe".to_owned(),
            profiles: Vec::new(),
            extra_args: Vec::new(),
            private_flag: Some("--incognito".to_owned()),
            icon_path: None,
            custom: true,
            hidden: false,
            keys: Default::default(),
            hidden_profiles: Default::default(),
            profile_order: Default::default(),
        });
        store.save_browsers(&browsers).expect("saved");
        let read = Store::at(&dir).browsers().expect("read back");
        assert_eq!(read.browsers.len(), 1, "the file has to carry it");
        assert_eq!(read.browsers[0].id, "chrome");

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A file that is not there is a first run and answers with the defaults. A file that is
    /// there and cannot be read is a fault, and answering it with the defaults would look like
    /// somebody's rules had simply vanished.
    #[test]
    fn a_missing_file_is_a_first_run_and_a_broken_one_is_a_fault() {
        let dir = std::env::temp_dir().join("lu-missing-vs-broken");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a place to write");

        let said = Store::at(&dir)
            .rules()
            .expect("a first run is not an error");
        assert!(said.rules.is_empty());

        std::fs::write(dir.join("rules.json"), "{ not json at all").expect("written");
        assert!(
            Store::at(&dir).rules().is_err(),
            "a file that is there and unreadable is not an empty set"
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A tester who goes back to 1.x finds its reader choking on what 2.x wrote. The copy is
    /// taken once, from the first shape, and never again — a second save must not overwrite it
    /// with the new one.
    #[test]
    fn the_1_x_file_is_kept_aside_once_before_it_is_rewritten() {
        let dir = std::env::temp_dir().join(format!("lu-old-shape-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a place to put them");
        let store = Store::at(&dir);
        let old_rules = r#"[{"domain": "a.test", "browserId": "ff", "private": false}]"#;
        std::fs::write(dir.join("rules.json"), old_rules).expect("written");
        let old_browsers = r#"{"schema_version": "1.0", "browsers": []}"#;
        std::fs::write(dir.join("browsers.json"), old_browsers).expect("written");

        let mut rules = store.rules().expect("read");
        rules.rules.clear();
        store.save_rules(&rules).expect("saved");
        store
            .save_browsers(&store.browsers().expect("read"))
            .expect("saved");
        assert_eq!(
            std::fs::read_to_string(dir.join("rules.1x.json")).expect("kept"),
            old_rules
        );
        assert_eq!(
            std::fs::read_to_string(dir.join("browsers.1x.json")).expect("kept"),
            old_browsers
        );

        store.save_rules(&rules).expect("saved again");
        assert_eq!(
            std::fs::read_to_string(dir.join("rules.1x.json")).expect("still there"),
            old_rules,
            "the copy is of the first shape, not of the last save"
        );

        let fresh = std::env::temp_dir().join(format!("lu-new-shape-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&fresh);
        Store::at(&fresh).save_rules(&rules).expect("saved");
        assert!(
            !fresh.join("rules.1x.json").exists(),
            "nothing to keep when there was no 1.x file"
        );
    }

    #[test]
    fn a_preferences_file_that_cannot_be_read_is_kept_beside_what_replaces_it() {
        let dir = std::env::temp_dir().join(format!("lu-unread-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a place to put them");
        let store = Store::at(&dir);
        std::fs::write(
            dir.join("preferences.json"),
            r#"{"theme": "amoled", "language": "es"}"#,
        )
        .expect("written");
        let read = store.prefs();
        assert_eq!(
            read.theme,
            crate::Theme::default(),
            "unreadable reads as the defaults"
        );

        store.edit_prefs(|_| true).expect("saved");
        assert!(
            std::fs::read_to_string(dir.join("preferences.unread.json"))
                .expect("kept")
                .contains("amoled")
        );
        store.edit_prefs(|_| true).expect("saved again");
        assert!(dir.join("preferences.unread.json").exists());
    }

    /// What somebody upgrading from 1.x actually has on disk: no preferences.json, and one small
    /// file per setting beside it. Reading only the theme put the language and the shortcut
    /// back to their defaults without saying so.
    #[test]
    fn everything_1_x_left_on_disk_is_read_on_the_way_in() {
        let dir = std::env::temp_dir().join("lu-legacy-prefs");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a place to put them");
        for (named, said) in [
            ("theme", "dark"),
            ("locale", "es"),
            ("edge_warning_dismissed", "1"),
            ("global_hotkey", "ctrl+shift+l"),
        ] {
            std::fs::write(dir.join(named), said).expect("written");
        }

        let said = Store::at(&dir).prefs();
        assert_eq!(said.theme, crate::Theme::Dark);
        assert_eq!(said.locale, crate::Locale::Code("es".to_owned()));
        assert!(said.edge_warning_dismissed);
        assert_eq!(said.shortcut.as_deref(), Some("Ctrl+Shift+L"));

        let _ = std::fs::remove_dir_all(&dir);
    }
    use crate::rule::{Rule, Scope, Target};

    /// Per process: the path was machine-global, so a second `cargo test` wiped
    /// this one's directory mid-run and the failures looked like product bugs.
    fn scratch(name: &str) -> PathBuf {
        static TAKEN: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());
        let mut taken = TAKEN
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        assert!(
            !taken.iter().any(|t| t == name),
            "two tests share the scratch directory {name}"
        );
        taken.push(name.to_owned());
        drop(taken);
        let dir =
            std::env::temp_dir().join(format!("linkunbound-store-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn a_file_saved_with_a_byte_order_mark_is_still_read() {
        let dir = scratch("bom");
        fs::create_dir_all(&dir).expect("should create");
        let store = Store::at(&dir);

        let marked = format!(
            "\u{feff}{}",
            serde_json::to_string(&crate::Preferences {
                locale: crate::Locale::Code("en".to_owned()),
                ..crate::Preferences::default()
            })
            .expect("should serialise")
        );
        fs::write(dir.join("preferences.json"), marked).expect("should write");

        assert_eq!(store.prefs().locale, crate::Locale::Code("en".to_owned()));
    }

    #[test]
    fn rules_survive_the_same_mark() {
        let dir = scratch("bom-rules");
        fs::create_dir_all(&dir).expect("should create");
        let store = Store::at(&dir);

        let mut rules = RuleSet::default();
        rules.upsert(a_rule());
        let body = format!(
            "\u{feff}{}",
            crate::write_rules(&rules).expect("should serialise")
        );
        fs::write(dir.join("rules.json"), body).expect("should write");

        assert_eq!(store.rules().expect("should read").rules.len(), 1);
    }

    /// Both binaries write this file. Before the guard, the shared staging name
    /// let each truncate what the other was writing and the loser renamed the
    /// mixture over the real one: 6 of 200 rounds left unreadable JSON.
    #[test]
    fn many_writers_at_once_leave_the_file_readable_and_whole() {
        let dir = scratch("concurrent");
        fs::create_dir_all(&dir).expect("should create");
        let store = Store::at(&dir);
        store.save_rules(&RuleSet::default()).expect("should seed");

        std::thread::scope(|pack| {
            for worker in 0..8 {
                let store = Store::at(&dir);
                pack.spawn(move || {
                    for round in 0..25 {
                        let id = format!("w{worker}-{round}");
                        let _ = store.edit_rules(|rules| {
                            rules.upsert(Rule {
                                id: id.clone(),
                                scope: Scope::Host(format!("{id}.test")),
                                source_app: None,
                                target: Target {
                                    browser_id: "firefox".to_owned(),
                                    profile_id: None,
                                },
                                private: false,
                            });
                            true
                        });
                    }
                });
            }
        });

        let survived = store.rules().expect("the file must still be readable");
        assert!(
            survived.rules.len() > 100,
            "a lost update dropped too much: {} of 200",
            survived.rules.len()
        );
    }

    /// The version marker is there so a newer file is recognised rather than
    /// parsed. A caller that swallows this error and writes anyway erases the
    /// fields it could not read: every custom browser, on the first switch.
    #[test]
    fn a_browsers_file_from_a_newer_version_reads_as_an_error_not_as_empty() {
        let dir = scratch("too-new");
        fs::create_dir_all(&dir).expect("should create");
        fs::write(
            dir.join("browsers.json"),
            r#"{"schema_version": 99, "browsers": []}"#,
        )
        .expect("should write");

        let outcome = Store::at(&dir).browsers();
        assert!(
            outcome.is_err(),
            "a file this version cannot read must not read as an empty catalogue"
        );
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
    fn a_first_run_finds_no_rules_rather_than_an_error() {
        let store = Store::at(scratch("empty"));
        assert!(store.rules().unwrap().rules.is_empty());
        assert!(store.browsers().unwrap().browsers.is_empty());
    }

    #[test]
    fn what_the_resident_holds_survives_the_process_that_wrote_it() {
        let store = Store::at(scratch("held"));
        assert_eq!(store.shortcut_held(), None, "nothing written, nobody holds");

        store.hold_shortcut(Some("Alt+Shift+L"));
        assert_eq!(
            Store::at(store.dir()).shortcut_held(),
            Some("Alt+Shift+L".to_owned()),
            "the settings window reads what the resident wrote"
        );

        store.hold_shortcut(Some("Control+Alt+B"));
        assert_eq!(
            store.shortcut_held(),
            Some("Control+Alt+B".to_owned()),
            "a second claim replaces the first"
        );

        store.hold_shortcut(None);
        assert_eq!(store.shortcut_held(), None, "letting go leaves nothing");
        store.hold_shortcut(None);
        assert_eq!(
            store.shortcut_held(),
            None,
            "letting go twice is not a fault"
        );
    }

    #[test]
    fn the_settings_window_reads_when_the_resident_last_opened_a_link() {
        let store = Store::at(scratch("picked-read-back"));
        assert_eq!(store.picked_at(), None, "nothing opened yet");
        store.note_picked_at(1_764_950_400);
        assert_eq!(
            Store::at(store.dir()).picked_at(),
            Some(1_764_950_400),
            "the moment it opened, read back"
        );
    }

    #[test]
    fn a_combination_of_blanks_is_nobody_holding_anything() {
        let store = Store::at(scratch("blank-held"));
        store.hold_shortcut(Some("  \n "));
        assert_eq!(
            store.shortcut_held(),
            None,
            "a file with nothing in it must not read as a shortcut in force"
        );

        store.hold_shortcut(Some(" Alt+Shift+L\n"));
        assert_eq!(
            store.shortcut_held(),
            Some("Alt+Shift+L".to_owned()),
            "what a trailing newline surrounds is still the combination"
        );
    }

    #[test]
    fn what_is_saved_is_what_comes_back() {
        let store = Store::at(scratch("roundtrip"));
        let mut set = RuleSet {
            schema_version: SCHEMA_VERSION,
            rules: Vec::new(),
        };
        set.upsert(a_rule());
        store.save_rules(&set).unwrap();

        let read = store.rules().unwrap();
        assert_eq!(read.rules.len(), 1);
        assert_eq!(read.schema_version, SCHEMA_VERSION);
        assert!(
            read.resolve("https://gist.github.com/x", "gist.github.com", None)
                .is_some()
        );
    }

    #[test]
    fn saving_leaves_no_temporary_file_behind() {
        let dir = scratch("staging");
        let store = Store::at(&dir);
        store
            .save_rules(&RuleSet {
                schema_version: SCHEMA_VERSION,
                rules: vec![a_rule()],
            })
            .unwrap();
        let leftovers: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .filter(|e| e.path().extension().is_some_and(|x| x == "tmp"))
            .collect();
        assert!(leftovers.is_empty());
    }

    #[test]
    fn a_corrupt_file_names_itself_instead_of_reading_as_no_rules() {
        let dir = scratch("corrupt");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("rules.json"), "{ not json").unwrap();
        let err = Store::at(&dir).rules().unwrap_err();
        assert!(matches!(err, StoreError::Content { .. }));
        assert!(err.to_string().contains("rules.json"));
    }

    #[test]
    fn a_share_that_cannot_sync_is_forgiven_and_a_failing_disk_is_not() {
        for raw in [25, 22] {
            assert!(cannot_sync(&std::io::Error::from_raw_os_error(raw)));
        }
        assert!(cannot_sync(&std::io::Error::from(
            std::io::ErrorKind::Unsupported
        )));
        assert!(!cannot_sync(&std::io::Error::from(
            std::io::ErrorKind::PermissionDenied
        )));
        assert!(!cannot_sync(&std::io::Error::from_raw_os_error(5)));
    }

    #[test]
    fn what_waiting_cannot_clear_is_never_waited_for() {
        assert!(!held_open::<fake::System<WindowsLike>>(
            &std::io::Error::from(std::io::ErrorKind::NotFound)
        ));
        assert!(!held_open::<fake::System<WindowsLike>>(
            &std::io::Error::from_raw_os_error(2)
        ));
        assert!(!held_open::<fake::System<WindowsLike>>(
            &std::io::Error::from(std::io::ErrorKind::InvalidInput)
        ));
    }

    #[test]
    fn a_rename_that_cannot_succeed_answers_at_once() {
        let dir = place("rename-missing");
        let why = renamed_with_patience(&dir.join("nothing"), &dir.join("target")).unwrap_err();
        assert_eq!(why.kind(), std::io::ErrorKind::NotFound);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_file_cannot_be_written_into_a_place_that_is_not_a_folder() {
        let dir = place("parent-is-a-file");
        fs::write(dir.join("blocker"), b"x").expect("a file in the way");
        let store = Store::at(dir.join("blocker"));
        assert!(matches!(
            store.save_rules(&RuleSet::default()),
            Err(StoreError::Write { .. })
        ));
        assert!(matches!(
            store.save_browsers(&BrowserConfig::default()),
            Err(StoreError::Write { .. })
        ));
        assert!(matches!(
            save_atomically(&dir.join("blocker").join("a.json"), "{}"),
            Err(StoreError::Write { .. })
        ));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_target_that_is_a_folder_fails_the_save_and_leaves_no_staging_file() {
        let dir = place("target-is-a-folder");
        fs::create_dir_all(dir.join("rules.json")).expect("a folder in the way");
        let saved = save_atomically(&dir.join("rules.json"), "{}");
        assert!(matches!(saved, Err(StoreError::Write { .. })));
        let files: Vec<_> = fs::read_dir(&dir).expect("a folder").flatten().collect();
        assert_eq!(files.len(), 1, "only the folder is left: {files:?}");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_lock_that_cannot_be_opened_refuses_the_edit_without_running_it() {
        let dir = place("lock-is-a-folder");
        fs::create_dir_all(dir.join("rules.lock")).expect("a folder in the way");
        let mut ran = false;
        let refused = guarded(&dir.join("rules.json"), || {
            ran = true;
            Ok(())
        });
        assert!(matches!(refused, Err(StoreError::Write { .. })));
        assert!(!ran);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_file_is_written_through_or_the_reason_is_returned() {
        let dir = place("written-through");
        written_through(&dir.join("a"), "text").expect("written");
        assert_eq!(fs::read_to_string(dir.join("a")).expect("read"), "text");
        assert!(written_through(&dir.join("nowhere").join("a"), "text").is_err());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_last_pick_is_none_until_noted_and_none_when_the_file_is_not_a_number() {
        let dir = place("picked");
        let store = Store::at(&dir);
        assert_eq!(store.picked_at(), None);
        store.note_picked();
        assert!(store.picked_at().is_some());
        fs::write(store.picked_path(), "yesterday").expect("written");
        assert_eq!(store.picked_at(), None);
        let _ = fs::remove_dir_all(&dir);
    }

    struct Bases {
        data: Option<PathBuf>,
        shared: Option<PathBuf>,
    }

    impl Folders for Bases {
        fn data_base(&self) -> Option<PathBuf> {
            self.data.clone()
        }

        fn shared_base(&self) -> Option<PathBuf> {
            self.shared.clone()
        }
    }

    fn bases(name: &str) -> (PathBuf, Bases) {
        let root = scratch(name);
        let data = root.join("local");
        let profile = root.join("profile");
        fs::create_dir_all(&data).expect("a local data folder");
        fs::create_dir_all(&profile).expect("a profile folder");
        let both = Bases {
            data: Some(data),
            shared: Some(profile),
        };
        (root, both)
    }

    #[test]
    fn without_a_shared_base_the_data_dir_is_the_builds_own() {
        let (root, system) = bases("dir-no-shared");
        let system = Bases {
            shared: None,
            ..system
        };
        fs::create_dir_all(root.join("profile").join(".tabear")).expect("a shared folder");

        assert_eq!(data_dir_on(&system), root.join("local").join("LinkUnbound"));
        assert_eq!(shared_home_on(&system), None);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn without_any_base_the_own_dir_is_under_the_temporary_folder() {
        let system = Bases {
            data: None,
            shared: None,
        };

        assert_eq!(
            data_dir_on(&system),
            std::env::temp_dir().join("LinkUnbound")
        );
    }

    #[test]
    fn with_a_shared_base_and_nothing_anywhere_the_data_dir_is_the_shared_one() {
        let (root, system) = bases("dir-nothing");

        assert_eq!(data_dir_on(&system), root.join("profile").join(".tabear"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn an_own_folder_holding_settings_stays_the_data_dir_until_the_shared_one_exists() {
        let (root, system) = bases("dir-old-holds");
        let own = root.join("local").join("LinkUnbound");
        fs::create_dir_all(&own).expect("own");
        fs::write(own.join("rules.json"), "{}").expect("rules");

        assert_eq!(data_dir_on(&system), own);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_store_folder_holding_settings_makes_the_own_folder_the_data_dir() {
        let (root, system) = bases("dir-store-holds");
        let store = root
            .join("local")
            .join("Packages")
            .join(crate::home::STORE_FAMILY)
            .join("LocalCache")
            .join("Local")
            .join("LinkUnbound");
        fs::create_dir_all(&store).expect("store");
        fs::write(store.join("preferences.json"), "{}").expect("prefs");

        assert_eq!(data_dir_on(&system), root.join("local").join("LinkUnbound"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn once_the_shared_folder_exists_it_is_the_data_dir_even_if_the_old_one_holds() {
        let (root, system) = bases("dir-shared-exists");
        let own = root.join("local").join("LinkUnbound");
        let shared = root.join("profile").join(".tabear");
        fs::create_dir_all(&own).expect("own");
        fs::write(own.join("rules.json"), "{}").expect("rules");
        fs::create_dir_all(&shared).expect("shared");
        fs::write(shared.join("rules.json"), "{}").expect("shared rules");

        assert_eq!(data_dir_on(&system), shared);
        assert_eq!(shared_home_on(&system), Some(shared));
        let _ = fs::remove_dir_all(&root);
    }
}
