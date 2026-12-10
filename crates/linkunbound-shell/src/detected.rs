use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime};

use linkunbound_core::Browser;
use linkunbound_shell::platform::{Browsers, Current};

const FRESH: Duration = Duration::from_secs(30);

static LAST: Mutex<Remembered> = Mutex::new(Remembered { at: None });

/// When a file the profiles were read from was last written, or `None` while it is missing.
/// A SQLite store keeps its fresh writes in the `-wal` beside it until a checkpoint folds them
/// in, so a profile made in Firefox's manager may touch only that one: both are kept.
type Stamp = (PathBuf, Option<SystemTime>, Option<SystemTime>);

struct Remembered {
    at: Option<(Instant, Vec<Browser>, Vec<Stamp>)>,
}

fn written(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

fn wal_beside(path: &Path) -> Option<PathBuf> {
    let sqlite = path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("sqlite"));
    sqlite.then(|| {
        let mut name = OsString::from(path.as_os_str());
        name.push("-wal");
        PathBuf::from(name)
    })
}

fn stamp(path: &Path) -> Stamp {
    let wal = wal_beside(path).and_then(|wal| written(&wal));
    (path.to_path_buf(), written(path), wal)
}

/// The dates of every file the browsers' profiles came from, taken right after they were read.
fn stamps(found: &[Browser]) -> Vec<Stamp> {
    found
        .iter()
        .flat_map(|b| &b.profile_sources)
        .map(|source| stamp(source))
        .collect()
}

impl Remembered {
    /// What was found last, while it is younger than `FRESH` and no file the profiles were read
    /// from has changed since; otherwise the browsers are looked for again. A date that moves
    /// either way, or a file that appears or goes, counts as a change: a profile made or removed
    /// a moment ago shows up the next time the picker opens, without waiting out the rest.
    fn take(&mut self, now: Instant, look: impl FnOnce() -> Vec<Browser>) -> Vec<Browser> {
        if let Some((when, found, seen)) = &self.at
            && now.saturating_duration_since(*when) < FRESH
            && seen.iter().all(|was| stamp(&was.0) == *was)
        {
            return found.clone();
        }
        let found = look();
        self.at = Some((now, found.clone(), stamps(&found)));
        found
    }
}

pub fn catalogue() -> Vec<Browser> {
    let installed = LAST
        .lock()
        .map(|mut last| last.take(Instant::now(), || Current.installed()))
        .unwrap_or_else(|_| Current.installed());
    let saved = crate::store()
        .browsers()
        .map(|c| c.browsers)
        .unwrap_or_default();
    linkunbound_core::merge(installed, &saved)
}

#[cfg(test)]
mod tests {
    use super::{FRESH, Remembered};
    use linkunbound_core::Browser;
    use std::cell::Cell;
    use std::path::{Path, PathBuf};
    use std::time::{Duration, Instant, SystemTime};

    fn at(secs: u64) -> SystemTime {
        SystemTime::UNIX_EPOCH + Duration::from_secs(1_700_000_000 + secs)
    }

    fn write_dated(path: &Path, secs: u64) {
        std::fs::write(path, b"x").unwrap();
        redate(path, secs);
    }

    fn redate(path: &Path, secs: u64) {
        std::fs::File::options()
            .write(true)
            .open(path)
            .unwrap()
            .set_modified(at(secs))
            .unwrap();
    }

    fn browsers_from(sources: &[PathBuf]) -> Vec<Browser> {
        vec![Browser {
            profile_sources: sources.to_vec(),
            ..Browser::default()
        }]
    }

    #[test]
    fn the_installed_browsers_are_looked_for_again_only_once_they_are_stale() {
        let looked = Cell::new(0);
        let look = || {
            looked.set(looked.get() + 1);
            Vec::new()
        };
        let mut last = Remembered { at: None };
        let start = Instant::now();

        last.take(start, look);
        last.take(start + Duration::from_secs(1), look);
        assert_eq!(looked.get(), 1);

        last.take(start + FRESH, look);
        assert_eq!(looked.get(), 2);
    }

    #[test]
    fn sources_that_did_not_change_are_not_looked_at_again() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("Local State");
        write_dated(&source, 10);
        let sources = vec![source];
        let looked = Cell::new(0);
        let look = || {
            looked.set(looked.get() + 1);
            browsers_from(&sources)
        };
        let mut last = Remembered { at: None };
        let start = Instant::now();

        last.take(start, look);
        last.take(start + Duration::from_secs(1), look);
        last.take(start + Duration::from_secs(2), look);

        assert_eq!(looked.get(), 1);
    }

    #[test]
    fn a_source_written_again_makes_the_browsers_be_looked_for_once_more() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("Local State");
        write_dated(&source, 10);
        let sources = vec![source.clone()];
        let looked = Cell::new(0);
        let look = || {
            looked.set(looked.get() + 1);
            browsers_from(&sources)
        };
        let mut last = Remembered { at: None };
        let start = Instant::now();

        last.take(start, look);
        redate(&source, 20);
        last.take(start + Duration::from_secs(1), look);
        assert_eq!(looked.get(), 2);

        last.take(start + Duration::from_secs(2), look);
        assert_eq!(looked.get(), 2);
    }

    #[test]
    fn a_source_whose_date_moves_backwards_is_looked_at_again() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("Local State");
        write_dated(&source, 20);
        let sources = vec![source.clone()];
        let looked = Cell::new(0);
        let look = || {
            looked.set(looked.get() + 1);
            browsers_from(&sources)
        };
        let mut last = Remembered { at: None };
        let start = Instant::now();

        last.take(start, look);
        redate(&source, 10);
        last.take(start + Duration::from_secs(1), look);

        assert_eq!(looked.get(), 2);
    }

    #[test]
    fn a_source_that_is_deleted_is_looked_at_again() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("Local State");
        write_dated(&source, 10);
        let sources = vec![source.clone()];
        let looked = Cell::new(0);
        let look = || {
            looked.set(looked.get() + 1);
            browsers_from(&sources)
        };
        let mut last = Remembered { at: None };
        let start = Instant::now();

        last.take(start, look);
        std::fs::remove_file(&source).unwrap();
        last.take(start + Duration::from_secs(1), look);
        assert_eq!(looked.get(), 2);

        last.take(start + Duration::from_secs(2), look);
        assert_eq!(looked.get(), 2);
    }

    #[test]
    fn a_source_that_did_not_exist_and_appears_is_looked_at_again() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("Local State");
        let sources = vec![source.clone()];
        let looked = Cell::new(0);
        let look = || {
            looked.set(looked.get() + 1);
            browsers_from(&sources)
        };
        let mut last = Remembered { at: None };
        let start = Instant::now();

        last.take(start, look);
        last.take(start + Duration::from_secs(1), look);
        assert_eq!(looked.get(), 1);

        write_dated(&source, 10);
        last.take(start + Duration::from_secs(2), look);
        assert_eq!(looked.get(), 2);
    }

    #[test]
    fn only_the_wal_beside_a_sqlite_source_changing_is_looked_at_again() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("x.sqlite");
        let wal = dir.path().join("x.sqlite-wal");
        write_dated(&source, 10);
        write_dated(&wal, 10);
        let sources = vec![source.clone()];
        let looked = Cell::new(0);
        let look = || {
            looked.set(looked.get() + 1);
            browsers_from(&sources)
        };
        let mut last = Remembered { at: None };
        let start = Instant::now();

        last.take(start, look);
        redate(&wal, 20);
        last.take(start + Duration::from_secs(1), look);
        assert_eq!(looked.get(), 2);

        last.take(start + Duration::from_secs(2), look);
        assert_eq!(looked.get(), 2);
    }

    #[test]
    fn a_wal_that_appears_beside_a_sqlite_source_is_looked_at_again() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("x.sqlite");
        write_dated(&source, 10);
        let sources = vec![source.clone()];
        let looked = Cell::new(0);
        let look = || {
            looked.set(looked.get() + 1);
            browsers_from(&sources)
        };
        let mut last = Remembered { at: None };
        let start = Instant::now();

        last.take(start, look);
        write_dated(&dir.path().join("x.sqlite-wal"), 20);
        last.take(start + Duration::from_secs(1), look);

        assert_eq!(looked.get(), 2);
    }

    #[test]
    fn a_wal_beside_a_source_that_is_not_sqlite_is_ignored() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("Local State");
        let wal = dir.path().join("Local State-wal");
        write_dated(&source, 10);
        write_dated(&wal, 10);
        let sources = vec![source];
        let looked = Cell::new(0);
        let look = || {
            looked.set(looked.get() + 1);
            browsers_from(&sources)
        };
        let mut last = Remembered { at: None };
        let start = Instant::now();

        last.take(start, look);
        redate(&wal, 20);
        last.take(start + Duration::from_secs(1), look);
        std::fs::remove_file(&wal).unwrap();
        last.take(start + Duration::from_secs(2), look);

        assert_eq!(looked.get(), 1);
    }
}
