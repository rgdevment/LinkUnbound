use crate::launchers::{self, Launcher, Launchers};
use crate::profiles::{self, Homes, Packaged};
use freedesktop_desktop_entry::DesktopEntry;
use linkunbound_core::{Browser, id_for, private_flag_for};
use std::collections::HashMap;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

const OUR_IDS: [&str; 3] = ["dev.rgdevment.linkunbound", "tabear", "linkunbound"];
const OUR_PROGRAMS: [&str; 2] = ["linkunbound-shell", "linkunbound-settings"];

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
        let listed = data_home
            .into_iter()
            .chain(std::env::split_paths(&system))
            .filter(|dir| dir.is_absolute())
            .collect();
        let data_dirs_first_wins = with_exports(listed, home.as_deref());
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

/// A session started by systemd or autostart may not carry the Flatpak and snapd exports.
fn with_exports(mut dirs: Vec<PathBuf>, home: Option<&Path>) -> Vec<PathBuf> {
    let fixed = home
        .into_iter()
        .flat_map(|h| {
            [
                h.join(".local/share"),
                h.join(".local/share/flatpak/exports/share"),
            ]
        })
        .chain(["/var/lib/flatpak/exports/share", "/var/lib/snapd/desktop"].map(PathBuf::from));
    for dir in fixed {
        if !dirs.contains(&dir) {
            dirs.push(dir);
        }
    }
    dirs
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Shelf {
    System,
    Flatpak,
    Snap,
}

fn shelf_of(data_dir: &Path) -> Shelf {
    if data_dir.ends_with("exports/share") {
        Shelf::Flatpak
    } else if data_dir.ends_with("snapd/desktop") {
        Shelf::Snap
    } else {
        Shelf::System
    }
}

struct First {
    shelf: Shelf,
    command: Option<(String, Vec<String>)>,
    deleted: bool,
    offered: bool,
}

impl First {
    /// A native package's reverse-DNS alias shares its id with the Flatpak of the same browser.
    fn hides(&self, shelf: Shelf, command: Option<&(String, Vec<String>)>) -> bool {
        self.offered || self.deleted || self.shelf == shelf || self.command.as_ref() == command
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
    let (browsers, launchers) = scan(&Places::from_env());
    launchers::remember(launchers);
    browsers
}

pub(crate) fn launchers() -> Launchers {
    scan(&Places::from_env()).1
}

pub(crate) fn scan(places: &Places) -> (Vec<Browser>, Launchers) {
    let mut firsts: HashMap<String, First> = HashMap::new();
    let mut found: Vec<Browser> = Vec::new();
    let mut runs: Vec<(String, Vec<String>)> = Vec::new();
    let mut launchers: Vec<Launcher> = Vec::new();
    for dir in &places.data_dirs_first_wins {
        let shelf = shelf_of(dir);
        for (id, file) in entries_below(&dir.join("applications")) {
            // Every name it has, not only the session's: one saved in another language is not a rename.
            let entry = DesktopEntry::from_path::<&str>(file, None).ok();
            let command = entry.as_ref().and_then(|e| command_of(e.exec()?));
            if let Some(first) = firsts.get(&id)
                && first.hides(shelf, command.as_ref())
            {
                continue;
            }
            let deleted = entry.as_ref().is_some_and(DesktopEntry::hidden);
            if !deleted
                && let Some((program, args)) = &command
                && let Some(entry) = &entry
                && let Some(icon) = icon_of(entry)
            {
                launchers.push(Launcher::new(program, args, is_a_browser(entry), icon));
            }
            let browser = entry.and_then(|e| browser_of(&id, &e, places));
            let first = firsts.entry(id).or_insert(First {
                shelf,
                command,
                deleted,
                offered: false,
            });
            // A visible alias of a native package runs what its main entry runs.
            if let Some(browser) = browser {
                first.offered = true;
                let run = (browser.exe.clone(), browser.extra_args.clone());
                if !runs.contains(&run) {
                    runs.push(run);
                    found.push(browser);
                }
            }
        }
    }
    found.sort_by_key(|b| b.name.to_lowercase());
    let launchers = Launchers {
        path: places.path.clone(),
        entries: launchers,
    };
    (found, launchers)
}

fn icon_of(entry: &DesktopEntry) -> Option<String> {
    entry
        .icon()
        .map(str::trim)
        .filter(|i| !i.is_empty())
        .map(str::to_owned)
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
    // Not `entry.name()`: on Ubuntu entries it reaches gettext, which resets the process's locale.
    let names = entry.groups.desktop_entry()?;
    let name = names
        .localized_entry("Name", &places.locales)?
        .trim()
        .to_owned();
    if name.is_empty() {
        return None;
    }
    let words = as_words(id);
    let program_words = as_words(base_name(&runs));
    let private_flag = private_flag_for(&words)
        .or_else(|| private_flag_for(&program_words))
        .map(str::to_owned);
    let found = profiles::of(
        &words.split_whitespace().collect::<Vec<_>>(),
        &program_words.split_whitespace().collect::<Vec<_>>(),
        packaged(entry),
        Homes {
            home: places.home.as_deref(),
            config: places.config_home.as_deref(),
        },
    );
    Some(Browser {
        id: id_for(id),
        former_names: other_names(names, &name),
        name,
        exe: exe.to_string_lossy().into_owned(),
        profiles: found.profiles,
        profile_order: found.seed,
        profile_sources: found.sources,
        extra_args,
        private_flag,
        icon_path: icon_of(entry),
        ..Default::default()
    })
}

fn other_names(names: &freedesktop_desktop_entry::Group, chosen: &str) -> Vec<String> {
    let Some((plain, localized)) = names.0.get("Name") else {
        return Vec::new();
    };
    let mut out: Vec<String> = Vec::new();
    for other in std::iter::once(plain)
        .chain(localized.values())
        .map(|n| n.trim())
    {
        if !other.is_empty() && other != chosen && !out.iter().any(|o| o == other) {
            out.push(other.to_owned());
        }
    }
    out
}

fn packaged(entry: &DesktopEntry) -> Packaged<'_> {
    fn named(value: Option<&str>) -> Option<&str> {
        value.map(str::trim).filter(|v| !v.is_empty())
    }
    if let Some(app) = named(entry.flatpak()) {
        Packaged::Flatpak(app)
    } else if let Some(snap) = named(entry.desktop_entry("X-SnapInstanceName")) {
        Packaged::Snap(snap)
    } else {
        Packaged::Native
    }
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
        return runs(named).then(|| named.to_path_buf());
    }
    if program.contains('/') {
        return None;
    }
    path.iter()
        .map(|dir| dir.join(program))
        .find(|candidate| runs(candidate))
}

fn runs(file: &Path) -> bool {
    std::fs::metadata(file).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

pub(crate) fn running_program(program: &str, args: &[String]) -> String {
    if base_name(program) != "env" {
        return program.to_owned();
    }
    let mut words = args.iter();
    while let Some(word) = words.next() {
        match word.as_str() {
            "-u" | "--unset" | "-C" | "--chdir" => {
                words.next();
            }
            _ if word.starts_with('-') || word.contains('=') => {}
            _ => return word.clone(),
        }
    }
    program.to_owned()
}

pub(crate) fn base_name(program: &str) -> &str {
    program.rsplit('/').next().unwrap_or(program)
}

fn as_words(name: &str) -> String {
    name.to_ascii_lowercase().replace(['.', '-', '_'], " ")
}

#[cfg(test)]
mod tests {
    use super::command_of as command;
    use super::*;
    use linkunbound_core::Profile;

    const STATE: &str =
        r#"{"profile":{"info_cache":{"Profile 1":{"name":"Work"},"Default":{"name":"Personal"}}}}"#;

    fn browsers_in(places: &Places) -> Vec<Browser> {
        scan(places).0
    }

    fn root_of(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("linkunbound-linux-{name}-{}", std::process::id()))
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = root_of(name);
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("bin")).expect("a scratch directory");
        dir
    }

    fn program(root: &Path, name: &str) -> PathBuf {
        let path = root.join("bin").join(name);
        std::fs::write(&path, "").expect("a fake program");
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755))
            .expect("an executable");
        path
    }

    fn write(root: &Path, relative: &str, text: &str) {
        let path = root.join(relative);
        std::fs::create_dir_all(path.parent().expect("a parent")).expect("a directory");
        std::fs::write(path, text).expect("a file");
    }

    fn browser_text(name: &str, exec: &str, extra: &str) -> String {
        format!(
            "[Desktop Entry]\nType=Application\nName={name}\nExec={exec}\nMimeType=x-scheme-handler/https;\n{extra}\n"
        )
    }

    fn places(root: &Path, data: &[&str]) -> Places {
        Places {
            data_dirs_first_wins: data.iter().map(|d| root.join(d)).collect(),
            path: vec![root.join("bin")],
            home: Some(root.join("home")),
            config_home: Some(root.join("home/.config")),
            locales: Vec::new(),
        }
    }

    fn lone_browser(scratch_name: &str, file: &str, exec: &str, extra: &str) -> Browser {
        let root = scratch(scratch_name);
        let first = exec.split_whitespace().next().expect("a program");
        if !first.starts_with('/') {
            program(&root, first);
        }
        write(
            &root,
            &format!("data/applications/{file}"),
            &browser_text("Some Browser", exec, extra),
        );
        let mut found = browsers_in(&places(&root, &["data"]));
        assert_eq!(found.len(), 1, "one browser expected in {scratch_name}");
        found.remove(0)
    }

    fn profiles_of(scratch_name: &str, file: &str, extra: &str, state_at: &str) -> Vec<Profile> {
        let root = scratch(scratch_name);
        program(&root, "launcher");
        write(&root, state_at, STATE);
        write(
            &root,
            &format!("data/applications/{file}"),
            &browser_text("Some Browser", "launcher %U", extra),
        );
        let mut found = browsers_in(&places(&root, &["data"]));
        assert_eq!(found.len(), 1);
        found.remove(0).profiles
    }

    fn strings(words: &[&str]) -> Vec<String> {
        words.iter().map(|w| (*w).to_owned()).collect()
    }

    #[test]
    fn a_hidden_entry_in_the_home_folder_masks_the_system_one() {
        let root = scratch("masking");
        program(&root, "firefox");
        write(
            &root,
            "home/applications/firefox.desktop",
            &browser_text("Firefox", "firefox %u", "Hidden=true"),
        );
        write(
            &root,
            "system/applications/firefox.desktop",
            &browser_text("Firefox", "firefox %u", ""),
        );
        assert!(browsers_in(&places(&root, &["home", "system"])).is_empty());
    }

    #[test]
    fn a_no_display_entry_in_the_home_folder_masks_the_system_one() {
        let root = scratch("masking-no-display");
        program(&root, "firefox");
        write(
            &root,
            "home/applications/firefox.desktop",
            &browser_text("Firefox", "firefox %u", "NoDisplay=true"),
        );
        write(
            &root,
            "system/applications/firefox.desktop",
            &browser_text("Firefox", "firefox %u", ""),
        );
        assert!(browsers_in(&places(&root, &["home", "system"])).is_empty());
    }

    #[test]
    fn the_first_data_folder_decides_when_two_entries_share_an_id() {
        let root = scratch("first-wins");
        program(&root, "firefox");
        write(
            &root,
            "home/applications/firefox.desktop",
            &browser_text("Mine", "firefox %u", ""),
        );
        write(
            &root,
            "system/applications/firefox.desktop",
            &browser_text("Theirs", "firefox %u", ""),
        );
        let found = browsers_in(&places(&root, &["home", "system"]));
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].name, "Mine");
    }

    #[test]
    fn entries_with_different_ids_in_different_folders_are_all_kept() {
        let root = scratch("both-kept");
        program(&root, "firefox");
        program(&root, "brave");
        write(
            &root,
            "home/applications/brave.desktop",
            &browser_text("Brave", "brave %u", ""),
        );
        write(
            &root,
            "system/applications/firefox.desktop",
            &browser_text("Firefox", "firefox %u", ""),
        );
        assert_eq!(browsers_in(&places(&root, &["home", "system"])).len(), 2);
    }

    #[test]
    fn an_entry_filed_only_as_a_web_browser_is_kept() {
        let root = scratch("category");
        program(&root, "midori");
        write(
            &root,
            "data/applications/midori.desktop",
            "[Desktop Entry]\nType=Application\nName=Midori\nExec=midori %u\nCategories=Network;WebBrowser;\n",
        );
        let found = browsers_in(&places(&root, &["data"]));
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].id, "midori");
    }

    #[test]
    fn an_entry_that_takes_neither_https_links_nor_the_browser_category_is_dropped() {
        let root = scratch("not-a-browser");
        program(&root, "gedit");
        write(
            &root,
            "data/applications/gedit.desktop",
            "[Desktop Entry]\nType=Application\nName=Gedit\nExec=gedit %U\nMimeType=text/plain;x-scheme-handler/http;\nCategories=Utility;TextEditor;\n",
        );
        assert!(browsers_in(&places(&root, &["data"])).is_empty());
    }

    #[test]
    fn entries_that_are_hidden_terminal_or_not_applications_are_dropped() {
        let root = scratch("filters");
        program(&root, "launcher");
        for (file, extra) in [
            ("nodisplay.desktop", "NoDisplay=true"),
            ("hidden.desktop", "Hidden=true"),
            ("terminal.desktop", "Terminal=true"),
        ] {
            write(
                &root,
                &format!("data/applications/{file}"),
                &browser_text("Dropped", "launcher %u", extra),
            );
        }
        write(
            &root,
            "data/applications/link.desktop",
            "[Desktop Entry]
Type=Link
Name=Link
Exec=launcher %u
MimeType=x-scheme-handler/https;
",
        );
        assert!(browsers_in(&places(&root, &["data"])).is_empty());
    }

    #[test]
    fn terminal_false_does_not_drop_a_browser() {
        let root = scratch("terminal-false");
        program(&root, "launcher");
        write(
            &root,
            "data/applications/kept.desktop",
            &browser_text("Kept", "launcher %u", "Terminal=false"),
        );
        assert_eq!(browsers_in(&places(&root, &["data"])).len(), 1);
    }

    #[test]
    fn an_entry_whose_try_exec_cannot_be_resolved_is_dropped() {
        let root = scratch("try-exec-missing");
        program(&root, "launcher");
        write(
            &root,
            "data/applications/gone.desktop",
            &browser_text("Gone", "launcher %u", "TryExec=not-installed"),
        );
        assert!(browsers_in(&places(&root, &["data"])).is_empty());
    }

    #[test]
    fn an_entry_whose_try_exec_resolves_is_kept() {
        let root = scratch("try-exec-present");
        let launcher = program(&root, "launcher");
        write(
            &root,
            "data/applications/by-name.desktop",
            &browser_text("By name", "launcher %u", "TryExec=launcher"),
        );
        write(
            &root,
            "data/applications/by-path.desktop",
            &browser_text(
                "By path",
                "launcher --by-path %u",
                &format!("TryExec={}", launcher.display()),
            ),
        );
        assert_eq!(browsers_in(&places(&root, &["data"])).len(), 2);
    }

    #[test]
    fn an_entry_whose_exec_program_cannot_be_resolved_is_dropped() {
        let root = scratch("exec-missing");
        write(
            &root,
            "data/applications/gone.desktop",
            &browser_text("Gone", "not-installed %u", ""),
        );
        write(
            &root,
            "data/applications/absolute.desktop",
            &browser_text("Absolute", "/nowhere/at/all/browser %u", ""),
        );
        assert!(browsers_in(&places(&root, &["data"])).is_empty());
    }

    #[test]
    fn an_entry_without_a_name_or_an_exec_is_dropped() {
        let root = scratch("incomplete");
        program(&root, "launcher");
        write(
            &root,
            "data/applications/nameless.desktop",
            "[Desktop Entry]\nType=Application\nExec=launcher %u\nMimeType=x-scheme-handler/https;\n",
        );
        write(
            &root,
            "data/applications/execless.desktop",
            "[Desktop Entry]\nType=Application\nName=No exec\nMimeType=x-scheme-handler/https;\n",
        );
        assert!(browsers_in(&places(&root, &["data"])).is_empty());
    }

    #[test]
    fn a_relative_program_resolves_through_the_path_to_an_absolute_exe() {
        let browser = lone_browser("relative-exe", "brave.desktop", "brave %U", "");
        let expected = root_of("relative-exe").join("bin/brave");
        assert!(Path::new(&browser.exe).is_absolute());
        assert_eq!(browser.exe, expected.to_string_lossy());
    }

    #[test]
    fn an_absolute_program_is_kept_as_the_exe() {
        let root = scratch("absolute-exe");
        let path = program(&root, "brave");
        let browser = lone_browser(
            "absolute-exe-run",
            "brave.desktop",
            &path.to_string_lossy(),
            "",
        );
        assert_eq!(browser.exe, path.to_string_lossy());
    }

    #[test]
    fn the_arguments_around_the_link_slot_are_kept_as_extra_args() {
        let browser = lone_browser(
            "extra-args",
            "brave.desktop",
            "brave --new-window %U --disable-gpu",
            "",
        );
        assert_eq!(
            browser.extra_args,
            strings(&["--new-window", "--disable-gpu"])
        );
    }

    #[test]
    fn tabears_own_entries_are_dropped_by_id() {
        let root = scratch("ours-by-id");
        program(&root, "launcher");
        for file in [
            "dev.rgdevment.linkunbound.desktop",
            "tabear.desktop",
            "linkunbound.desktop",
            "TaBear.desktop",
        ] {
            write(
                &root,
                &format!("data/applications/{file}"),
                &browser_text("Tabear", "launcher %u", ""),
            );
        }
        assert!(browsers_in(&places(&root, &["data"])).is_empty());
    }

    #[test]
    fn tabears_own_programs_are_dropped_whatever_the_entry_is_called() {
        let root = scratch("ours-by-program");
        program(&root, "linkunbound-shell");
        program(&root, "linkunbound-settings");
        write(
            &root,
            "data/applications/a.desktop",
            &browser_text("A", "linkunbound-shell %u", ""),
        );
        write(
            &root,
            "data/applications/b.desktop",
            &browser_text("B", "/usr/lib/tabear/linkunbound-settings", ""),
        );
        let installed = root.join("opt/linkunbound-shell");
        write(&root, "opt/linkunbound-shell", "");
        write(
            &root,
            "data/applications/c.desktop",
            &browser_text("C", &format!("{} %u", installed.display()), ""),
        );
        assert!(browsers_in(&places(&root, &["data"])).is_empty());
    }

    #[test]
    fn tabears_program_behind_env_is_dropped_too() {
        let root = scratch("ours-behind-env");
        program(&root, "env");
        program(&root, "linkunbound-shell");
        write(
            &root,
            "data/applications/wrapped.desktop",
            &browser_text("Wrapped", "env GDK_BACKEND=x11 linkunbound-shell %u", ""),
        );
        write(
            &root,
            "data/applications/unset.desktop",
            &browser_text("Unset", "env -u GDK_BACKEND linkunbound-shell %u", ""),
        );
        assert!(browsers_in(&places(&root, &["data"])).is_empty());
    }

    #[test]
    fn another_browser_behind_env_is_kept_and_keeps_its_private_flag() {
        let root = scratch("env-browser");
        let env = program(&root, "env");
        program(&root, "firefox");
        write(
            &root,
            "data/applications/wrapped.desktop",
            &browser_text("Wrapped", "env MOZ_ENABLE_WAYLAND=1 firefox %u", ""),
        );
        let found = browsers_in(&places(&root, &["data"]));
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].exe, env.to_string_lossy());
        assert_eq!(
            found[0].extra_args,
            strings(&["MOZ_ENABLE_WAYLAND=1", "firefox"])
        );
        assert_eq!(found[0].private_flag.as_deref(), Some("-private-window"));
    }

    #[test]
    fn the_private_flag_comes_from_the_desktop_id_read_as_words() {
        for (file, flag) in [
            ("microsoft-edge.desktop", Some("-inprivate")),
            ("com.google.Chrome.desktop", Some("--incognito")),
            ("org.mozilla.firefox.desktop", Some("-private-window")),
            ("acme-surfer.desktop", None),
        ] {
            let browser = lone_browser(&format!("flag-{file}"), file, "launcher %u", "");
            assert_eq!(browser.private_flag.as_deref(), flag, "{file}");
        }
    }

    #[test]
    fn the_private_flag_falls_back_to_the_program_when_the_id_says_nothing() {
        let browser = lone_browser("flag-program", "browser.desktop", "firefox %u", "");
        assert_eq!(browser.private_flag.as_deref(), Some("-private-window"));
    }

    #[test]
    fn the_browser_id_is_the_slug_of_the_desktop_id() {
        let browser = lone_browser("slug", "com.google.Chrome.desktop", "launcher %u", "");
        assert_eq!(browser.id, "com-google-chrome");
    }

    #[test]
    fn an_entry_in_a_subfolder_takes_its_path_as_its_id() {
        let root = scratch("subfolder");
        program(&root, "launcher");
        write(
            &root,
            "data/applications/kde/falkon.desktop",
            &browser_text("Falkon", "launcher %u", ""),
        );
        write(&root, "data/applications/kde/readme.txt", "not an entry");
        let found = browsers_in(&places(&root, &["data"]));
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].id, "kde-falkon");
    }

    #[test]
    fn an_entry_in_a_subfolder_is_masked_by_the_same_path_in_an_earlier_folder() {
        let root = scratch("subfolder-masking");
        program(&root, "launcher");
        write(
            &root,
            "home/applications/kde/falkon.desktop",
            &browser_text("Falkon", "launcher %u", "Hidden=true"),
        );
        write(
            &root,
            "system/applications/kde/falkon.desktop",
            &browser_text("Falkon", "launcher %u", ""),
        );
        assert!(browsers_in(&places(&root, &["home", "system"])).is_empty());
    }

    #[test]
    fn browsers_are_sorted_by_name_ignoring_case() {
        let root = scratch("sorted");
        program(&root, "launcher");
        for (file, name) in [
            ("a.desktop", "zeta"),
            ("b.desktop", "Alpha"),
            ("c.desktop", "beta"),
        ] {
            write(
                &root,
                &format!("data/applications/{file}"),
                &browser_text(name, &format!("launcher --{file} %u"), ""),
            );
        }
        let names: Vec<String> = browsers_in(&places(&root, &["data"]))
            .into_iter()
            .map(|b| b.name)
            .collect();
        assert_eq!(names, strings(&["Alpha", "beta", "zeta"]));
    }

    #[test]
    fn the_name_is_localized_with_the_places_locales() {
        let root = scratch("localized");
        program(&root, "launcher");
        write(
            &root,
            "data/applications/b.desktop",
            &browser_text("Browser", "launcher %u", "Name[es]=Navegador"),
        );
        let mut places = places(&root, &["data"]);
        assert_eq!(browsers_in(&places)[0].name, "Browser");
        places.locales = strings(&["es"]);
        assert_eq!(browsers_in(&places)[0].name, "Navegador");
    }

    #[test]
    fn the_icon_is_the_icon_key_and_absent_when_blank() {
        let with = lone_browser("icon-with", "a.desktop", "launcher %u", "Icon=my-browser");
        let blank = lone_browser("icon-blank", "a.desktop", "launcher %u", "Icon=  ");
        let without = lone_browser("icon-without", "a.desktop", "launcher %u", "");
        assert_eq!(with.icon_path.as_deref(), Some("my-browser"));
        assert_eq!(blank.icon_path, None);
        assert_eq!(without.icon_path, None);
    }

    #[test]
    fn a_native_chromium_reads_its_profiles_from_the_config_home() {
        let profiles = profiles_of(
            "profiles-native",
            "google-chrome.desktop",
            "",
            "home/.config/google-chrome/Local State",
        );
        let names: Vec<&str> = profiles.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, ["Personal", "Work"]);
        assert_eq!(profiles[0].id, "Default");
        assert_eq!(
            profiles[1].args,
            strings(&[
                "--profile-directory=Profile 1",
                "--ignore-profile-directory-if-not-exists"
            ])
        );
    }

    #[test]
    fn the_most_specific_chromium_marker_picks_the_config_folder() {
        let profiles = profiles_of(
            "profiles-beta",
            "google-chrome-beta.desktop",
            "",
            "home/.config/google-chrome-beta/Local State",
        );
        assert_eq!(profiles.len(), 2);
        let stable = profiles_of(
            "profiles-beta-wrong",
            "google-chrome-beta.desktop",
            "",
            "home/.config/google-chrome/Local State",
        );
        assert!(stable.is_empty());
    }

    #[test]
    fn a_flatpak_chromium_reads_its_profiles_from_its_sandbox() {
        let profiles = profiles_of(
            "profiles-flatpak",
            "org.chromium.Chromium.desktop",
            "X-Flatpak=org.chromium.Chromium",
            "home/.var/app/org.chromium.Chromium/config/chromium/Local State",
        );
        assert_eq!(profiles.len(), 2);
    }

    #[test]
    fn a_flatpak_chromium_does_not_read_the_native_config() {
        let profiles = profiles_of(
            "profiles-flatpak-native",
            "org.chromium.Chromium.desktop",
            "X-Flatpak=org.chromium.Chromium",
            "home/.config/chromium/Local State",
        );
        assert!(profiles.is_empty());
    }

    #[test]
    fn a_snap_chromium_reads_its_profiles_from_the_common_folder() {
        let profiles = profiles_of(
            "profiles-snap-common",
            "chromium.desktop",
            "X-SnapInstanceName=chromium",
            "home/snap/chromium/common/chromium/Local State",
        );
        assert_eq!(profiles.len(), 2);
    }

    #[test]
    fn a_snap_chromium_reads_its_profiles_from_the_current_config_folder() {
        let profiles = profiles_of(
            "profiles-snap-current",
            "chromium.desktop",
            "X-SnapInstanceName=chromium",
            "home/snap/chromium/current/.config/chromium/Local State",
        );
        assert_eq!(profiles.len(), 2);
    }

    #[test]
    fn a_browser_that_is_not_chromium_has_no_profiles_even_with_a_config_folder() {
        let profiles = profiles_of(
            "profiles-firefox",
            "firefox.desktop",
            "",
            "home/.config/firefox/Local State",
        );
        assert!(profiles.is_empty());
    }

    #[test]
    fn a_chromium_without_a_local_state_has_no_profiles() {
        let browser = lone_browser(
            "profiles-missing",
            "google-chrome.desktop",
            "launcher %u",
            "",
        );
        assert!(browser.profiles.is_empty());
    }

    #[test]
    fn plain_words_split_into_the_program_and_its_arguments() {
        assert_eq!(
            command("firefox --new-window %u"),
            Some(("firefox".to_owned(), strings(&["--new-window"])))
        );
    }

    #[test]
    fn every_field_code_is_dropped() {
        assert_eq!(
            command("b %u %U %f %F %i %c %k %d %D %n %N %v %m"),
            Some(("b".to_owned(), Vec::new()))
        );
    }

    #[test]
    fn a_quoted_program_keeps_its_spaces() {
        assert_eq!(
            command(r#""/opt/My Browser/browser" --flag %u"#),
            Some(("/opt/My Browser/browser".to_owned(), strings(&["--flag"])))
        );
    }

    #[test]
    fn escapes_inside_quotes_are_resolved_and_others_kept() {
        assert_eq!(
            command(r#"b "a\"b" "c\\d" "e\$f" "g\nh""#),
            Some(("b".to_owned(), strings(&["a\"b", "c\\d", "e$f", "g\\nh"])))
        );
    }

    #[test]
    fn a_backslash_outside_quotes_escapes_the_next_character() {
        assert_eq!(
            command(r"b a\ b"),
            Some(("b".to_owned(), strings(&["a b"])))
        );
    }

    #[test]
    fn a_quoted_field_code_is_kept_verbatim() {
        assert_eq!(
            command(r#"b "%u" "100%%""#),
            Some(("b".to_owned(), strings(&["%u", "100%%"])))
        );
    }

    #[test]
    fn a_doubled_percent_becomes_a_single_one() {
        assert_eq!(
            command("b --title=100%% %u"),
            Some(("b".to_owned(), strings(&["--title=100%"])))
        );
    }

    #[test]
    fn a_word_with_an_embedded_field_code_makes_the_whole_command_unusable() {
        assert_eq!(command("b --url=%u"), None);
        assert_eq!(command("b --x=%z"), None);
        assert_eq!(command("b 50%"), None);
    }

    #[test]
    fn an_empty_or_unterminated_command_is_unusable() {
        assert_eq!(command(""), None);
        assert_eq!(command("   "), None);
        assert_eq!(command("%u"), None);
        assert_eq!(command(r#"b "unterminated"#), None);
    }

    #[test]
    fn the_flatpak_command_loses_its_forwarding_markers() {
        assert_eq!(
            command(
                "/usr/bin/flatpak run --branch=stable --arch=x86_64 --command=chromium --file-forwarding org.chromium.Chromium @@u %U @@"
            ),
            Some((
                "/usr/bin/flatpak".to_owned(),
                strings(&[
                    "run",
                    "--branch=stable",
                    "--arch=x86_64",
                    "--command=chromium",
                    "org.chromium.Chromium"
                ])
            ))
        );
    }

    #[test]
    fn resolving_rejects_blank_relative_paths_and_missing_programs() {
        let root = scratch("resolving");
        program(&root, "real");
        let path = vec![root.join("bin")];
        assert!(resolved("real", &path).is_some());
        assert!(resolved("  real ", &path).is_some());
        assert!(resolved("", &path).is_none());
        assert!(resolved("missing", &path).is_none());
        assert!(resolved("bin/real", &path).is_none());
        assert!(resolved(&root.join("bin").to_string_lossy(), &path).is_none());
    }

    #[test]
    fn a_program_that_is_there_but_cannot_run_is_not_offered() {
        let root = scratch("not-executable");
        let path = root.join("bin").join("stale-browser");
        std::fs::write(&path, "").expect("a leftover file");
        write(
            &root,
            "data/applications/stale.desktop",
            &browser_text("Stale", "stale-browser %u", ""),
        );
        assert!(browsers_in(&places(&root, &["data"])).is_empty());
    }

    #[test]
    fn an_ubuntu_gettext_domain_does_not_change_the_name_read() {
        let browser = lone_browser(
            "gettext-domain",
            "translated.desktop",
            "firefox %u",
            "X-Ubuntu-Gettext-Domain=firefox",
        );
        assert_eq!(browser.name, "Some Browser");
    }

    fn chrome_alias_places(root: &Path, later: &str, later_exec: &str) -> Places {
        let system_exec = format!("{} %U", root.join("bin/google-chrome-stable").display());
        write(
            root,
            "system/applications/com.google.Chrome.desktop",
            &browser_text("Google Chrome", &system_exec, "NoDisplay=true"),
        );
        write(
            root,
            "system/applications/google-chrome.desktop",
            &browser_text("Google Chrome", &system_exec, ""),
        );
        write(
            root,
            &format!("{later}/applications/com.google.Chrome.desktop"),
            &browser_text("Google Chrome", later_exec, "X-Flatpak=com.google.Chrome"),
        );
        places(root, &["system", later])
    }

    fn sorted_ids(found: Vec<Browser>) -> Vec<String> {
        let mut ids: Vec<String> = found.into_iter().map(|b| b.id).collect();
        ids.sort();
        ids
    }

    #[test]
    fn the_exports_folders_are_appended_after_the_given_ones() {
        let given = vec![PathBuf::from("/a"), PathBuf::from("/b")];
        let out = with_exports(given, Some(Path::new("/home/me")));
        let expected: Vec<PathBuf> = [
            "/a",
            "/b",
            "/home/me/.local/share",
            "/home/me/.local/share/flatpak/exports/share",
            "/var/lib/flatpak/exports/share",
            "/var/lib/snapd/desktop",
        ]
        .map(PathBuf::from)
        .to_vec();
        assert_eq!(out, expected);
    }

    #[test]
    fn an_exports_folder_already_listed_is_not_added_twice() {
        let given: Vec<PathBuf> = ["/home/me/.local/share", "/var/lib/snapd/desktop"]
            .map(PathBuf::from)
            .to_vec();
        let out = with_exports(given, Some(Path::new("/home/me")));
        let expected: Vec<PathBuf> = [
            "/home/me/.local/share",
            "/var/lib/snapd/desktop",
            "/home/me/.local/share/flatpak/exports/share",
            "/var/lib/flatpak/exports/share",
        ]
        .map(PathBuf::from)
        .to_vec();
        assert_eq!(out, expected);
    }

    #[test]
    fn without_a_home_only_the_system_exports_are_appended() {
        let out = with_exports(Vec::new(), None);
        let expected: Vec<PathBuf> = ["/var/lib/flatpak/exports/share", "/var/lib/snapd/desktop"]
            .map(PathBuf::from)
            .to_vec();
        assert_eq!(out, expected);
    }

    #[test]
    fn a_native_alias_does_not_hide_the_flatpak_of_the_same_browser() {
        let root = scratch("alias-flatpak");
        program(&root, "google-chrome-stable");
        program(&root, "flatpak");
        let places = chrome_alias_places(
            &root,
            "flatpak/exports/share",
            "flatpak run com.google.Chrome @@u %U @@",
        );
        assert_eq!(
            sorted_ids(browsers_in(&places)),
            strings(&["com-google-chrome", "google-chrome"])
        );
    }

    #[test]
    fn a_native_alias_hides_a_later_entry_that_runs_the_same_command() {
        let root = scratch("alias-same-exec");
        let exec = format!("{} %U", root.join("bin/google-chrome-stable").display());
        program(&root, "google-chrome-stable");
        let places = chrome_alias_places(&root, "flatpak/exports/share", &exec);
        assert_eq!(
            sorted_ids(browsers_in(&places)),
            strings(&["google-chrome"])
        );
    }

    #[test]
    fn a_native_alias_hides_a_later_entry_in_another_system_folder() {
        let root = scratch("alias-same-shelf");
        program(&root, "google-chrome-stable");
        program(&root, "flatpak");
        let places = chrome_alias_places(&root, "other", "flatpak run com.google.Chrome @@u %U @@");
        assert_eq!(
            sorted_ids(browsers_in(&places)),
            strings(&["google-chrome"])
        );
    }

    #[test]
    fn a_visible_alias_that_runs_the_same_command_is_offered_once() {
        let root = scratch("alias-visible");
        program(&root, "google-chrome-stable");
        for file in ["google-chrome.desktop", "com.google.Chrome.desktop"] {
            write(
                &root,
                &format!("data/applications/{file}"),
                &browser_text("Google Chrome", "google-chrome-stable %U", ""),
            );
        }
        assert_eq!(
            sorted_ids(browsers_in(&places(&root, &["data"]))),
            strings(&["com-google-chrome"])
        );
    }

    #[test]
    fn a_deleted_entry_hides_the_flatpak_even_without_an_exec() {
        let root = scratch("alias-deleted");
        program(&root, "flatpak");
        write(
            &root,
            "home/applications/com.google.Chrome.desktop",
            "[Desktop Entry]\nHidden=true\n",
        );
        write(
            &root,
            "flatpak/exports/share/applications/com.google.Chrome.desktop",
            &browser_text(
                "Google Chrome",
                "flatpak run com.google.Chrome @@u %U @@",
                "X-Flatpak=com.google.Chrome",
            ),
        );
        let places = places(&root, &["home", "flatpak/exports/share"]);
        assert!(browsers_in(&places).is_empty());
    }

    #[test]
    fn the_same_flatpak_id_seen_in_two_export_folders_is_offered_once() {
        let root = scratch("flatpak-twice");
        program(&root, "flatpak");
        for (dir, exec) in [
            (
                "user/exports/share",
                "flatpak run com.google.Chrome @@u %U @@",
            ),
            (
                "system/exports/share",
                "flatpak run --user com.google.Chrome @@u %U @@",
            ),
        ] {
            write(
                &root,
                &format!("{dir}/applications/com.google.Chrome.desktop"),
                &browser_text("Google Chrome", exec, "X-Flatpak=com.google.Chrome"),
            );
        }
        let found = browsers_in(&places(
            &root,
            &["user/exports/share", "system/exports/share"],
        ));
        assert_eq!(sorted_ids(found), strings(&["com-google-chrome"]));
    }

    #[test]
    fn the_other_names_of_an_entry_are_its_former_names() {
        let root = scratch("former-names");
        program(&root, "launcher");
        write(
            &root,
            "data/applications/b.desktop",
            &browser_text(
                "Web Browser",
                "launcher %u",
                "Name[es]=Navegador\nName[de]=Webbrowser\nName[fr]=Navegador",
            ),
        );
        let mut places = places(&root, &["data"]);
        places.locales = strings(&["es"]);
        let found = browsers_in(&places);
        assert_eq!(found[0].name, "Navegador");
        let mut former = found[0].former_names.clone();
        former.sort();
        assert_eq!(former, strings(&["Web Browser", "Webbrowser"]));
    }

    #[test]
    fn an_entry_with_a_single_name_has_no_former_names() {
        let browser = lone_browser("former-none", "a.desktop", "launcher %u", "");
        assert!(browser.former_names.is_empty());
    }

    #[test]
    fn a_firefox_entry_carries_its_profile_order_and_sources() {
        let root = scratch("firefox-order");
        program(&root, "firefox");
        let folder = "home/.mozilla/firefox";
        for dir in ["a1.alpha", "z1.zeta"] {
            std::fs::create_dir_all(root.join(folder).join(dir)).expect("a profile folder");
        }
        write(
            &root,
            &format!("{folder}/profiles.ini"),
            "[Profile0]\nName=Alpha\nIsRelative=1\nPath=a1.alpha\n\n[Profile1]\nName=Zeta\nIsRelative=1\nPath=z1.zeta\nDefault=1\n",
        );
        write(
            &root,
            "data/applications/firefox.desktop",
            &browser_text("Firefox", "firefox %u", ""),
        );
        let found = browsers_in(&places(&root, &["data"]));
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].profile_order, strings(&["z1.zeta", "a1.alpha"]));
        assert_eq!(
            found[0].profile_sources,
            vec![root.join(folder).join("profiles.ini")]
        );
        let names: Vec<&str> = found[0].profiles.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, ["Zeta", "Alpha"]);
    }
}
