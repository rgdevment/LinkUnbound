use std::collections::HashMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;

use linkunbound_core::OWN_SCHEMES;

const RESIDENT: &str = "linkunbound-shell";

const ENTRIES_BY_APP_ID_THEN_PRODUCT: [&str; 2] =
    ["dev.rgdevment.linkunbound.desktop", "tabear.desktop"];

fn is_one_of_ours(id: &str) -> bool {
    ENTRIES_BY_APP_ID_THEN_PRODUCT.contains(&id)
}

pub const SCHEMES: [&str; 2] = ["http", "https"];

const DOCUMENTS: [&str; 2] = ["text/html", "application/xhtml+xml"];

const SUFFIX: &str = ".desktop";

const DEFAULTS: &str = "Default Applications";

fn scheme_type(scheme: &str) -> String {
    format!("x-scheme-handler/{scheme}")
}

/// No browser can open our own schemes, so their default is never shared with one nor handed back.
fn is_our_own_scheme(mime: &str) -> bool {
    OWN_SCHEMES.iter().any(|own| mime == scheme_type(own))
}

fn every_type() -> Vec<String> {
    SCHEMES
        .iter()
        .map(|scheme| scheme_type(scheme))
        .chain(DOCUMENTS.iter().map(|&document| document.to_owned()))
        .collect()
}

#[derive(Debug, Clone, Default)]
struct Desk {
    overrides_for_tests: Vec<(&'static str, OsString)>,
}

impl Desk {
    fn var(&self, name: &str) -> Option<OsString> {
        self.overrides_for_tests
            .iter()
            .find(|(told, _)| *told == name)
            .map(|(_, value)| value.clone())
            .or_else(|| std::env::var_os(name))
            .filter(|value| !value.is_empty())
    }

    fn home(&self) -> Option<PathBuf> {
        self.var("HOME").map(PathBuf::from)
    }

    fn config_home(&self) -> Option<PathBuf> {
        self.var("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .or_else(|| self.home().map(|home| home.join(".config")))
    }

    fn data_home(&self) -> Option<PathBuf> {
        self.var("XDG_DATA_HOME")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .or_else(|| self.home().map(|home| home.join(".local/share")))
    }

    fn data_dirs(&self) -> Vec<PathBuf> {
        let dirs = self
            .var("XDG_DATA_DIRS")
            .unwrap_or_else(|| OsString::from("/usr/local/share:/usr/share"));
        std::env::split_paths(&dirs)
            .filter(|path| path.is_absolute())
            .collect()
    }

    fn application_dirs(&self) -> Vec<PathBuf> {
        self.data_home()
            .into_iter()
            .chain(self.data_dirs())
            .map(|dir| dir.join("applications"))
            .collect()
    }

    fn mimeapps(&self) -> Option<PathBuf> {
        self.config_home().map(|dir| dir.join("mimeapps.list"))
    }

    fn command(&self, program: &str) -> Command {
        let mut command = Command::new(program);
        for (name, value) in &self.overrides_for_tests {
            command.env(name, value);
        }
        command
    }

    fn ask(&self, program: &str, args: &[&str]) -> Option<String> {
        let output = self.command(program).args(args).output().ok()?;
        output
            .status
            .success()
            .then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned())
            .filter(|said| !said.is_empty())
    }

    fn run(&self, program: &str, args: &[&str]) -> bool {
        self.command(program)
            .args(args)
            .output()
            .is_ok_and(|output| output.status.success())
    }

    fn entry_path(&self, id: &str) -> Option<PathBuf> {
        self.application_dirs()
            .into_iter()
            .map(|dir| dir.join(id))
            .find(|path| path.is_file())
    }

    fn is_installed(&self, id: &str) -> bool {
        self.entry_path(id).is_some()
    }

    fn our_entry(&self) -> Option<(String, Entry)> {
        ENTRIES_BY_APP_ID_THEN_PRODUCT.iter().find_map(|id| {
            let text = std::fs::read_to_string(self.entry_path(id)?).ok()?;
            let entry = Entry::parse(&text);
            entry
                .opens_web_links_in_the_resident()
                .then(|| ((*id).to_owned(), entry))
        })
    }

    // The name the desktop shows for an entry, or its id when the entry names nothing.
    fn holder_of(&self, id: &str) -> Holder {
        let entry = self
            .entry_path(id)
            .and_then(|path| std::fs::read_to_string(path).ok())
            .map(|text| Entry::parse(&text))
            .unwrap_or_default();
        Holder {
            name: entry
                .name
                .unwrap_or_else(|| id.strip_suffix(SUFFIX).unwrap_or(id).to_owned()),
            icon: entry.icon,
            id: id.to_owned(),
        }
    }

    fn which(&self, program: &str) -> Option<PathBuf> {
        let program = Path::new(program);
        if program.is_absolute() {
            return program.is_file().then(|| program.to_path_buf());
        }
        let path = self.var("PATH")?;
        std::env::split_paths(&path)
            .map(|dir| dir.join(program))
            .find(|candidate| candidate.is_file())
    }
}

/// The app a type goes to: its desktop id, the name the desktop shows and its `Icon=` as written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Holder {
    pub id: String,
    pub name: String,
    pub icon: Option<String>,
}

#[derive(Debug, Default, PartialEq, Eq)]
struct Entry {
    name: Option<String>,
    icon: Option<String>,
    program: Option<String>,
    takes_a_url: bool,
    types: Vec<String>,
}

impl Entry {
    fn parse(text: &str) -> Self {
        let mut entry = Self::default();
        let mut in_main_group = false;
        for line in text.lines().map(str::trim) {
            if line.starts_with('[') {
                in_main_group = line == "[Desktop Entry]";
                continue;
            }
            let Some((key, value)) = line.split_once('=').filter(|_| in_main_group) else {
                continue;
            };
            match key.trim() {
                "Exec" => {
                    let mut words = value.split_whitespace();
                    entry.program = words.next().map(|word| word.trim_matches('"').to_owned());
                    entry.takes_a_url = words.any(|word| word == "%u" || word == "%U");
                }
                "MimeType" => entry.types = list(value),
                "Name" => {
                    entry.name = Some(value.trim().to_owned()).filter(|name| !name.is_empty())
                }
                "Icon" => {
                    entry.icon = Some(value.trim().to_owned()).filter(|icon| !icon.is_empty())
                }
                _ => {}
            }
        }
        entry
    }

    fn runs_the_resident(&self) -> bool {
        self.program
            .as_deref()
            .and_then(|program| Path::new(program).file_name())
            .is_some_and(|name| name == RESIDENT)
    }

    fn opens_web_links_in_the_resident(&self) -> bool {
        self.runs_the_resident()
            && self.takes_a_url
            && SCHEMES
                .iter()
                .all(|scheme| self.types.contains(&scheme_type(scheme)))
    }
}

fn list(value: &str) -> Vec<String> {
    value
        .split(';')
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .map(str::to_owned)
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct MimeApps {
    lines_kept_verbatim: Vec<String>,
}

impl MimeApps {
    fn parse(text: &str) -> Self {
        Self {
            lines_kept_verbatim: text.lines().map(str::to_owned).collect(),
        }
    }

    fn read(path: &Path) -> Self {
        Self::parse(&std::fs::read_to_string(path).unwrap_or_default())
    }

    fn render(&self) -> String {
        let mut text = self.lines_kept_verbatim.join("\n");
        text.push('\n');
        text
    }

    fn defaults_group(&self) -> Option<(usize, usize)> {
        let lines = &self.lines_kept_verbatim;
        let header = format!("[{DEFAULTS}]");
        let start = lines.iter().position(|line| line.trim() == header)?;
        let end = lines[start + 1..]
            .iter()
            .position(|line| line.trim_start().starts_with('['))
            .map_or(lines.len(), |offset| start + 1 + offset);
        Some((start, end))
    }

    fn default_line(&self, mime: &str) -> Option<usize> {
        let (start, end) = self.defaults_group()?;
        (start + 1..end).find(|&at| {
            self.lines_kept_verbatim[at]
                .split_once('=')
                .is_some_and(|(key, _)| key.trim() == mime)
        })
    }

    fn defaults_for(&self, mime: &str) -> Vec<String> {
        self.default_line(mime)
            .and_then(|at| self.lines_kept_verbatim[at].split_once('='))
            .map(|(_, value)| list(value))
            .unwrap_or_default()
    }

    fn keys(&self) -> Vec<String> {
        let Some((start, end)) = self.defaults_group() else {
            return Vec::new();
        };
        self.lines_kept_verbatim[start + 1..end]
            .iter()
            .filter_map(|line| line.split_once('='))
            .map(|(key, _)| key.trim().to_owned())
            .filter(|key| !key.is_empty() && !key.starts_with('#'))
            .collect()
    }

    fn set_defaults(&mut self, mime: &str, ids: &[String]) {
        let at = self.default_line(mime);
        let group = self.defaults_group();
        let lines = &mut self.lines_kept_verbatim;
        if ids.is_empty() {
            if let Some(at) = at {
                lines.remove(at);
            }
            return;
        }
        let line = format!("{mime}={};", ids.join(";"));
        match (at, group) {
            (Some(at), _) => lines[at] = line,
            (None, Some((_, end))) => {
                let mut at = end;
                while at > 0 && lines[at - 1].trim().is_empty() {
                    at -= 1;
                }
                lines.insert(at, line);
            }
            (None, None) => {
                if lines.last().is_some_and(|last| !last.trim().is_empty()) {
                    lines.push(String::new());
                }
                lines.push(format!("[{DEFAULTS}]"));
                lines.push(line);
            }
        }
    }
}

fn others_in_order(candidates: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut seen = Vec::new();
    for id in candidates {
        if !is_one_of_ours(&id) && !seen.contains(&id) {
            seen.push(id);
        }
    }
    seen
}

// The desktop takes the first id still installed, so once the package is gone links fall back to these.
fn keep_previous_behind_ours(
    file: &mut MimeApps,
    ours: &str,
    before: &HashMap<String, Vec<String>>,
) {
    for mime in file.keys() {
        if is_our_own_scheme(&mime) {
            continue;
        }
        let now = file.defaults_for(&mime);
        if now.first().map(String::as_str) != Some(ours) {
            continue;
        }
        let earlier = before.get(&mime).cloned().unwrap_or_default();
        let behind = others_in_order(earlier.into_iter().chain(now.iter().skip(1).cloned()));
        let ids = std::iter::once(ours.to_owned())
            .chain(behind)
            .collect::<Vec<_>>();
        file.set_defaults(&mime, &ids);
    }
}

fn drop_ours(file: &mut MimeApps) {
    for mime in file.keys() {
        if is_our_own_scheme(&mime) {
            continue;
        }
        let now = file.defaults_for(&mime);
        if now.iter().any(|id| is_one_of_ours(id)) {
            file.set_defaults(&mime, &others_in_order(now));
        }
    }
}

fn write(path: &Path, file: &MimeApps) -> Result<(), String> {
    let followed_through_links = path.canonicalize().ok();
    let path = followed_through_links.as_deref().unwrap_or(path);
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let spare = path.with_extension("list.new");
    std::fs::write(&spare, file.render()).map_err(|e| e.to_string())?;
    std::fs::rename(&spare, path).map_err(|e| e.to_string())
}

fn default_for(desk: &Desk, mime: &str) -> Option<String> {
    desk.ask("xdg-mime", &["query", "default", mime])
        .or_else(|| {
            MimeApps::read(&desk.mimeapps()?)
                .defaults_for(mime)
                .into_iter()
                .find(|id| desk.is_installed(id))
        })
}

fn browser_of(desk: &Desk) -> Option<String> {
    desk.ask("xdg-settings", &["get", "default-web-browser"])
        .or_else(|| default_for(desk, &scheme_type("https")))
}

fn is_kde(current_desktop: &str) -> bool {
    current_desktop
        .split(':')
        .any(|name| name.eq_ignore_ascii_case("KDE"))
}

fn browser_application_in(kdeglobals: &str) -> Option<String> {
    let mut in_general = false;
    for line in kdeglobals.lines().map(str::trim) {
        if line.starts_with('[') {
            in_general = line == "[General]";
            continue;
        }
        let Some((key, value)) = line.split_once('=').filter(|_| in_general) else {
            continue;
        };
        let key = key.trim();
        let name = key.split_once('[').map_or(key, |(name, _)| name);
        if name == "BrowserApplication" {
            return Some(value.trim().to_owned()).filter(|value| !value.is_empty());
        }
    }
    None
}

fn kde_hands_links_elsewhere(desk: &Desk, ours: &str) -> bool {
    let on_kde = desk
        .var("XDG_CURRENT_DESKTOP")
        .is_some_and(|names| is_kde(&names.to_string_lossy()));
    let browser = on_kde
        .then(|| desk.config_home())
        .flatten()
        .and_then(|dir| std::fs::read_to_string(dir.join("kdeglobals")).ok())
        .and_then(|text| browser_application_in(&text));
    browser.is_some_and(|app| app != ours && format!("{app}{SUFFIX}") != ours)
}

// Not `xdg-settings check`: on KDE it also wants `text/html`, which the desktop's panel leaves alone.
fn is_default_at(desk: &Desk) -> bool {
    let Some((ours, _)) = desk.our_entry() else {
        return false;
    };
    SCHEMES
        .iter()
        .all(|scheme| default_for(desk, &scheme_type(scheme)).as_deref() == Some(ours.as_str()))
        && !kde_hands_links_elsewhere(desk, &ours)
}

/// Each scheme and document type, whether ours holds it, and the name of the entry that does.
fn report_at(desk: &Desk) -> Vec<(String, bool, Option<Holder>)> {
    let ours = desk.our_entry().map(|(id, _)| id);
    SCHEMES
        .iter()
        .map(|&scheme| (scheme, scheme_type(scheme)))
        .chain(
            DOCUMENTS
                .iter()
                .map(|&document| (document, document.to_owned())),
        )
        .map(|(told, mime)| {
            let holder = default_for(desk, &mime);
            let held = ours.is_some() && holder == ours;
            let owner = holder.map(|id| desk.holder_of(&id));
            (told.to_owned(), held, owner)
        })
        .collect()
}

fn installed_entry_runs_the_resident_beside(desk: &Desk, beside: Option<&Path>) -> bool {
    let launched = desk
        .our_entry()
        .and_then(|(_, entry)| entry.program)
        .and_then(|program| desk.which(&program))
        .and_then(|path| path.canonicalize().ok());
    let resident = beside
        .map(|dir| dir.join(RESIDENT))
        .and_then(|path| path.canonicalize().ok());
    launched.is_some() && launched == resident
}

fn beside_this_executable() -> Option<PathBuf> {
    crate::resident::as_installed(std::env::current_exe().ok()?)
        .canonicalize()
        .ok()?
        .parent()
        .map(Path::to_path_buf)
}

fn point_by_hand(desk: &Desk, ours: &str, types: &[String]) -> Result<(), String> {
    let path = desk.mimeapps().ok_or_else(|| "ownPathUnknown".to_owned())?;
    let mut file = MimeApps::read(&path);
    for mime in types {
        let ids = std::iter::once(ours.to_owned())
            .chain(others_in_order(file.defaults_for(mime)))
            .collect::<Vec<_>>();
        file.set_defaults(mime, &ids);
    }
    write(&path, &file)
}

fn defaults_before(desk: &Desk, earlier: &MimeApps) -> HashMap<String, Vec<String>> {
    let browser = browser_of(desk);
    earlier
        .keys()
        .into_iter()
        .chain(every_type())
        .map(|mime| {
            let had = default_for(desk, &mime)
                .into_iter()
                .chain(earlier.defaults_for(&mime))
                .chain(browser.clone());
            let kept = others_in_order(had);
            (mime, kept)
        })
        .collect()
}

fn register_at(desk: &Desk, beside: Option<&Path>) -> Result<(), String> {
    if !installed_entry_runs_the_resident_beside(desk, beside) {
        return Err("notBundled".to_owned());
    }
    let (ours, _) = desk.our_entry().ok_or_else(|| "notBundled".to_owned())?;
    let path = desk.mimeapps().ok_or_else(|| "ownPathUnknown".to_owned())?;
    let before = defaults_before(desk, &MimeApps::read(&path));

    let types = every_type();
    let _ = desk.run("xdg-settings", &["set", "default-web-browser", &ours]);
    let mut args = vec!["default", ours.as_str()];
    args.extend(types.iter().map(String::as_str));
    let _ = desk.run("xdg-mime", &args);
    // xdg-utils missing, or sent down its generic path by `$BROWSER`, shows in the result rather than the exit code.
    if default_for(desk, &scheme_type("https")).as_deref() != Some(ours.as_str()) {
        point_by_hand(desk, &ours, &types)?;
    }

    let written = MimeApps::read(&path);
    let mut file = written.clone();
    keep_previous_behind_ours(&mut file, &ours, &before);
    if file != written {
        write(&path, &file)?;
    }
    if is_default_at(desk) {
        Ok(())
    } else {
        Err("defaultNoAnswer".to_owned())
    }
}

fn handed_back_to(desk: &Desk) -> Option<String> {
    let kept = MimeApps::read(&desk.mimeapps()?).defaults_for(&scheme_type("https"));
    let cached = desk
        .application_dirs()
        .into_iter()
        .filter_map(|dir| std::fs::read_to_string(dir.join("mimeinfo.cache")).ok())
        .flat_map(|text| handlers_in_cache(&text, &scheme_type("https")));
    others_in_order(kept.into_iter().chain(cached))
        .into_iter()
        .find(|id| desk.is_installed(id))
}

fn unregister_at(desk: &Desk) -> Result<(), String> {
    if desk.our_entry().is_none() {
        return Err("notBundled".to_owned());
    }
    let path = desk.mimeapps().ok_or_else(|| "ownPathUnknown".to_owned())?;
    if !is_default_at(desk) {
        let written = MimeApps::read(&path);
        let mut file = written.clone();
        drop_ours(&mut file);
        return if file == written {
            Ok(())
        } else {
            write(&path, &file)
        };
    }
    let back = handed_back_to(desk).ok_or_else(|| "noPreviousBrowser".to_owned())?;
    let earlier = MimeApps::read(&path);

    let _ = desk.run("xdg-settings", &["set", "default-web-browser", &back]);
    for document in DOCUMENTS {
        let to = others_in_order(earlier.defaults_for(document))
            .into_iter()
            .find(|id| desk.is_installed(id))
            .unwrap_or_else(|| back.clone());
        let _ = desk.run("xdg-mime", &["default", &to, document]);
    }

    let written = MimeApps::read(&path);
    let mut file = written.clone();
    drop_ours(&mut file);
    for scheme in SCHEMES {
        let mime = scheme_type(scheme);
        if file.defaults_for(&mime).is_empty() {
            file.set_defaults(&mime, std::slice::from_ref(&back));
        }
    }
    if file != written {
        write(&path, &file)?;
    }
    if is_default_at(desk) {
        Err("defaultNoAnswer".to_owned())
    } else {
        Ok(())
    }
}

fn handlers_in_cache(text: &str, mime: &str) -> Vec<String> {
    text.lines()
        .filter_map(|line| line.split_once('='))
        .find(|(key, _)| key.trim() == mime)
        .map(|(_, value)| list(value))
        .unwrap_or_default()
}

fn default_apps_panel(current_desktop: &str) -> Option<(&'static str, &'static [&'static str])> {
    let names = current_desktop
        .split(':')
        .map(str::to_ascii_uppercase)
        .collect::<Vec<_>>();
    if names.iter().any(|name| name == "KDE") {
        return Some(("systemsettings", &["kcm_componentchooser"]));
    }
    if names.iter().any(|name| name == "GNOME" || name == "UNITY") {
        return Some(("gnome-control-center", &["applications"]));
    }
    None
}

#[must_use]
pub fn is_bundled() -> bool {
    installed_entry_runs_the_resident_beside(&Desk::default(), beside_this_executable().as_deref())
}

#[must_use]
pub fn is_default_browser() -> bool {
    is_default_at(&Desk::default())
}

#[must_use]
pub fn association_report() -> Vec<(String, bool, Option<Holder>)> {
    report_at(&Desk::default())
}

#[must_use]
pub fn desktop_id() -> Option<String> {
    Desk::default().our_entry().map(|(id, _)| id)
}

pub fn register() -> Result<(), String> {
    register_at(&Desk::default(), beside_this_executable().as_deref())
}

pub fn unregister() -> Result<(), String> {
    unregister_at(&Desk::default())
}

pub fn open_default_apps() -> Result<(), String> {
    let desktop = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
    let (program, args) =
        default_apps_panel(&desktop).ok_or_else(|| "notOnThisPlatform".to_owned())?;
    linkunbound_core::spawn_and_forget(Command::new(program).args(args)).map_err(|e| e.to_string())
}

#[cfg(test)]
#[path = "tests/registration.rs"]
mod tests;
