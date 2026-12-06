use freedesktop_desktop_entry::DesktopEntry;
use linkunbound_core::{Browser, Profile, id_for, private_flag_for, profiles_in};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

const OUR_IDS: [&str; 3] = ["dev.rgdevment.linkunbound", "tabear", "linkunbound"];
const OUR_PROGRAMS: [&str; 2] = ["linkunbound-shell", "linkunbound-settings"];

#[rustfmt::skip]
const CHROMIUM_HOMES_MOST_SPECIFIC_FIRST: [(&str, &str); 18] = [
    ("google chrome beta", "google-chrome-beta"),
    ("google chrome unstable", "google-chrome-unstable"),
    ("google chrome dev", "google-chrome-unstable"),
    ("google chrome", "google-chrome"),
    ("ungoogled chromium", "chromium"),
    ("chromium", "chromium"),
    ("microsoft edge beta", "microsoft-edge-beta"),
    ("microsoft edge dev", "microsoft-edge-dev"),
    ("microsoft edge", "microsoft-edge"),
    ("brave browser beta", "BraveSoftware/Brave-Browser-Beta"),
    ("brave browser nightly", "BraveSoftware/Brave-Browser-Nightly"),
    ("brave", "BraveSoftware/Brave-Browser"),
    ("vivaldi snapshot", "vivaldi-snapshot"),
    ("vivaldi", "vivaldi"),
    ("opera beta", "opera-beta"),
    ("opera developer", "opera-developer"),
    ("opera", "opera"),
    ("thorium", "thorium"),
];

#[derive(Debug, Clone, Default)]
pub(crate) struct Places {
    pub data_dirs_first_wins: Vec<PathBuf>,
    pub path: Vec<PathBuf>,
    pub home: Option<PathBuf>,
    pub config_home: Option<PathBuf>,
    pub locales: Vec<String>,
}

impl Places {
    fn from_env() -> Self {
        let var = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty());
        let home = var("HOME").map(PathBuf::from);
        let data_home = var("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| home.as_ref().map(|h| h.join(".local/share")));
        let system = var("XDG_DATA_DIRS").unwrap_or_else(|| "/usr/local/share:/usr/share".into());
        let data_dirs_first_wins = data_home
            .into_iter()
            .chain(std::env::split_paths(&system))
            .filter(|dir| dir.is_absolute())
            .collect();
        let config_home = var("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| home.as_ref().map(|h| h.join(".config")));
        let path = var("PATH")
            .map(|p| std::env::split_paths(&p).collect())
            .unwrap_or_default();
        Self {
            data_dirs_first_wins,
            path,
            home,
            config_home,
            locales: locales_from_env(),
        }
    }
}

fn locales_from_env() -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for name in ["LANGUAGE", "LC_ALL", "LC_MESSAGES", "LANG"] {
        let Ok(value) = std::env::var(name) else {
            continue;
        };
        for locale in value.split(':').filter(|l| !l.is_empty()) {
            let (base, modifier) = locale
                .split_once('@')
                .map_or((locale, None), |(b, m)| (b, Some(m)));
            let base = base.split_once('.').map_or(base, |(b, _)| b);
            let locale = match modifier {
                Some(m) => format!("{base}@{m}"),
                None => base.to_owned(),
            };
            if locale != "C" && locale != "POSIX" && !out.contains(&locale) {
                out.push(locale);
            }
        }
    }
    out
}

pub fn installed_browsers() -> Vec<Browser> {
    browsers_in(&Places::from_env())
}

pub(crate) fn browsers_in(places: &Places) -> Vec<Browser> {
    let mut seen: HashSet<String> = HashSet::new();
    let mut found: Vec<Browser> = Vec::new();
    for dir in &places.data_dirs_first_wins {
        for (id, file) in entries_below(&dir.join("applications")) {
            // The first entry with an id decides, even when it hides the browser.
            if !seen.insert(id.clone()) {
                continue;
            }
            let Ok(entry) = DesktopEntry::from_path(file, Some(&places.locales)) else {
                continue;
            };
            if let Some(browser) = browser_of(&id, &entry, places) {
                found.push(browser);
            }
        }
    }
    found.sort_by_key(|b| b.name.to_lowercase());
    found
}

fn entries_below(applications: &Path) -> Vec<(String, PathBuf)> {
    fn walk(root: &Path, dir: &Path, depth: u8, out: &mut Vec<(String, PathBuf)>) {
        let Ok(read) = std::fs::read_dir(dir) else {
            return;
        };
        let mut paths: Vec<PathBuf> = read.flatten().map(|e| e.path()).collect();
        paths.sort();
        for path in paths {
            if path.is_dir() {
                if depth < 4 {
                    walk(root, &path, depth + 1, out);
                }
            } else if path.extension().is_some_and(|e| e == "desktop") && path.is_file() {
                let Ok(relative) = path.strip_prefix(root) else {
                    continue;
                };
                let id = relative
                    .with_extension("")
                    .to_string_lossy()
                    .replace('/', "-");
                out.push((id, path));
            }
        }
    }
    let mut out = Vec::new();
    walk(applications, applications, 0, &mut out);
    out
}

fn browser_of(id: &str, entry: &DesktopEntry, places: &Places) -> Option<Browser> {
    if !is_a_browser(entry) || OUR_IDS.iter().any(|ours| id.eq_ignore_ascii_case(ours)) {
        return None;
    }
    if let Some(probe) = entry.try_exec()
        && resolved(probe, &places.path).is_none()
    {
        return None;
    }
    let (program, extra_args) = command_of(entry.exec()?)?;
    let exe = resolved(&program, &places.path)?;
    let runs = running_program(&program, &extra_args);
    if OUR_PROGRAMS.contains(&base_name(&runs)) {
        return None;
    }
    let name = entry.name(&places.locales)?.trim().to_owned();
    if name.is_empty() {
        return None;
    }
    let words = as_words(id);
    let private_flag = private_flag_for(&words)
        .or_else(|| private_flag_for(&as_words(base_name(&runs))))
        .map(str::to_owned);
    Some(Browser {
        id: id_for(id),
        name,
        exe: exe.to_string_lossy().into_owned(),
        profiles: chromium_profiles(&words, entry, places),
        extra_args,
        private_flag,
        icon_path: entry
            .icon()
            .map(str::trim)
            .filter(|i| !i.is_empty())
            .map(str::to_owned),
        custom: false,
        hidden: false,
        keys: Default::default(),
        hidden_profiles: Default::default(),
        profile_order: Default::default(),
    })
}

fn is_a_browser(entry: &DesktopEntry) -> bool {
    let application = entry.type_().is_none_or(|t| t == "Application");
    let takes_links = entry
        .mime_type()
        .is_some_and(|types| types.iter().any(|t| t.trim() == "x-scheme-handler/https"));
    let filed_as_one = entry
        .categories()
        .is_some_and(|cats| cats.iter().any(|c| c.trim() == "WebBrowser"));
    application
        && (takes_links || filed_as_one)
        && !entry.no_display()
        && !entry.hidden()
        && !entry.terminal()
}

/// `Browser::launch` puts the link last, so Flatpak's forwarding markers cannot wrap it: they go.
pub(crate) fn command_of(exec: &str) -> Option<(String, Vec<String>)> {
    let mut args: Vec<String> = Vec::new();
    for (word, quoted) in split_exec(exec)? {
        if quoted {
            args.push(word);
            continue;
        }
        match word.as_str() {
            "%u" | "%U" | "%f" | "%F" | "%i" | "%c" | "%k" | "%d" | "%D" | "%n" | "%N" | "%v"
            | "%m" | "@@u" | "@@" | "--file-forwarding" => {}
            _ => args.push(unescape_percent(&word)?),
        }
    }
    if args.is_empty() {
        return None;
    }
    let program = args.remove(0);
    Some((program, args))
}

fn unescape_percent(word: &str) -> Option<String> {
    let mut out = String::with_capacity(word.len());
    let mut chars = word.chars();
    while let Some(c) = chars.next() {
        if c == '%' {
            match chars.next() {
                Some('%') => out.push('%'),
                _ => return None,
            }
        } else {
            out.push(c);
        }
    }
    Some(out)
}

fn split_exec(exec: &str) -> Option<Vec<(String, bool)>> {
    let mut words = Vec::new();
    let mut word = String::new();
    let mut in_word = false;
    let mut quoted = false;
    let mut chars = exec.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                in_word = true;
                quoted = true;
                loop {
                    match chars.next()? {
                        '"' => break,
                        '\\' => match chars.next()? {
                            c @ ('"' | '`' | '$' | '\\') => word.push(c),
                            c => {
                                word.push('\\');
                                word.push(c);
                            }
                        },
                        c => word.push(c),
                    }
                }
            }
            '\\' => {
                in_word = true;
                word.push(chars.next().unwrap_or('\\'));
            }
            c if c.is_ascii_whitespace() => {
                if in_word {
                    words.push((std::mem::take(&mut word), quoted));
                    in_word = false;
                    quoted = false;
                }
            }
            c => {
                in_word = true;
                word.push(c);
            }
        }
    }
    if in_word {
        words.push((word, quoted));
    }
    Some(words)
}

pub(crate) fn resolved(program: &str, path: &[PathBuf]) -> Option<PathBuf> {
    let program = program.trim();
    if program.is_empty() {
        return None;
    }
    let named = Path::new(program);
    if named.is_absolute() {
        return named.is_file().then(|| named.to_path_buf());
    }
    if program.contains('/') {
        return None;
    }
    path.iter()
        .map(|dir| dir.join(program))
        .find(|candidate| candidate.is_file())
}

fn running_program(program: &str, args: &[String]) -> String {
    if base_name(program) != "env" {
        return program.to_owned();
    }
    args.iter()
        .find(|a| !a.contains('=') && !a.starts_with('-'))
        .cloned()
        .unwrap_or_else(|| program.to_owned())
}

fn base_name(program: &str) -> &str {
    program.rsplit('/').next().unwrap_or(program)
}

fn as_words(name: &str) -> String {
    name.to_ascii_lowercase().replace(['.', '-', '_'], " ")
}

fn chromium_profiles(words: &str, entry: &DesktopEntry, places: &Places) -> Vec<Profile> {
    let Some(dir) = CHROMIUM_HOMES_MOST_SPECIFIC_FIRST
        .iter()
        .find(|(marker, _)| words.contains(marker))
        .map(|(_, dir)| *dir)
    else {
        return Vec::new();
    };
    let mut homes: Vec<PathBuf> = Vec::new();
    if let Some(home) = &places.home {
        if let Some(app) = entry.flatpak().map(str::trim).filter(|a| !a.is_empty()) {
            homes.push(home.join(".var/app").join(app).join("config").join(dir));
        }
        if let Some(snap) = entry
            .desktop_entry("X-SnapInstanceName")
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            homes.push(home.join("snap").join(snap).join("common").join(dir));
            homes.push(
                home.join("snap")
                    .join(snap)
                    .join("current/.config")
                    .join(dir),
            );
        }
    }
    if homes.is_empty()
        && let Some(config) = &places.config_home
    {
        homes.push(config.join(dir));
    }
    homes
        .iter()
        .find_map(|home| std::fs::read_to_string(home.join("Local State")).ok())
        .map(|state| profiles_in(&state))
        .unwrap_or_default()
}
