//! The report a person pastes into an issue: one plain text, always in English, that opens with a
//! line per topic, then groups what went wrong, then ends with the last lines of the log. Preview,
//! Copy and Save all take it from [`compose`], so the three never tell different stories.

use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use crate::journal::scrubbed;
use crate::prefs::{Locale, Theme};
use crate::{Preferences, RuleSet, Scope};

pub const FORMAT: &str = "tabear report, format 1";
/// What a GitHub issue body takes, in characters.
pub const ISSUE_LIMIT: usize = 65_536;
/// Below the issue's limit, so the form's own fields still fit beside the report.
pub const BUDGET: usize = 60_000;
const FIELD: usize = 120;
const LINE: usize = 300;
const PANIC_LINE: usize = 1_000;
const RULES_SHOWN: usize = 50;
const GROUPS_SHOWN: usize = 40;
const TAIL: usize = 150;
const READ_UP_TO: u64 = 2 * 1024 * 1024;
const DAY: u64 = 86_400;
const GONE: &str = "[redacted]";
/// Oldest first: the 1.x-era journal, then the rotated log, then the live one.
const LOGS: [&str; 3] = ["errors.log", "tabear.log.1", "tabear.log"];
/// What the resident writes under `[run]` when the run before it never closed.
pub const WITHOUT_GOODBYE: &str = "without saying goodbye";

/// A report is meant to be pasted into a public issue, so nothing that names a
/// place the user has been may survive it: the host stays, the rest goes.
#[must_use]
pub fn redact(url: &str, instead: &str) -> String {
    // Parsed, not split on `/`: a browser reads `\` as a separator too, and a path written with
    // backslashes rode along whole as part of the host.
    let Ok(parsed) = url::Url::parse(url) else {
        return instead.to_owned();
    };
    let Some(host) = parsed.host_str() else {
        return instead.to_owned();
    };
    let at = match parsed.port() {
        Some(port) => format!("{}://{host}:{port}", parsed.scheme()),
        None => format!("{}://{host}", parsed.scheme()),
    };
    let goes_further =
        parsed.path() != "/" || parsed.query().is_some() || parsed.fragment().is_some();
    if goes_further {
        format!("{at}/…")
    } else {
        at
    }
}

/// What the app gathered about itself and the machine, already in English.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Facts {
    pub version: String,
    pub channel: String,
    pub system: String,
    pub runtime: String,
    pub up: Option<String>,
    pub last_update: Option<String>,
    pub data: String,
    pub registration: String,
    pub browsers: Vec<String>,
    /// Seconds since the epoch, so "the last 24 h" is the report's and not the test's clock.
    pub now: u64,
}

/// What must never reach the report: the home folders, the account name and a data folder of
/// the build's own, which names the package and sometimes the person.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Veil {
    pub homes: Vec<String>,
    pub user: Option<String>,
    pub data: Option<String>,
}

impl Veil {
    /// The veil of whoever runs this, with `data` hidden when it is not the usual folder.
    #[must_use]
    pub fn of_this_account(data: Option<&Path>) -> Self {
        Self {
            homes: ["USERPROFILE", "HOME"]
                .iter()
                .filter_map(|key| std::env::var(key).ok())
                .collect(),
            user: std::env::var("USERNAME")
                .or_else(|_| std::env::var("USER"))
                .ok(),
            data: data.map(|dir| dir.to_string_lossy().into_owned()),
        }
    }

    /// One line, at most `max` characters, with nothing that names the person or where they keep
    /// things.
    #[must_use]
    pub fn text(&self, said: &str, max: usize) -> String {
        let mut out = flat(said);
        if let Some(data) = self.data.as_deref().filter(|it| it.len() > 3) {
            out = swap(&out, data, "<data>", false);
            out = swap(&out, &data.replace('\\', "/"), "<data>", false);
        }
        out = scrubbed(&out, &self.homes);
        if let Some(user) = self.user.as_deref().filter(|it| it.chars().count() > 1) {
            out = swap(&out, user, "<user>", true);
        }
        cut(&out, max)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Error,
    Warn,
    Note,
}

impl Level {
    const fn word(self) -> &'static str {
        match self {
            Self::Error => "ERROR",
            Self::Warn => "WARN",
            Self::Note => "NOTE",
        }
    }
}

/// One line of the log, read by the contract: `<stamp> <pid> <role> <LEVEL> [area] <text>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub stamp: String,
    pub at: u64,
    pub pid: Option<u32>,
    /// `r` the resident, `s` the settings window, `?` a line from before roles were written.
    pub role: char,
    pub level: Level,
    pub area: String,
    pub text: String,
}

/// The log's lines from oldest to newest. Lines that do not follow either shape are left out.
///
/// The only place that knows how the log is laid out on disk, until the journal reads its own.
#[must_use]
pub fn entries_in(dir: &Path) -> Vec<Entry> {
    let mut all: Vec<Entry> = LOGS
        .iter()
        .filter_map(|name| tail_of(&dir.join(name), READ_UP_TO))
        .flat_map(|text| text.lines().filter_map(parsed).collect::<Vec<_>>())
        .collect();
    all.sort_by_key(|entry| entry.at);
    all
}

/// Both shapes: the contract's, and the older `<stamp> [area] text`, which only held errors.
#[must_use]
pub fn parsed(line: &str) -> Option<Entry> {
    let (stamp, rest) = line.split_once(' ')?;
    let at = secs_of(stamp)?;
    let rest = rest.trim_start();
    if rest.starts_with('[') {
        let (area, text) = bracketed(rest)?;
        return Some(Entry {
            stamp: stamp.to_owned(),
            at,
            pid: None,
            role: '?',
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
    let level = match parts.next()? {
        "ERROR" => Level::Error,
        "WARN" => Level::Warn,
        "NOTE" => Level::Note,
        _ => return None,
    };
    let (area, text) = bracketed(parts.next()?)?;
    Some(Entry {
        stamp: stamp.to_owned(),
        at,
        pid: Some(pid),
        role,
        level,
        area,
        text,
    })
}

fn bracketed(rest: &str) -> Option<(String, String)> {
    let inside = rest.strip_prefix('[')?;
    let (area, text) = inside.split_once(']')?;
    Some((area.to_owned(), text.trim_start().to_owned()))
}

/// `YYYY-MM-DDTHH:MM:SS`, with or without fractions, ending in `Z`.
#[must_use]
pub fn secs_of(stamp: &str) -> Option<u64> {
    let stamp = stamp.strip_suffix('Z')?;
    let (date, time) = stamp.split_once('T')?;
    // The stamp is printed as it was read, so it holds digits and its separators and nothing else.
    let (time, fraction) = time.split_once('.').unwrap_or((time, "0"));
    if fraction.is_empty() || !fraction.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let date: Vec<&str> = date.split('-').collect();
    let time: Vec<&str> = time.split(':').collect();
    let ([year, month, day], [hour, minute, second]) = (date.as_slice(), time.as_slice()) else {
        return None;
    };
    let digits = |part: &&str| !part.is_empty() && part.chars().all(|c| c.is_ascii_digit());
    if ![year, month, day, hour, minute, second]
        .iter()
        .all(|part| digits(part))
    {
        return None;
    }
    let (year, month, day) = (
        year.parse::<i64>().ok()?,
        month.parse::<i64>().ok()?,
        day.parse::<i64>().ok()?,
    );
    let (hour, minute, second) = (
        hour.parse::<u64>().ok()?,
        minute.parse::<u64>().ok()?,
        second.parse::<u64>().ok()?,
    );
    if !(1..=12).contains(&month)
        || !(1..=31).contains(&day)
        || hour > 23
        || minute > 59
        || second > 60
    {
        return None;
    }
    let days = u64::try_from(days_from_civil(year, month, day)).ok()?;
    Some(days * DAY + hour * 3_600 + minute * 60 + second)
}

fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let yoe = year.rem_euclid(400);
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// The day a moment falls on, `YYYY-MM-DD` in UTC, for the saved file's name.
#[must_use]
pub fn day_of(secs: u64) -> String {
    let z = i64::try_from(secs / DAY).unwrap_or(0) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

fn tail_of(path: &Path, up_to: u64) -> Option<String> {
    let mut file = std::fs::File::open(path).ok()?;
    let size = file.metadata().ok()?.len();
    let from = size.saturating_sub(up_to);
    file.seek(SeekFrom::Start(from)).ok()?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).ok()?;
    let text = String::from_utf8_lossy(&bytes);
    let whole = if from > 0 {
        text.split_once('\n').map_or("", |(_, rest)| rest)
    } else {
        &text
    };
    Some(whole.to_owned())
}

/// The whole report. Pure: what it says comes from its arguments alone.
#[must_use]
pub fn compose(
    facts: &Facts,
    rules: &RuleSet,
    prefs: &Preferences,
    entries: &[Entry],
    veil: &Veil,
) -> String {
    let seen: Vec<Entry> = entries
        .iter()
        .map(|entry| Entry {
            area: area_of(&entry.area),
            text: veil.text(
                &entry.text,
                if entry.area == "panic" {
                    PANIC_LINE
                } else {
                    LINE
                },
            ),
            ..entry.clone()
        })
        .collect();
    let since = facts.now.saturating_sub(DAY);

    let mut head = String::new();
    let mut line = |key: &str, value: &str| {
        head.push_str(key);
        head.push_str(": ");
        head.push_str(value);
        head.push('\n');
    };
    line(
        "app",
        &cut(
            &flat(&format!("{} · {}", facts.version, facts.channel)),
            FIELD,
        ),
    );
    line("system", &cut(&flat(&facts.system), FIELD));
    line("runtime", &cut(&flat(&facts.runtime), FIELD));
    line("up", facts.up.as_deref().unwrap_or("not recorded"));
    line(
        "last update",
        &facts
            .last_update
            .as_deref()
            .map_or_else(|| "not recorded".to_owned(), |it| veil.text(it, FIELD)),
    );
    line("data", &veil.text(&facts.data, FIELD));
    line("registration", &cut(&flat(&facts.registration), LINE));
    let browsers = if facts.browsers.is_empty() {
        "none found".to_owned()
    } else {
        let named: Vec<String> = facts.browsers.iter().map(|b| veil.text(b, 40)).collect();
        cut(&named.join(", "), LINE)
    };
    line("browsers", &browsers);
    line("settings", &settings(prefs, veil));
    line("rules", &rules.rules.len().to_string());
    for rule in rules.rules.iter().take(RULES_SHOWN) {
        head.push_str("  - ");
        head.push_str(&described(rule, veil));
        head.push('\n');
    }
    if rules.rules.len() > RULES_SHOWN {
        head.push_str(&format!("  ({} more)\n", rules.rules.len() - RULES_SHOWN));
    }
    head.push_str(&format!("last 24 h: {}\n", day_said(&seen, since)));
    let last_panic = seen
        .iter()
        .rev()
        .find(|entry| entry.area == "panic")
        .map_or_else(|| "none".to_owned(), |e| format!("{} {}", e.stamp, e.text));
    head.push_str(&format!("last panic: {last_panic}\n"));

    let groups = grouped(&seen, since);
    let tail = fold(&seen);
    fitted(&head, &groups, &tail)
}

/// The report's parts put together, dropping the oldest lines first until it fits the budget.
fn fitted(head: &str, groups: &[String], tail: &[String]) -> String {
    let mut shown_groups = groups.len().min(GROUPS_SHOWN);
    let mut from = after_notes(tail, tail.len().saturating_sub(TAIL));
    loop {
        let kept = &groups[..shown_groups];
        let mut out = format!("{FORMAT}\n{head}\nwhat went wrong\n");
        if kept.is_empty() {
            out.push_str("  nothing\n");
        }
        for group in kept {
            out.push_str("  ");
            out.push_str(group);
            out.push('\n');
        }
        let hidden = groups.len().saturating_sub(shown_groups);
        if hidden > 0 {
            out.push_str(&format!("  ({hidden} more kinds)\n"));
        }
        out.push_str("\nlast lines\n");
        let shown = &tail[from..];
        if shown.is_empty() {
            out.push_str("  none\n");
        }
        for line in shown {
            out.push_str(line);
            out.push('\n');
        }
        if out.chars().count() <= BUDGET {
            return out;
        }
        if from < tail.len() {
            from = after_notes(tail, from + 1);
        } else if shown_groups > 0 {
            shown_groups -= 1;
        } else {
            return out.chars().take(BUDGET).collect();
        }
    }
}

/// A fold note means nothing without the line it follows, so the tail never opens with one.
fn after_notes(tail: &[String], mut from: usize) -> usize {
    while tail.get(from).is_some_and(|line| line.starts_with("  (")) {
        from += 1;
    }
    from
}

fn day_said(seen: &[Entry], since: u64) -> String {
    let recent = || seen.iter().filter(move |entry| entry.at >= since);
    let errors = recent()
        .filter(|e| e.level == Level::Error && e.area != "panic")
        .count();
    let warnings = recent().filter(|e| e.level == Level::Warn).count();
    let panics = recent().filter(|e| e.area == "panic").count();
    let goodbye = recent()
        .filter(|e| e.area == "run" && e.text.contains(WITHOUT_GOODBYE))
        .count();
    format!(
        "errors {errors} · warnings {warnings} · panics {panics} · runs ended without goodbye {goodbye}"
    )
}

struct Group {
    level: Level,
    area: String,
    shape: String,
    example: String,
    stamp: String,
    count: usize,
    recent: usize,
    last: u64,
}

/// ERROR and WARN by shape: the same area and the same words, whatever the numbers in them.
fn grouped(seen: &[Entry], since: u64) -> Vec<String> {
    let mut groups: Vec<Group> = Vec::new();
    for entry in seen.iter().filter(|e| e.level != Level::Note) {
        let shape = shape_of(&entry.text);
        let recent = usize::from(entry.at >= since);
        match groups
            .iter_mut()
            .find(|g| g.area == entry.area && g.shape == shape)
        {
            Some(group) => {
                group.count += 1;
                group.recent += recent;
                group.level = group.level.min(entry.level);
                if entry.at >= group.last {
                    group.last = entry.at;
                    group.stamp.clone_from(&entry.stamp);
                    group.example.clone_from(&entry.text);
                }
            }
            None => groups.push(Group {
                level: entry.level,
                area: entry.area.clone(),
                shape,
                example: entry.text.clone(),
                stamp: entry.stamp.clone(),
                count: 1,
                recent,
                last: entry.at,
            }),
        }
    }
    groups.sort_by(|a, b| {
        (b.recent > 0)
            .cmp(&(a.recent > 0))
            .then(b.recent.cmp(&a.recent))
            .then(b.count.cmp(&a.count))
            .then(b.last.cmp(&a.last))
    });
    groups
        .iter()
        .map(|g| {
            format!(
                "{}× · {} in 24 h · last {} · {} [{}] {}",
                g.count,
                g.recent,
                g.stamp,
                g.level.word(),
                g.area,
                g.example
            )
        })
        .collect()
}

/// The log's last lines, with lines that only change in their numbers folded into a count.
fn fold(seen: &[Entry]) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut said: Option<(String, String)> = None;
    let mut again = 0;
    let mut alike = true;
    for entry in seen {
        let what = format!(
            "{} {} [{}] {}",
            entry.role,
            entry.level.word(),
            entry.area,
            entry.text
        );
        let shape = if entry.area == "panic" {
            format!("{} {what}", entry.stamp)
        } else {
            shape_of(&what)
        };
        if let Some((before, before_shape)) = &said
            && *before_shape == shape
        {
            again += 1;
            alike &= *before == what;
            continue;
        }
        if again > 0 {
            lines.push(repeated(again, alike));
        }
        again = 0;
        alike = true;
        let pid = entry
            .pid
            .map_or_else(|| "-".to_owned(), |pid| pid.to_string());
        lines.push(format!("{} {pid} {what}", entry.stamp));
        said = Some((what, shape));
    }
    if again > 0 {
        lines.push(repeated(again, alike));
    }
    lines
}

fn repeated(again: usize, alike: bool) -> String {
    match (again, alike) {
        (1, true) => "  (the line above, once more)".into(),
        (_, true) => format!("  (the line above, {again} more times)"),
        (1, false) => "  (one more like the line above, with other numbers)".into(),
        (_, false) => format!("  ({again} more like the line above, with other numbers)"),
    }
}

fn shape_of(what: &str) -> String {
    let mut out = String::with_capacity(what.len());
    let mut in_number = false;
    for one in what.chars() {
        if one.is_ascii_digit() {
            if !in_number {
                out.push('#');
            }
            in_number = true;
        } else {
            in_number = false;
            out.push(one);
        }
    }
    out
}

/// An area is a short word of ours; anything else in the brackets is not trusted to be one.
fn area_of(area: &str) -> String {
    let kept: String = area
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .take(20)
        .collect();
    if kept.is_empty() {
        "?".to_owned()
    } else {
        kept
    }
}

fn described(rule: &crate::Rule, veil: &Veil) -> String {
    let field = |said: &str| veil.text(said, FIELD);
    let scope = match &rule.scope {
        Scope::Any => "any link".to_owned(),
        Scope::Url(u) => format!("the link {}", field(&redact(u, GONE))),
        Scope::Prefix(p) => format!("the links starting with {}", field(&redact(p, GONE))),
        Scope::Suffix(_) => format!("the links ending with {GONE}"),
        Scope::Contains(_) => format!("the links containing {GONE}"),
        Scope::Host(h) => format!("the host {}", field(h)),
        Scope::Site(d) => format!("the site {}", field(d)),
        Scope::FileType(kind) => format!("the .{} files", field(kind)),
    };
    let origin = rule
        .source_app
        .as_deref()
        .map_or_else(String::new, |app| format!(" from {}", field(app)));
    let private = if rule.private { ", privately" } else { "" };
    format!(
        "{scope}{origin} → {}{private}",
        field(&rule.target.browser_id)
    )
}

fn settings(prefs: &Preferences, veil: &Veil) -> String {
    let yes_no = |on: bool| if on { "yes" } else { "no" };
    let theme = match prefs.theme {
        Theme::System => "system",
        Theme::Light => "light",
        Theme::Dark => "dark",
    };
    let language = match &prefs.locale {
        Locale::System => "system".to_owned(),
        Locale::Code(code) => veil.text(code, 20),
    };
    let shortcut = prefs
        .shortcut
        .as_deref()
        .map_or_else(|| "none".to_owned(), |keys| veil.text(keys, 40));
    let updates_itself = match prefs.updates_automatically {
        Some(true) => "yes",
        Some(false) => "no",
        None => "not asked yet",
    };
    [
        format!("theme {theme}"),
        format!("language {language}"),
        format!("shortcut {shortcut}"),
        format!("says when a rule decides {}", yes_no(prefs.notify_on_rule)),
        format!("picker {}", word(&prefs.picker_style)),
        format!("position {}", word(&prefs.picker_position)),
        format!("text size {}", word(&prefs.text_size)),
        format!("density {}", word(&prefs.density)),
        format!("high contrast {}", yes_no(prefs.high_contrast)),
        format!(
            "font {}",
            if prefs.font.as_deref().is_none_or(|f| f == "system") {
                "system"
            } else {
                "own"
            }
        ),
        format!("looks for updates {}", yes_no(prefs.looks_for_updates)),
        format!("updates itself {updates_itself}"),
    ]
    .join(" · ")
}

/// A setting's own word, as it is saved: never a `Debug` of its type.
fn word(value: &impl serde::Serialize) -> String {
    serde_json::to_value(value)
        .ok()
        .and_then(|value| value.as_str().map(str::to_owned))
        .unwrap_or_else(|| "?".to_owned())
}

/// No line break, tab or other control character: a field cannot forge another line.
fn flat(said: &str) -> String {
    said.chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect()
}

fn cut(said: &str, max: usize) -> String {
    if said.chars().count() <= max {
        return said.to_owned();
    }
    let mut out: String = said.chars().take(max.saturating_sub(1)).collect();
    out.push('…');
    out
}

/// Case-insensitive replace; `whole_word` leaves a match alone when a letter or digit touches it.
fn swap(text: &str, needle: &str, with: &str, whole_word: bool) -> String {
    let mut out = String::with_capacity(text.len());
    let mut kept = 0;
    for (start, _) in text.char_indices() {
        if start < kept {
            continue;
        }
        let Some(end) = found_at(text, start, needle) else {
            continue;
        };
        if whole_word
            && !(bounded(text[..start].chars().next_back()) && bounded(text[end..].chars().next()))
        {
            continue;
        }
        out.push_str(&text[kept..start]);
        out.push_str(with);
        kept = end;
    }
    out.push_str(&text[kept..]);
    out
}

fn found_at(text: &str, start: usize, needle: &str) -> Option<usize> {
    let mut there = text[start..].char_indices();
    let mut end = start;
    for wanted in needle.chars() {
        let (at, got) = there.next()?;
        if got != wanted && !got.to_lowercase().eq(wanted.to_lowercase()) {
            return None;
        }
        end = start + at + got.len_utf8();
    }
    Some(end)
}

fn bounded(next: Option<char>) -> bool {
    next.is_none_or(|it| !it.is_alphanumeric())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Target;

    const NOON: u64 = 1_796_724_000 + 2 * 3_600;

    fn facts() -> Facts {
        Facts {
            version: "2.18.0".into(),
            channel: "installer".into(),
            system: "Windows 11".into(),
            runtime: "WebView2 130".into(),
            up: None,
            last_update: None,
            data: "~/.tabear".into(),
            registration: "registered".into(),
            browsers: vec!["Firefox".into(), "Chrome".into()],
            now: NOON,
        }
    }

    fn rule(scope: Scope) -> crate::Rule {
        crate::Rule {
            id: "r1".into(),
            scope,
            source_app: None,
            target: Target {
                browser_id: "firefox".into(),
                profile_id: None,
            },
            private: false,
        }
    }

    fn rules(list: Vec<crate::Rule>) -> RuleSet {
        RuleSet {
            schema_version: 1,
            rules: list,
        }
    }

    fn line(text: &str) -> Entry {
        parsed(text).unwrap_or_else(|| panic!("a log line: {text}"))
    }

    fn report(rules: &RuleSet, entries: &[Entry], veil: &Veil) -> String {
        compose(&facts(), rules, &Preferences::default(), entries, veil)
    }

    fn plain(entries: &[Entry]) -> String {
        report(&rules(vec![]), entries, &Veil::default())
    }

    fn between<'a>(out: &'a str, from: &str, to: &str) -> &'a str {
        let start = out.find(from).expect("the section opens") + from.len();
        let end = out[start..].find(to).map_or(out.len(), |at| start + at);
        &out[start..end]
    }

    #[test]
    fn the_report_opens_with_its_format_and_one_line_per_topic_in_order() {
        let out = plain(&[]);
        let mut lines = out.lines();
        assert_eq!(lines.next(), Some("tabear report, format 1"));
        let mut from = 0;
        for key in [
            "app:",
            "system:",
            "runtime:",
            "up:",
            "last update:",
            "data:",
            "registration:",
            "browsers:",
            "settings:",
            "rules:",
            "last 24 h:",
            "last panic:",
            "what went wrong",
            "last lines",
        ] {
            let at = out[from..]
                .lines()
                .position(|l| l.starts_with(key))
                .unwrap_or_else(|| panic!("`{key}` after the one before it"));
            from += out[from..]
                .lines()
                .take(at + 1)
                .map(|l| l.len() + 1)
                .sum::<usize>();
        }
    }

    #[test]
    fn what_was_not_recorded_says_so_instead_of_staying_blank() {
        let out = plain(&[]);
        assert!(out.contains("\nup: not recorded\n"));
        assert!(out.contains("\nlast update: not recorded\n"));
        let mut known = facts();
        known.up = Some("3 h".into());
        known.last_update = Some("2.17.0 on 2026-11-30".into());
        let out = compose(
            &known,
            &rules(vec![]),
            &Preferences::default(),
            &[],
            &Veil::default(),
        );
        assert!(out.contains("\nup: 3 h\n"));
        assert!(out.contains("\nlast update: 2.17.0 on 2026-11-30\n"));
    }

    #[test]
    fn the_settings_are_words_and_never_a_debug_of_their_types() {
        let prefs = Preferences {
            theme: Theme::Dark,
            shortcut: Some("Ctrl+Alt+L".into()),
            ..Preferences::default()
        };
        let out = compose(&facts(), &rules(vec![]), &prefs, &[], &Veil::default());
        let settings = out
            .lines()
            .find(|l| l.starts_with("settings:"))
            .expect("a settings line");
        assert!(settings.contains("theme dark"), "{settings}");
        assert!(settings.contains("shortcut Ctrl+Alt+L"), "{settings}");
        for bad in ["true", "false", "Dark", "Some(", "None", "System"] {
            assert!(!settings.contains(bad), "`{bad}` in {settings}");
        }
    }

    #[test]
    fn the_contract_line_is_read_with_its_pid_role_level_and_area() {
        let one = line("2026-12-08T10:00:00Z 4242 r WARN [launch] firefox: slow");
        assert_eq!(one.at, 1_796_724_000);
        assert_eq!(one.pid, Some(4242));
        assert_eq!(one.role, 'r');
        assert_eq!(one.level, Level::Warn);
        assert_eq!(one.area, "launch");
        assert_eq!(one.text, "firefox: slow");
    }

    #[test]
    fn the_older_line_without_a_contract_counts_as_an_error_from_an_unknown_role() {
        let one = line("2026-10-04T23:00:00Z [launch] firefox: the browser would not start");
        assert_eq!(one.level, Level::Error);
        assert_eq!(one.role, '?');
        assert_eq!(one.pid, None);
        assert_eq!(one.area, "launch");
        assert_eq!(one.text, "firefox: the browser would not start");
    }

    #[test]
    fn a_stamp_with_fractions_reads_as_the_same_second() {
        let one = line("2026-12-08T10:00:00.123Z 1 s NOTE [run] started");
        assert_eq!(one.at, 1_796_724_000);
        assert_eq!(one.level, Level::Note);
        assert_eq!(one.role, 's');
    }

    #[test]
    fn garbage_and_bad_stamps_are_not_entries() {
        for bad in [
            "",
            "hello",
            "hello world [x] y",
            "2026-13-08T10:00:00Z 1 r ERROR [x] y",
            "2026-12-08T25:00:00Z 1 r ERROR [x] y",
            "2026-12-08 10:00:00Z 1 r ERROR [x] y",
            "2026-12-08T10:00:00 1 r ERROR [x] y",
            "2026-12-08T10:00:00Z abc r ERROR [x] y",
            "2026-12-08T10:00:00Z 1 rr ERROR [x] y",
            "2026-12-08T10:00:00Z 1 r LOUD [x] y",
            "2026-12-08T10:00:00Z 1 r ERROR no brackets",
            "2026-12-08T10:00:00Z",
        ] {
            assert!(parsed(bad).is_none(), "`{bad}` is not a line of the log");
        }
    }

    #[test]
    fn seconds_and_days_go_back_and_forth_for_known_dates() {
        for (stamp, secs, day) in [
            ("1970-01-01T00:00:00Z", 0, "1970-01-01"),
            ("2000-02-29T00:00:00Z", 951_782_400, "2000-02-29"),
            ("2026-12-08T00:00:00Z", 1_796_688_000, "2026-12-08"),
        ] {
            assert_eq!(secs_of(stamp), Some(secs), "{stamp}");
            assert_eq!(day_of(secs), day);
            assert_eq!(day_of(secs + 86_399), day, "the last second of the day");
        }
    }

    #[test]
    fn the_log_files_come_back_oldest_first_without_the_lines_that_are_not_lines() {
        let dir =
            std::env::temp_dir().join(format!("linkunbound-report-logs-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a folder");
        std::fs::write(
            dir.join("errors.log"),
            "2026-10-04T23:00:00Z [launch] old one\nnot a line at all\n2026-12-08T09:00:00Z [launch] older than the rotated one\n",
        )
        .expect("the old journal");
        std::fs::write(
            dir.join("tabear.log.1"),
            "2026-12-08T08:00:00Z 7 r WARN [run] rotated\n",
        )
        .expect("the rotated log");
        std::fs::write(
            dir.join("tabear.log"),
            "2026-12-08T10:00:00Z 8 r ERROR [launch] live\n\n2026-99-99T10:00:00Z 8 r ERROR [x] bad stamp\n",
        )
        .expect("the live log");

        let all = entries_in(&dir);
        let texts: Vec<&str> = all.iter().map(|e| e.text.as_str()).collect();
        assert_eq!(
            texts,
            ["old one", "rotated", "older than the rotated one", "live"]
        );
        assert!(all.windows(2).all(|pair| pair[0].at <= pair[1].at));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_folder_without_logs_has_no_entries() {
        let dir =
            std::env::temp_dir().join(format!("linkunbound-report-none-{}", std::process::id()));
        assert!(entries_in(&dir).is_empty());
    }

    #[test]
    fn errors_and_warnings_that_differ_only_in_numbers_are_one_group_with_its_count() {
        let out = plain(&[
            line("2026-12-08T10:00:00Z 1 r ERROR [launch] firefox failed after 10 ms"),
            line("2026-12-08T10:01:00Z 1 r ERROR [launch] firefox failed after 200 ms"),
            line("2026-12-08T10:02:00Z 1 r ERROR [launch] firefox failed after 3 ms"),
            line("2026-12-08T10:03:00Z 1 r WARN [registry] key missing"),
        ]);
        let wrong = between(&out, "\nwhat went wrong\n", "\nlast lines\n");
        assert_eq!(wrong.lines().count(), 2, "{wrong}");
        assert!(wrong.contains("3× · 3 in 24 h"), "{wrong}");
        assert!(wrong.contains("1× · 1 in 24 h"), "{wrong}");
        assert!(wrong.contains("[launch]"));
    }

    #[test]
    fn notes_never_show_up_among_what_went_wrong() {
        let out = plain(&[
            line("2026-12-08T10:00:00Z 1 r NOTE [run] started quietly"),
            line("2026-12-08T10:01:00Z 1 r ERROR [launch] it broke"),
        ]);
        let wrong = between(&out, "\nwhat went wrong\n", "\nlast lines\n");
        assert!(!wrong.contains("started quietly"), "{wrong}");
        assert!(wrong.contains("it broke"));
        assert!(between(&out, "\nlast lines\n", "\u{0}").contains("started quietly"));
    }

    #[test]
    fn groups_with_something_in_the_last_day_come_before_older_ones() {
        let mut entries = Vec::new();
        for day in 1..=5 {
            entries.push(line(&format!(
                "2026-12-0{day}T10:00:00Z 1 r ERROR [old] very frequent but long ago"
            )));
        }
        entries.push(line(
            "2026-12-08T11:00:00Z 1 r ERROR [fresh] happened today",
        ));
        let out = plain(&entries);
        let wrong = between(&out, "\nwhat went wrong\n", "\nlast lines\n");
        let fresh = wrong.find("happened today").expect("the fresh group");
        let old = wrong.find("long ago").expect("the old group");
        assert!(fresh < old, "{wrong}");
        assert!(wrong.contains("5× · 0 in 24 h"));
    }

    #[test]
    fn with_no_errors_what_went_wrong_says_nothing() {
        let out = plain(&[line("2026-12-08T10:00:00Z 1 r NOTE [run] fine")]);
        assert!(out.contains("\nwhat went wrong\n  nothing\n"), "{out}");
    }

    #[test]
    fn lines_that_only_change_in_numbers_fold_into_a_count() {
        let out = plain(&[
            line("2026-12-08T10:00:00Z 1 r NOTE [net] retry 1 of 5"),
            line("2026-12-08T10:00:01Z 1 r NOTE [net] retry 2 of 5"),
            line("2026-12-08T10:00:02Z 1 r NOTE [net] retry 3 of 5"),
            line("2026-12-08T10:00:03Z 1 r NOTE [net] gave up"),
        ]);
        let tail = between(&out, "\nlast lines\n", "\u{0}");
        assert!(tail.contains("retry 1 of 5"));
        assert!(!tail.contains("retry 2 of 5"));
        assert!(
            tail.contains("  (2 more like the line above, with other numbers)"),
            "{tail}"
        );
        assert!(tail.contains("gave up"));
    }

    #[test]
    fn identical_lines_fold_into_the_line_above_and_a_count() {
        let out = plain(&[
            line("2026-12-08T10:00:00Z 1 r NOTE [net] same words"),
            line("2026-12-08T10:00:01Z 1 r NOTE [net] same words"),
            line("2026-12-08T10:00:02Z 1 r NOTE [net] same words"),
        ]);
        let tail = between(&out, "\nlast lines\n", "\u{0}");
        assert_eq!(tail.matches("same words").count(), 1, "{tail}");
        assert!(tail.contains("  (the line above, 2 more times)"), "{tail}");
    }

    #[test]
    fn the_last_day_counts_errors_warnings_panics_and_runs_without_goodbye() {
        let out = plain(&[
            line("2026-12-08T10:00:00Z 1 r ERROR [launch] one"),
            line("2026-12-08T10:00:01Z 1 r WARN [launch] two"),
            line("2026-12-08T10:00:02Z 1 r ERROR [panic] crash"),
            line("2026-12-08T10:00:03Z 1 r NOTE [run] last run ended without saying goodbye"),
            line("2026-12-08T10:00:04Z 1 r NOTE [run] started"),
            line("2026-12-06T10:00:00Z 1 r ERROR [launch] too old"),
            line("2026-12-06T10:00:01Z 1 r WARN [launch] too old"),
            line("2026-12-06T10:00:02Z 1 r ERROR [panic] too old"),
            line("2026-12-06T10:00:03Z 1 r NOTE [run] ended without saying goodbye"),
        ]);
        assert!(
            out.contains(
                "\nlast 24 h: errors 1 · warnings 1 · panics 1 · runs ended without goodbye 1\n"
            ),
            "{out}"
        );
    }

    #[test]
    fn the_last_panic_is_the_latest_one_or_none() {
        assert!(plain(&[]).contains("\nlast panic: none\n"));
        let out = plain(&[
            line("2026-12-01T10:00:00Z 1 r ERROR [panic] the first one"),
            line("2026-12-02T10:00:00Z 1 r ERROR [panic] the second one"),
            line("2026-12-03T10:00:00Z 1 r ERROR [launch] not a panic"),
        ]);
        let last = out
            .lines()
            .find(|l| l.starts_with("last panic:"))
            .expect("a panic line");
        assert_eq!(last, "last panic: 2026-12-02T10:00:00Z the second one");
    }

    const CANARIES: [&str; 11] = [
        "secrettoken",
        "inbox",
        "sueldos",
        "secreto.pdf",
        "canarypiece",
        "users/ana/",
        "anacanary",
        "ana@corp.com",
        "privatetabeardata",
        "private\\tabeardata",
        "d:\\private",
    ];

    #[test]
    fn nothing_that_names_a_place_or_a_person_survives_in_the_report() {
        let mut with_id = rule(Scope::Url(
            "https://mail.corp/inbox/42?token=SECRETTOKEN".into(),
        ));
        with_id.id = "id-SECRETTOKEN".into();
        let list = rules(vec![
            with_id,
            rule(Scope::Prefix("https://intranet.corp/sueldos/2026".into())),
            rule(Scope::Suffix("secreto.pdf".into())),
            rule(Scope::Contains("CANARYPIECE".into())),
            rule(Scope::Url("file:///C:/Users/Ana/secreto.pdf".into())),
        ]);
        let entries = [
            line(
                "2026-12-08T10:00:00Z 4242 r ERROR [launch] opening https://x.corp/path?token=SECRETTOKEN failed",
            ),
            line(
                "2026-12-08T10:00:01Z 4242 r WARN [config] read C:\\Users\\Anacanary\\AppData\\x.json",
            ),
            line("2026-12-08T10:00:02Z 4242 r WARN [config] read /home/anacanary/.config/x"),
            line("2026-12-08T10:00:03Z 4242 r ERROR [mail] mailto:ana@corp.com refused"),
            line(
                "2026-12-08T10:00:04Z 4242 r ERROR [store] wrote D:\\Private\\TabearData\\rules.json",
            ),
            line("2026-10-04T23:00:00Z [launch] https://x.corp/path?token=SECRETTOKEN"),
            line("2026-10-04T23:00:01Z [config] C:\\Users\\Anacanary\\AppData\\x.json"),
            line("2026-10-04T23:00:02Z [config] /home/anacanary/.config/x"),
            line("2026-10-04T23:00:03Z [mail] mailto:ana@corp.com"),
        ];
        let veil = Veil {
            homes: vec![r"C:\Users\Anacanary".into()],
            user: Some("Anacanary".into()),
            data: Some(r"D:\Private\TabearData".into()),
        };
        let out = report(&list, &entries, &veil);
        let lower = out.to_lowercase();
        for canary in CANARIES {
            assert!(!lower.contains(canary), "`{canary}` survived in:\n{out}");
        }
        assert!(out.contains("mail.corp"), "the host stays:\n{out}");
        assert!(
            out.contains("<data>"),
            "the data folder is named only as such:\n{out}"
        );
        assert!(!out.contains("id-"), "a rule's id is never printed");
    }

    #[test]
    fn a_name_with_a_line_break_cannot_forge_a_line_of_the_report() {
        let mut mine = facts();
        mine.browsers = vec!["Evil\nFORGEDBROWSER: all fine".into()];
        mine.system = "Windows\r\nFORGEDSYSTEM: x".into();
        let mut one = rule(Scope::Any);
        one.source_app = Some("app\nFORGEDAPP: x".into());
        one.target.browser_id = "fire\nFORGEDTARGET: x".into();
        let out = compose(
            &mine,
            &rules(vec![one]),
            &Preferences::default(),
            &[line("2026-12-08T10:00:00Z 1 r ERROR [launch] text")],
            &Veil::default(),
        );
        for forged in ["FORGEDBROWSER", "FORGEDSYSTEM", "FORGEDAPP", "FORGEDTARGET"] {
            assert!(out.contains(forged), "the text itself is kept: {forged}");
            assert!(
                out.lines().all(|l| !l.trim_start().starts_with(forged)),
                "`{forged}` starts a line of:\n{out}"
            );
        }
    }

    fn letters(mut n: usize) -> String {
        let mut out = String::new();
        loop {
            out.push(char::from(b'a' + u8::try_from(n % 26).expect("a letter")));
            n /= 26;
            if n == 0 {
                return out;
            }
        }
    }

    #[test]
    fn a_huge_log_and_a_huge_rule_list_still_fit_the_budget_and_keep_their_skeleton() {
        let list: Vec<crate::Rule> = (0..5_000)
            .map(|at| {
                let mut one = rule(Scope::Host(format!(
                    "{}{}.example",
                    "ñandú-".repeat(40),
                    letters(at)
                )));
                one.id = format!("rule-{at}");
                one
            })
            .collect();
        let entries: Vec<Entry> = (0..20_000)
            .map(|at| {
                let level = if at % 2 == 0 { "ERROR" } else { "WARN" };
                let secs = at % 3_600;
                line(&format!(
                    "2026-12-08T10:{:02}:{:02}Z 1 r {level} [launch] {}-{} {}",
                    secs / 60,
                    secs % 60,
                    letters(at),
                    letters(at * 7 + 3),
                    "x".repeat(380)
                ))
            })
            .collect();
        let out = report(&rules(list), &entries, &Veil::default());
        let size = out.chars().count();
        assert!(size <= BUDGET, "{size} characters");
        assert!(size < ISSUE_LIMIT);
        assert!(out.starts_with("tabear report, format 1\n"));
        assert!(out.contains("\nwhat went wrong\n"));
        assert!(out.contains("\nlast lines\n"));
        assert!(out.contains("\nrules: 5000\n"));
        assert!(out.contains("  (4950 more)\n"));
    }

    #[test]
    fn the_tail_never_opens_with_a_fold_note() {
        let tail: Vec<String> = vec![
            "a".into(),
            "  (the line above, once more)".into(),
            "  (one more like the line above, with other numbers)".into(),
            "b".into(),
        ];
        assert_eq!(after_notes(&tail, 1), 3);
        assert_eq!(after_notes(&tail, 0), 0);
    }

    #[test]
    fn the_kinds_left_out_are_counted() {
        let groups: Vec<String> = (0..45).map(|n| format!("kind {n}")).collect();
        let out = fitted(
            "head
",
            &groups,
            &[],
        );
        assert!(
            out.contains(
                "kind 39
"
            ),
            "{out}"
        );
        assert!(
            !out.contains(
                "kind 40
"
            ),
            "{out}"
        );
        assert!(
            out.contains(
                "  (5 more kinds)
"
            ),
            "{out}"
        );
    }

    #[test]
    fn a_stamp_with_anything_but_digits_is_not_a_stamp() {
        assert!(secs_of("2026-12-08T10:00:00.123Z").is_some());
        assert!(secs_of(r"2026-12-08T10:00:00.C:\Users\Ana\xZ").is_none());
        assert!(secs_of("2026-12-08-x-y-zT10:00:00Z").is_none());
        assert!(secs_of("2026-12-08T10:00:00.Z").is_none());
        assert!(secs_of("2026-12-08T10:00Z").is_none());
    }
}
