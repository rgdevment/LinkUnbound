use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::journal::{Level, written};
use crate::store::{renamed_with_patience, written_through};

pub const RUNS: &str = "runs.json";

pub const STARTED: &str = "started";
pub const WITHOUT_GOODBYE: &str = "the run before this one ended without saying goodbye";
pub const UPDATED: &str = "tabear was updated from";
pub const DEAF: &str = "nobody could reach the resident, so it left";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Runs {
    pub version: String,
    pub started_ms: i64,
    pub ended: bool,
    pub updated_from: Option<String>,
    pub updated_ms: Option<i64>,
}

#[must_use]
pub fn runs(dir: &Path) -> Option<Runs> {
    serde_json::from_slice(&std::fs::read(dir.join(RUNS)).ok()?).ok()
}

/// Synced before returning: at the end of a session the system takes the process right after.
fn kept(dir: &Path, runs: &Runs) {
    let Ok(text) = serde_json::to_string_pretty(runs) else {
        return;
    };
    let _ = std::fs::create_dir_all(dir);
    let staged = dir.join(format!("{RUNS}.{}.tmp", std::process::id()));
    if written_through(&staged, &text).is_err()
        || renamed_with_patience(&staged, &dir.join(RUNS)).is_err()
    {
        let _ = std::fs::remove_file(&staged);
    }
}

#[must_use]
pub fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| {
            i64::try_from(since.as_millis()).unwrap_or(i64::MAX)
        })
}

pub fn run_started(dir: &Path, version: &str) {
    let (runs, said) = next(runs(dir).as_ref(), version, now_ms());
    for (level, line) in said {
        written(dir, level, "run", &line);
    }
    kept(dir, &runs);
}

pub fn run_ended(dir: &Path) {
    if let Some(mut runs) = runs(dir) {
        runs.ended = true;
        kept(dir, &runs);
    }
}

/// The installer ends the old copy with `TerminateProcess`, so an update stands for its goodbye.
#[must_use]
pub fn next(before: Option<&Runs>, version: &str, now_ms: i64) -> (Runs, Vec<(Level, String)>) {
    let mut said = vec![(Level::Note, format!("{STARTED} {version}"))];
    let mut runs = before.cloned().unwrap_or_default();
    if let Some(before) = before {
        let updated = !before.version.is_empty() && before.version != version;
        if updated {
            said.push((
                Level::Note,
                format!("{UPDATED} {} to {version}", before.version),
            ));
            runs.updated_from = Some(before.version.clone());
            runs.updated_ms = Some(now_ms);
        } else if !before.ended {
            said.push((Level::Warn, WITHOUT_GOODBYE.to_owned()));
        }
    }
    runs.version = version.to_owned();
    runs.started_ms = now_ms;
    runs.ended = false;
    (runs, said)
}

#[cfg(test)]
mod tests {
    use super::{Runs, UPDATED, WITHOUT_GOODBYE, next, run_ended, run_started, runs};
    use crate::journal::{Level, entries};

    fn ran(version: &str, ended: bool) -> Runs {
        Runs {
            version: version.to_owned(),
            started_ms: 1,
            ended,
            ..Runs::default()
        }
    }

    #[test]
    fn a_first_run_only_says_it_started() {
        let (runs, said) = next(None, "2.18.0", 5);
        assert_eq!(said, vec![(Level::Note, "started 2.18.0".to_owned())]);
        assert!(!runs.ended);
        assert_eq!(runs.started_ms, 5);
    }

    #[test]
    fn a_run_that_never_said_goodbye_is_told_on_the_next_start() {
        let (_, said) = next(Some(&ran("2.18.0", false)), "2.18.0", 5);
        assert!(said.contains(&(Level::Warn, WITHOUT_GOODBYE.to_owned())));
        let (_, said) = next(Some(&ran("2.18.0", true)), "2.18.0", 5);
        assert_eq!(said.len(), 1, "{said:?}");
    }

    #[test]
    fn an_update_is_the_goodbye_the_installer_did_not_let_it_say() {
        let (runs, said) = next(Some(&ran("2.17.0", false)), "2.18.0", 9);
        assert!(said.contains(&(Level::Note, format!("{UPDATED} 2.17.0 to 2.18.0"))));
        assert!(!said.iter().any(|(_, line)| line == WITHOUT_GOODBYE));
        assert_eq!(runs.updated_from.as_deref(), Some("2.17.0"));
        assert_eq!(runs.updated_ms, Some(9));
    }

    #[test]
    fn a_run_ended_on_disk_is_not_called_abrupt_on_the_next_start() {
        let dir = tempfile::tempdir().expect("a scratch folder");
        run_started(dir.path(), "2.18.0");
        run_ended(dir.path());
        assert!(runs(dir.path()).is_some_and(|runs| runs.ended));
        run_started(dir.path(), "2.18.0");
        let abrupt = |dir: &std::path::Path| {
            entries(dir)
                .iter()
                .any(|entry| entry.area == "run" && entry.text == WITHOUT_GOODBYE)
        };
        assert!(!abrupt(dir.path()));
        run_started(dir.path(), "2.18.0");
        assert!(abrupt(dir.path()));
    }
}
