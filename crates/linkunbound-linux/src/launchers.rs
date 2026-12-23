use crate::detect::{base_name, resolved, running_program};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// Each starts many applications, and only the arguments say which one.
const SHARED_PROGRAMS: [&str; 2] = ["flatpak", "snap"];

static KNOWN: Mutex<Option<Known>> = Mutex::new(None);

/// What an installed desktop entry runs, and the `Icon=` it shows for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Launcher {
    program: String,
    bare: bool,
    browser: bool,
    icon: String,
}

impl Launcher {
    pub fn new(program: &str, args: &[String], browser: bool, icon: String) -> Self {
        let runs = running_program(program, args);
        let bare = if runs == program {
            args.is_empty()
        } else {
            args.last() == Some(&runs)
        };
        Self {
            program: runs,
            bare,
            browser,
            icon,
        }
    }

    /// A web app runs its browser with arguments and an icon that is not the browser's.
    fn speaks_for_the_program(&self) -> bool {
        self.bare || self.browser
    }

    fn rank(&self) -> (bool, bool) {
        (!self.bare, !self.browser)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Launchers {
    pub path: Vec<PathBuf>,
    pub entries: Vec<Launcher>,
}

impl Launchers {
    pub fn icon_of(&self, exe: &Path) -> Option<String> {
        let wanted = exe.canonicalize().ok()?;
        if is_shared(exe) {
            return None;
        }
        let by_path = |entry: &&Launcher| {
            resolved(&entry.program, &self.path).is_some_and(|program| program == exe)
        };
        let by_file = |entry: &&Launcher| {
            !is_shared(&wanted)
                && resolved(&entry.program, &self.path)
                    .and_then(|program| program.canonicalize().ok())
                    .is_some_and(|program| program == wanted)
        };
        agreed(self.entries.iter().filter(by_path))
            .or_else(|| agreed(self.entries.iter().filter(by_file)))
    }
}

/// The icon of the entries that run a program most plainly, unless they show different ones.
fn agreed<'a>(entries: impl Iterator<Item = &'a Launcher>) -> Option<String> {
    let entries: Vec<&Launcher> = entries
        .filter(|entry| entry.speaks_for_the_program())
        .collect();
    let plainest = entries.iter().map(|entry| entry.rank()).min()?;
    let mut icons = entries
        .iter()
        .filter(|entry| entry.rank() == plainest)
        .map(|entry| &entry.icon);
    let icon = icons.next()?;
    icons.all(|other| other == icon).then(|| icon.clone())
}

fn is_shared(program: &Path) -> bool {
    SHARED_PROGRAMS.contains(&base_name(&program.to_string_lossy()))
}

/// The answers outlive a scan that found the same entries, so opening the picker asks the disk once.
#[derive(Debug, Default)]
pub(crate) struct Known {
    launchers: Launchers,
    answers: HashMap<PathBuf, Option<String>>,
}

impl Known {
    pub fn learn(&mut self, launchers: Launchers) {
        if self.launchers != launchers {
            self.launchers = launchers;
            self.answers.clear();
        }
    }

    pub fn icon_of(&mut self, exe: &Path) -> Option<String> {
        if let Some(answer) = self.answers.get(exe) {
            return answer.clone();
        }
        // Its drive may not be mounted yet.
        if !exe.exists() {
            return None;
        }
        let answer = self.launchers.icon_of(exe);
        self.answers.insert(exe.to_path_buf(), answer.clone());
        answer
    }
}

pub(crate) fn remember(launchers: Launchers) {
    if let Ok(mut known) = KNOWN.lock() {
        known.get_or_insert_default().learn(launchers);
    }
}

/// The `Icon=` of the installed application that runs this program, from the last scan for browsers.
pub(crate) fn icon_of(exe: &Path) -> Option<String> {
    let mut known = KNOWN.lock().ok()?;
    known
        .get_or_insert_with(|| Known {
            launchers: crate::detect::launchers(),
            answers: HashMap::new(),
        })
        .icon_of(exe)
}

#[cfg(test)]
#[path = "tests/launchers.rs"]
mod tests;
