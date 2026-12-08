use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::report::redact;

pub const LOG: &str = "tabear.log";
pub const ROTATED: &str = "tabear.log.1";
/// The log of earlier versions, read as legacy and adopted at the resident's start.
pub const JOURNAL: &str = "errors.log";
pub const UP_TO: u64 = 1024 * 1024;
pub const LATEST: usize = 200;

const GONE: &str = "[…]";
const BOUNDS: &str = "\\/\"':(),;";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Level {
    Error,
    Warn,
    Note,
}

impl Level {
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Error => "ERROR",
            Self::Warn => "WARN",
            Self::Note => "NOTE",
        }
    }

    fn read(word: &str) -> Option<Self> {
        match word {
            "ERROR" => Some(Self::Error),
            "WARN" => Some(Self::Warn),
            "NOTE" => Some(Self::Note),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Resident,
    Settings,
}

impl Role {
    #[must_use]
    pub const fn letter(self) -> char {
        match self {
            Self::Resident => 'r',
            Self::Settings => 's',
        }
    }
}

pub const NO_ROLE: char = '?';

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub stamp: String,
    pub pid: Option<u32>,
    pub role: char,
    pub level: Level,
    pub area: String,
    pub text: String,
}

struct Kept {
    dir: fn() -> PathBuf,
    role: Role,
}

static KEPT: OnceLock<Kept> = OnceLock::new();

/// The folder is asked for on every line: the resident moves the data home after this.
pub fn keep(dir: fn() -> PathBuf, role: Role) {
    let _ = KEPT.set(Kept { dir, role });
}

fn role() -> char {
    KEPT.get().map_or(NO_ROLE, |kept| kept.role.letter())
}

#[must_use]
pub fn kept_dir() -> Option<PathBuf> {
    KEPT.get().map(|kept| (kept.dir)())
}

pub fn note(dir: &Path, area: &'static str, what: &str) {
    written(dir, Level::Error, area, what);
}

pub fn warn(dir: &Path, area: &'static str, what: &str) {
    written(dir, Level::Warn, area, what);
}

pub fn routine(dir: &Path, area: &'static str, what: &str) {
    written(dir, Level::Note, area, what);
}

pub(crate) fn written(dir: &Path, level: Level, area: &'static str, what: &str) {
    let line = line_for(
        SystemTime::now(),
        std::process::id(),
        role(),
        level,
        area,
        what,
    );
    appended(dir, &line);
}

pub(crate) fn line_for(
    at: SystemTime,
    pid: u32,
    role: char,
    level: Level,
    area: &str,
    what: &str,
) -> String {
    format!(
        "{} {pid} {role} {} [{area}] {}\n",
        stamp(at),
        level.word(),
        scrubbed(what, &homes())
    )
}

fn homes() -> Vec<String> {
    ["USERPROFILE", "HOME"]
        .iter()
        .filter_map(|key| std::env::var(key).ok())
        .collect()
}

/// One write per line, so two programs appending at once never interleave inside one.
fn appended(dir: &Path, line: &str) {
    let _ = std::fs::create_dir_all(dir);
    let path = dir.join(LOG);
    if std::fs::metadata(&path).is_ok_and(|meta| meta.len() >= UP_TO) {
        let _ = std::fs::rename(&path, dir.join(ROTATED));
    }
    let mut options = std::fs::OpenOptions::new();
    options.create(true).append(true);
    if let Ok(mut file) = options.open(&path) {
        let _ = file.write_all(line.as_bytes());
    }
}

/// Older than anything in the new log: it takes the place of the oldest file missing.
pub fn adopt_the_old_log(dir: &Path) {
    let old = dir.join(JOURNAL);
    if !old.is_file() {
        return;
    }
    for instead in [LOG, ROTATED] {
        let new = dir.join(instead);
        if !new.exists() {
            let _ = std::fs::rename(&old, &new);
            return;
        }
    }
    let _ = std::fs::remove_file(&old);
}

/// The latest lines only, as the old log kept them; [`entries`] reads all of it.
#[must_use]
pub fn journal(dir: &Path) -> Vec<String> {
    let mut lines = all_lines(dir);
    lines.drain(..lines.len().saturating_sub(LATEST));
    lines
}

fn all_lines(dir: &Path) -> Vec<String> {
    [ROTATED, JOURNAL, LOG]
        .iter()
        .flat_map(|name| lines_of(&dir.join(name)))
        .collect()
}

/// An unreadable line is kept whole in `text`, with an empty `area`.
#[must_use]
pub fn entries(dir: &Path) -> Vec<Entry> {
    all_lines(dir).iter().map(|line| entry(line)).collect()
}

fn lines_of(path: &Path) -> Vec<String> {
    std::fs::read(path)
        .map(|bytes| {
            String::from_utf8_lossy(&bytes)
                .lines()
                .filter(|line| !line.trim().is_empty())
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

#[must_use]
pub fn entry(line: &str) -> Entry {
    read_entry(line).unwrap_or_else(|| Entry {
        stamp: String::new(),
        pid: None,
        role: NO_ROLE,
        level: Level::Error,
        area: String::new(),
        text: line.to_owned(),
    })
}

fn read_entry(line: &str) -> Option<Entry> {
    let (stamp, rest) = line.split_once(' ')?;
    if !looks_like_a_stamp(stamp) {
        return None;
    }
    if rest.starts_with('[') {
        let (area, text) = area_and_text(rest)?;
        return Some(Entry {
            stamp: stamp.to_owned(),
            pid: None,
            role: NO_ROLE,
            level: Level::Error,
            area,
            text,
        });
    }
    let mut parts = rest.splitn(4, ' ');
    let pid = parts.next()?.parse::<u32>().ok()?;
    let mut role = parts.next()?.chars();
    let (Some(role), None) = (role.next(), role.next()) else {
        return None;
    };
    let level = Level::read(parts.next()?)?;
    let (area, text) = area_and_text(parts.next()?)?;
    Some(Entry {
        stamp: stamp.to_owned(),
        pid: Some(pid),
        role,
        level,
        area,
        text,
    })
}

fn area_and_text(rest: &str) -> Option<(String, String)> {
    let rest = rest.strip_prefix('[')?;
    let (area, text) = rest.split_once(']')?;
    if area.contains(' ') {
        return None;
    }
    Some((
        area.to_owned(),
        text.strip_prefix(' ').unwrap_or(text).to_owned(),
    ))
}

fn looks_like_a_stamp(word: &str) -> bool {
    word.len() == 20
        && word.ends_with('Z')
        && word.as_bytes()[10] == b'T'
        && word.starts_with(|c: char| c.is_ascii_digit())
}

#[must_use]
pub fn scrubbed(text: &str, homes: &[String]) -> String {
    let mut flat = text.replace(['\r', '\n'], " ");
    let mut homes: Vec<&String> = homes.iter().filter(|home| home.len() > 3).collect();
    homes.sort_by_key(|home| std::cmp::Reverse(home.len()));
    for home in homes {
        flat = replaced_ignoring_case(&flat, home, "~");
        flat = replaced_ignoring_case(&flat, &home.replace('\\', "/"), "~");
    }
    for marker in [r"\users\", "/users/", "/home/"] {
        flat = owner_hidden(&flat, marker);
    }
    flat.split(' ')
        .map(|word| {
            let bare = word.trim_matches(|c: char| "\"'()<>[],;`".contains(c));
            if bare.contains("://") {
                word.replace(bare, &redact(bare, GONE))
            } else if looks_like_an_address(bare) {
                word.replace(bare, GONE)
            } else {
                word.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn looks_like_an_address(word: &str) -> bool {
    if word.to_ascii_lowercase().starts_with("www.") {
        return true;
    }
    let Some((scheme, rest)) = word.split_once(':') else {
        return false;
    };
    scheme.len() > 1
        && scheme.starts_with(|c: char| c.is_ascii_alphabetic())
        && scheme
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "+.-".contains(c))
        && rest.chars().next().is_some_and(|c| !"\\/: ".contains(c))
}

fn owner_hidden(text: &str, marker: &str) -> String {
    let lower = text.to_ascii_lowercase();
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    while let Some(found) = lower[at..].find(marker) {
        let after = at + found + marker.len();
        out.push_str(&text[at..after]);
        let end = text[after..]
            .find(|c: char| BOUNDS.contains(c))
            .map_or(text.len(), |end| after + end);
        let owner = after + text[after..end].trim_end().len();
        if owner > after {
            out.push('…');
        }
        at = owner;
    }
    out.push_str(&text[at..]);
    out
}

fn replaced_ignoring_case(text: &str, what: &str, with: &str) -> String {
    let lower = text.to_ascii_lowercase();
    let wanted = what.to_ascii_lowercase();
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    while let Some(found) = lower[at..].find(&wanted) {
        let end = at + found + wanted.len();
        let whole = text[end..]
            .chars()
            .next()
            .is_none_or(|c| c.is_whitespace() || BOUNDS.contains(c));
        out.push_str(&text[at..at + found]);
        out.push_str(if whole { with } else { &text[at + found..end] });
        at = end;
    }
    out.push_str(&text[at..]);
    out
}

fn stamp(when: SystemTime) -> String {
    let seconds = when
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    let days = i64::try_from(seconds / 86_400).unwrap_or(0);
    let rest = seconds % 86_400;
    let (year, month, day) = civil(days);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        rest / 3600,
        rest % 3600 / 60,
        rest % 60
    )
}

fn civil(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = u32::try_from(doy - (153 * mp + 2) / 5 + 1).unwrap_or(1);
    let month = u32::try_from(if mp < 10 { mp + 3 } else { mp - 9 }).unwrap_or(1);
    let year = yoe + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

#[cfg(test)]
mod tests {
    use super::{
        JOURNAL, LATEST, LOG, Level, NO_ROLE, ROTATED, UP_TO, adopt_the_old_log, entries, entry,
        line_for, note, routine, scrubbed, stamp, warn,
    };
    use std::time::{Duration, UNIX_EPOCH};

    fn ana() -> Vec<String> {
        vec![r"C:\Users\Ana".to_owned()]
    }

    #[test]
    fn a_link_keeps_only_its_host_and_the_home_folder_loses_its_owner() {
        let said = scrubbed(
            r#"launch of "C:\Users\Ana\AppData\Local\Chrome\chrome.exe" for https://intranet.corp/sueldos?id=4 refused"#,
            &ana(),
        );
        assert!(!said.contains("Ana"), "{said}");
        assert!(!said.contains("sueldos"), "{said}");
        assert!(
            said.contains(r"~\AppData\Local\Chrome\chrome.exe"),
            "{said}"
        );
        assert!(said.contains("https://intranet.corp/…"), "{said}");
    }

    #[test]
    fn the_home_folder_is_found_whatever_its_case_or_slashes() {
        assert_eq!(
            scrubbed(r"c:\users\ANA\x.json unreadable", &ana()),
            r"~\x.json unreadable"
        );
        assert_eq!(
            scrubbed("C:/Users/Ana/x.json unreadable", &ana()),
            "~/x.json unreadable"
        );
    }

    #[test]
    fn an_owner_the_home_does_not_name_is_hidden_all_the_same() {
        for (path, kept) in [
            (r"D:\Users\Bea\rules.json", r"D:\Users\…\rules.json"),
            (r"C:\Users\BEA~1\rules.json", r"C:\Users\…\rules.json"),
            ("/Users/bea/Library/x", "/Users/…/Library/x"),
            ("/home/bea/.config/x", "/home/…/.config/x"),
            (r"D:\Users\Ana Maria\rules.json", r"D:\Users\…\rules.json"),
            (r#""C:\Users\Ana Maria" missing"#, r#""C:\Users\…" missing"#),
            (
                r"cannot create C:\Users\Bea (os error 5)",
                r"cannot create C:\Users\… (os error 5)",
            ),
            (r"C:\Users\Bea: access denied", r"C:\Users\…: access denied"),
        ] {
            assert_eq!(scrubbed(path, &[]), kept);
        }
    }

    #[test]
    fn an_address_without_slashes_is_cut_too() {
        let said = scrubbed(
            "open mailto:ana@corp.com and www.x.com/secret?a=1 and file:C:/x failed",
            &[],
        );
        assert!(!said.contains("ana@corp.com"), "{said}");
        assert!(!said.contains("secret"), "{said}");
        assert!(!said.contains("file:C"), "{said}");
        assert_eq!(
            scrubbed(r"firefox: the browser would not start (C:\x)", &[]),
            r"firefox: the browser would not start (C:\x)"
        );
    }

    #[test]
    fn another_account_that_starts_like_the_home_is_not_taken_for_it() {
        assert_eq!(
            scrubbed(r"C:\Users\Anabel\rules.json unreadable", &ana()),
            r"C:\Users\…\rules.json unreadable"
        );
        assert_eq!(scrubbed(r"C:\Users\Ana unreadable", &ana()), "~ unreadable");
    }

    #[test]
    fn the_tilde_stands_for_the_home_folder_and_nothing_else() {
        let said = scrubbed(r"C:\Users\Ana\AppData\Local\LinkUnbound\rules.json", &ana());
        assert_eq!(said, r"~\AppData\Local\LinkUnbound\rules.json");
    }

    #[test]
    fn a_line_break_cannot_forge_another_entry() {
        let said = scrubbed("first\n2026-01-01T00:00:00Z [rules] forged", &[]);
        assert!(!said.contains('\n'));
    }

    #[test]
    fn dates_are_written_in_utc_the_way_people_read_them() {
        assert_eq!(stamp(UNIX_EPOCH), "1970-01-01T00:00:00Z");
        assert_eq!(
            stamp(UNIX_EPOCH + Duration::from_secs(1_791_158_400 + 3_661)),
            "2026-10-05T01:01:01Z"
        );
        assert_eq!(
            stamp(UNIX_EPOCH + Duration::from_secs(951_782_400)),
            "2000-02-29T00:00:00Z"
        );
    }

    #[test]
    fn a_line_is_appended_whole_and_read_back_as_it_was_written() {
        let dir = tempfile::tempdir().expect("a scratch folder");
        note(dir.path(), "launch", "firefox: the browser would not start");
        warn(dir.path(), "slow", "starting a browser took 1200 ms");
        let read = entries(dir.path());
        assert_eq!(read.len(), 2);
        assert_eq!(read[0].level, Level::Error);
        assert_eq!(read[0].area, "launch");
        assert_eq!(read[0].text, "firefox: the browser would not start");
        assert_eq!(read[0].pid, Some(std::process::id()));
        assert_eq!(read[1].level, Level::Warn);
    }

    #[test]
    fn a_full_log_moves_aside_and_the_next_line_starts_a_new_one() {
        let dir = tempfile::tempdir().expect("a scratch folder");
        std::fs::write(
            dir.path().join(LOG),
            vec![b'x'; usize::try_from(UP_TO).unwrap_or(0)],
        )
        .expect("a full log");
        routine(dir.path(), "run", "started 2.18.0");
        assert_eq!(
            std::fs::metadata(dir.path().join(ROTATED))
                .map(|m| m.len())
                .ok(),
            Some(UP_TO)
        );
        let fresh = std::fs::read_to_string(dir.path().join(LOG)).expect("a new log");
        assert_eq!(fresh.lines().count(), 1, "{fresh}");
    }

    #[test]
    fn the_old_log_is_read_as_errors_without_pid_or_role_and_then_adopted() {
        let dir = tempfile::tempdir().expect("a scratch folder");
        std::fs::write(
            dir.path().join(JOURNAL),
            "2026-10-05T01:01:01Z [rules] rules.json unreadable
not a line at all
",
        )
        .expect("an old log");
        let read = entries(dir.path());
        assert_eq!(read[0].role, NO_ROLE);
        assert_eq!(read[0].pid, None);
        assert_eq!(read[0].level, Level::Error);
        assert_eq!(read[0].area, "rules");
        assert_eq!(read[0].text, "rules.json unreadable");
        assert_eq!(read[1].area, "");
        assert_eq!(read[1].text, "not a line at all");

        adopt_the_old_log(dir.path());
        assert!(!dir.path().join(JOURNAL).exists());
        assert_eq!(entries(dir.path()), read);
    }

    #[test]
    fn a_line_parses_back_to_its_parts() {
        let line = line_for(UNIX_EPOCH, 42, 'r', Level::Note, "run", "started 2.18.0");
        assert_eq!(
            line,
            "1970-01-01T00:00:00Z 42 r NOTE [run] started 2.18.0
"
        );
        let read = entry(line.trim_end());
        assert_eq!(read.stamp, "1970-01-01T00:00:00Z");
        assert_eq!(read.pid, Some(42));
        assert_eq!(read.role, 'r');
        assert_eq!(read.level, Level::Note);
        assert_eq!(read.area, "run");
        assert_eq!(read.text, "started 2.18.0");
    }

    #[test]
    fn an_old_line_without_pid_is_read_as_an_error_of_unknown_role() {
        let read = entry("2026-10-05T01:01:01Z [rules] rules.json unreadable");
        assert_eq!(
            (read.pid, read.role, read.level),
            (None, NO_ROLE, Level::Error)
        );
        assert_eq!(read.area, "rules");
        assert_eq!(read.text, "rules.json unreadable");
    }

    #[test]
    fn a_line_with_a_bad_part_is_kept_whole_and_unread() {
        for line in [
            "2026-10-05T01:01:01Z x r NOTE [run] started",
            "2026-10-05T01:01:01Z -4 r NOTE [run] started",
            "2026-10-05T01:01:01Z 42 rr NOTE [run] started",
            "2026-10-05T01:01:01Z 42 r LOUD [run] started",
            "2026-10-05T01:01:01Z 42 r NOTE [two words] started",
            "2026-10-05T01:01:01Z 42 r NOTE run started",
            "2026-10-05T01:01:01Z [two words] started",
            "2026-10-05 01:01:01Z 42 r NOTE [run] started",
            "2026-10-05T01:01:01Z",
            "",
        ] {
            let read = entry(line);
            assert_eq!(read.area, "", "{line}");
            assert_eq!(read.text, line, "{line}");
            assert_eq!(read.pid, None, "{line}");
            assert_eq!(read.role, NO_ROLE, "{line}");
            assert_eq!(read.level, Level::Error, "{line}");
        }
    }

    #[test]
    fn two_writers_never_mix_the_halves_of_their_lines() {
        let dir = tempfile::tempdir().expect("a scratch folder");
        let long = "z".repeat(600);
        std::thread::scope(|scope| {
            for who in ["alpha", "beta"] {
                let long = &long;
                let path = dir.path();
                scope.spawn(move || {
                    for n in 0..400 {
                        note(path, "launch", &format!("{who} {n} {long}"));
                    }
                });
            }
        });
        let read = entries(dir.path());
        assert_eq!(read.len(), 800);
        for one in read {
            assert_eq!(one.area, "launch", "{}", one.text);
            assert_eq!(one.level, Level::Error);
            assert!(one.text.ends_with(&long), "{}", one.text);
        }
    }

    #[test]
    fn nothing_that_identifies_the_person_reaches_the_log_file() {
        let dir = tempfile::tempdir().expect("a scratch folder");
        let home = std::env::var("USERPROFILE")
            .or_else(|_| std::env::var("HOME"))
            .unwrap_or_default();
        let texts = [
            "open https://canary-host.example/secret-path?token=CANARY123 failed".to_owned(),
            r"cannot read C:\Users\CanaryUser\Documents\x.txt".to_owned(),
            "cannot read /Users/canaryuser/Documents/x.txt".to_owned(),
            "cannot read /home/canaryuser/x.txt".to_owned(),
            "open mailto:canary@example.com failed".to_owned(),
            format!(r#"cannot read "{home}\Documents\x.txt""#),
        ];
        for text in &texts {
            note(dir.path(), "launch", text);
            warn(dir.path(), "slow", text);
            routine(dir.path(), "run", text);
        }
        let raw = std::fs::read_to_string(dir.path().join(LOG)).expect("the log");
        assert_eq!(raw.lines().count(), texts.len() * 3);
        for secret in [
            "secret-path",
            "CANARY123",
            "CanaryUser",
            "canaryuser",
            "canary@example.com",
        ] {
            assert!(!raw.contains(secret), "{secret} in {raw}");
        }
        assert!(
            home.len() < 4
                || !raw
                    .to_ascii_lowercase()
                    .contains(&home.to_ascii_lowercase()),
            "{raw}"
        );
        for one in entries(dir.path()) {
            assert!(one.pid.is_some(), "{}", one.text);
        }
    }

    #[test]
    fn the_old_report_still_gets_only_the_latest_lines() {
        let dir = tempfile::tempdir().expect("a scratch folder");
        for at in 0..LATEST + 5 {
            routine(dir.path(), "run", &format!("entry {at}"));
        }
        let latest = super::journal(dir.path());
        assert_eq!(latest.len(), LATEST);
        assert!(latest[0].ends_with("entry 5"), "{}", latest[0]);
        assert_eq!(entries(dir.path()).len(), LATEST + 5);
    }
}
