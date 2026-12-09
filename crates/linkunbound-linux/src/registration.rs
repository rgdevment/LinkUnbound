use std::collections::HashMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;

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
    fn name_of(&self, id: &str) -> String {
        self.entry_path(id)
            .and_then(|path| std::fs::read_to_string(path).ok())
            .and_then(|text| Entry::parse(&text).name)
            .unwrap_or_else(|| id.strip_suffix(SUFFIX).unwrap_or(id).to_owned())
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

#[derive(Debug, Default, PartialEq, Eq)]
struct Entry {
    name: Option<String>,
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
fn report_at(desk: &Desk) -> Vec<(String, bool, Option<String>)> {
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
            let owner = holder.map(|id| desk.name_of(&id));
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
pub fn association_report() -> Vec<(String, bool, Option<String>)> {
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
mod tests {
    use super::*;

    const ENTRY: &str = "[Desktop Entry]\nType=Application\nName=tabear\n\
        Exec=linkunbound-shell %u\n\
        MimeType=x-scheme-handler/http;x-scheme-handler/https;text/html;application/xhtml+xml;\n\
        Categories=Network;WebBrowser;\n";

    #[test]
    fn the_package_template_runs_the_resident_with_a_url_and_declares_every_type() {
        let template =
            include_str!("../../../app/src-tauri/linux/dev.rgdevment.linkunbound.desktop");
        let entry = Entry::parse(template);
        assert!(entry.opens_web_links_in_the_resident(), "{entry:?}");
        assert_eq!(entry.program.as_deref(), Some(RESIDENT));
        for mime in every_type() {
            assert!(entry.types.contains(&mime), "{mime} missing");
        }
        assert!(template.contains("\nCategories=Network;WebBrowser;\n"));
        assert!(template.contains("\nStartupWMClass=dev.rgdevment.linkunbound\n"));
        let bundle = include_str!("../../../app/src-tauri/tauri.conf.json");
        for (key, field) in [("Name", "productName"), ("Comment", "shortDescription")] {
            let told = template
                .lines()
                .find_map(|line| line.strip_prefix(key)?.strip_prefix('='))
                .unwrap();
            assert!(
                bundle.contains(&format!("\"{field}\": \"{told}\"")),
                "{key}={told} is not the {field} the bundle declares"
            );
        }
    }

    #[test]
    fn the_entry_the_bundler_names_after_the_product_stays_hidden_and_claims_no_type() {
        let leftover = include_str!("../../../app/src-tauri/linux/tabear.desktop");
        assert!(leftover.lines().any(|line| line == "NoDisplay=true"));
        assert!(Entry::parse(leftover).types.is_empty());
    }

    #[test]
    fn an_entry_counts_only_when_it_runs_the_resident_with_a_url_for_both_schemes() {
        let counts = |text: &str| Entry::parse(text).opens_web_links_in_the_resident();
        assert!(counts(ENTRY));
        assert!(!counts(&ENTRY.replace(" %u", "")));
        assert!(!counts(
            &ENTRY.replace("linkunbound-shell", "linkunbound-settings")
        ));
        assert!(!counts(&ENTRY.replace("x-scheme-handler/https;", "")));
        assert!(counts(
            &ENTRY.replace("linkunbound-shell", "/usr/bin/linkunbound-shell")
        ));
        let with_action = format!("{ENTRY}[Desktop Action x]\nExec=firefox %u\n");
        assert_eq!(
            Entry::parse(&with_action).program.as_deref(),
            Some(RESIDENT)
        );
    }

    #[test]
    fn a_list_keeps_every_other_line_and_only_touches_its_defaults() {
        let text = "# mine\n[Added Associations]\ntext/html=firefox.desktop;\n\n\
            [Default Applications]\nx-scheme-handler/https=firefox.desktop\nimage/png=eog.desktop;\n";
        let mut file = MimeApps::parse(text);
        assert_eq!(
            file.defaults_for("x-scheme-handler/https"),
            ["firefox.desktop"]
        );
        assert!(file.defaults_for("text/html").is_empty());
        file.set_defaults(
            "x-scheme-handler/https",
            &["a.desktop".into(), "b.desktop".into()],
        );
        file.set_defaults("text/html", &["a.desktop".into()]);
        let out = file.render();
        assert!(out.starts_with("# mine\n[Added Associations]\ntext/html=firefox.desktop;\n"));
        assert!(out.contains("x-scheme-handler/https=a.desktop;b.desktop;\n"));
        assert!(out.contains("image/png=eog.desktop;\ntext/html=a.desktop;\n"));
    }

    #[test]
    fn a_list_with_no_defaults_group_gains_one() {
        let mut file = MimeApps::parse("[Added Associations]\nx=y;");
        file.set_defaults("text/html", &["a.desktop".into()]);
        assert_eq!(
            file.render(),
            "[Added Associations]\nx=y;\n\n[Default Applications]\ntext/html=a.desktop;\n"
        );
    }

    #[test]
    fn the_browser_before_stays_behind_ours_and_ours_is_never_its_own_fallback() {
        let mut file = MimeApps::parse(
            "[Default Applications]\nx-scheme-handler/https=tabear.desktop\n\
             x-scheme-handler/about=tabear.desktop\ntext/plain=gedit.desktop\n",
        );
        let before = HashMap::from([
            (
                "x-scheme-handler/https".to_owned(),
                vec!["tabear.desktop".to_owned(), "firefox.desktop".to_owned()],
            ),
            (
                "x-scheme-handler/about".to_owned(),
                vec!["firefox.desktop".to_owned()],
            ),
        ]);
        keep_previous_behind_ours(&mut file, "tabear.desktop", &before);
        assert_eq!(
            file.defaults_for("x-scheme-handler/https"),
            ["tabear.desktop", "firefox.desktop"]
        );
        assert_eq!(
            file.defaults_for("x-scheme-handler/about"),
            ["tabear.desktop", "firefox.desktop"]
        );
        assert_eq!(file.defaults_for("text/plain"), ["gedit.desktop"]);

        drop_ours(&mut file);
        assert_eq!(
            file.defaults_for("x-scheme-handler/https"),
            ["firefox.desktop"]
        );
        assert_eq!(file.defaults_for("text/plain"), ["gedit.desktop"]);
    }

    #[test]
    fn the_panel_follows_every_name_the_session_goes_by() {
        assert_eq!(
            default_apps_panel("ubuntu:GNOME").map(|(program, _)| program),
            Some("gnome-control-center")
        );
        assert_eq!(
            default_apps_panel("KDE").map(|(program, args)| (program, args.to_vec())),
            Some(("systemsettings", vec!["kcm_componentchooser"]))
        );
        assert!(default_apps_panel("XFCE").is_none());
        assert!(default_apps_panel("").is_none());
    }

    #[test]
    fn the_cache_lists_who_takes_a_type() {
        let cache = "[MIME Cache]\nx-scheme-handler/https=chromium.desktop;firefox.desktop;\n";
        assert_eq!(
            handlers_in_cache(cache, "x-scheme-handler/https"),
            ["chromium.desktop", "firefox.desktop"]
        );
        assert!(handlers_in_cache(cache, "text/html").is_empty());
    }

    #[derive(Clone, Copy)]
    enum Xdg {
        Double,
        Absent,
    }

    const EVERY_MODE: [Xdg; 2] = [Xdg::Double, Xdg::Absent];

    const XDG_MIME_DOUBLE: &str = r##"#!/bin/sh
list=${XDG_CONFIG_HOME:-$HOME/.config}/mimeapps.list
data_dirs() { echo "$XDG_DATA_HOME:$XDG_DATA_DIRS" | tr ':' ' '; }
installed() {
  for dir in $(data_dirs); do [ -f "$dir/applications/$1" ] && return 0; done
  return 1
}
ids_in() {
  awk -F= -v group="$2" -v type="$3" '/^\[/ { in_group = ($0 == group); next } in_group && $1 == type { print $2 }' "$1" 2>/dev/null
}
first_installed() {
  for id in $(echo "$1" | tr ';' ' '); do installed "$id" && { echo "$id"; return 0; }; done
  return 1
}
query() {
  first_installed "$(ids_in "$list" '[Default Applications]' "$1")" && return 0
  for dir in $(data_dirs); do
    first_installed "$(ids_in "$dir/applications/mimeinfo.cache" '[MIME Cache]' "$1")" && return 0
  done
  return 1
}
set_default() {
  id=$1
  shift
  mkdir -p "$(dirname "$list")"
  touch "$list"
  for type; do
    awk -v type="$type" -v id="$id" '
      function put() { if (in_group && !done) { print type "=" id ";"; done = 1 } }
      /^\[/ { put(); in_group = ($0 == "[Default Applications]"); seen = seen || in_group; print; next }
      in_group && index($0, type "=") == 1 { put(); next }
      { print }
      END { put(); if (!seen) { print "[Default Applications]"; print type "=" id ";" } }
    ' "$list" > "$list.new" && cat "$list.new" > "$list"
    rm -f "$list.new"
  done
}
case $1 in
  default) shift; set_default "$@" ;;
  query) query "$3" ;;
esac
"##;

    const XDG_SETTINGS_DOUBLE: &str = r##"#!/bin/sh
case $1 in
  set) xdg-mime default "$3" x-scheme-handler/http x-scheme-handler/https text/html ;;
  get) xdg-mime query default x-scheme-handler/http ;;
  check) [ "$(xdg-mime query default x-scheme-handler/http)" = "$3" ] && echo yes || echo no ;;
esac
"##;

    const KDE_XDG_SETTINGS_DOUBLE: &str = r##"#!/bin/sh
case $1 in
  check)
    for type in x-scheme-handler/http x-scheme-handler/https text/html; do
      [ "$(xdg-mime query default "$type")" = "$3" ] || { echo no; exit 0; }
    done
    echo yes ;;
esac
"##;

    const BROWSER_TYPES: &str =
        "x-scheme-handler/http;x-scheme-handler/https;text/html;application/xhtml+xml;";

    const FIREFOX_FIRST: &str = "[Added Associations]\nimage/png=eog.desktop;\n\n\
        [Default Applications]\nx-scheme-handler/http=firefox.desktop;\n\
        x-scheme-handler/https=firefox.desktop;\ntext/html=firefox.desktop;\n\
        image/png=eog.desktop;\n";

    struct Fixture {
        root: PathBuf,
        desk: Desk,
        beside: PathBuf,
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.root);
        }
    }

    impl Fixture {
        fn new(name: &str, xdg: Xdg, browsers: bool) -> Self {
            static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
            let root = std::env::temp_dir().join(format!(
                "lu-registration-{}-{}-{name}",
                std::process::id(),
                NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
            ));
            let _ = std::fs::remove_dir_all(&root);
            let beside = root.join("bin");
            std::fs::create_dir_all(&beside).unwrap();
            std::fs::create_dir_all(root.join("sys/applications")).unwrap();
            std::fs::create_dir_all(root.join("none")).unwrap();
            std::fs::create_dir_all(root.join("fakebin")).unwrap();
            for (name, script) in [
                ("xdg-mime", XDG_MIME_DOUBLE),
                ("xdg-settings", XDG_SETTINGS_DOUBLE),
            ] {
                let path = root.join("fakebin").join(name);
                std::fs::write(&path, script).unwrap();
                std::fs::set_permissions(
                    &path,
                    std::os::unix::fs::PermissionsExt::from_mode(0o755),
                )
                .unwrap();
            }
            let resident = beside.join(RESIDENT);
            std::fs::write(&resident, "#!/bin/sh\n").unwrap();
            std::fs::set_permissions(
                &resident,
                std::os::unix::fs::PermissionsExt::from_mode(0o755),
            )
            .unwrap();

            let mut overrides: Vec<(&'static str, OsString)> = vec![
                ("HOME", root.join("home").into()),
                ("XDG_CONFIG_HOME", root.join("config").into()),
                ("XDG_DATA_HOME", root.join("data").into()),
                ("XDG_DATA_DIRS", root.join("sys").into()),
            ];
            let path = match xdg {
                Xdg::Double => format!("{}:/usr/bin:/bin", root.join("fakebin").display()).into(),
                Xdg::Absent => root.join("none").into(),
            };
            overrides.push(("PATH", path));
            let fixture = Self {
                desk: Desk {
                    overrides_for_tests: overrides,
                },
                beside,
                root,
            };
            if browsers {
                fixture.install("firefox.desktop", "/usr/bin/true %u", BROWSER_TYPES);
                fixture.install("chromium.desktop", "/usr/bin/true %u", BROWSER_TYPES);
            }
            let ours = format!("{} %u", resident.display());
            fixture.install("tabear.desktop", &ours, BROWSER_TYPES);
            fixture
        }

        fn install(&self, id: &str, exec: &str, types: &str) {
            self.install_named(id, id, exec, types);
        }

        fn install_named(&self, id: &str, name: &str, exec: &str, types: &str) {
            let text = format!(
                "[Desktop Entry]\nType=Application\nName={name}\nExec={exec}\nMimeType={types}\n"
            );
            std::fs::write(self.root.join("sys/applications").join(id), text).unwrap();
            self.refresh();
        }

        fn uninstall(&self, id: &str) {
            std::fs::remove_file(self.root.join("sys/applications").join(id)).unwrap();
            self.refresh();
        }

        fn refresh(&self) {
            let dir = self.root.join("sys/applications");
            let mut files: Vec<_> = std::fs::read_dir(&dir)
                .unwrap()
                .map(|file| file.unwrap().path())
                .filter(|path| path.extension().is_some_and(|ext| ext == "desktop"))
                .collect();
            files.sort();
            let mut by_type: std::collections::BTreeMap<String, Vec<String>> = Default::default();
            for file in files {
                let id = file.file_name().unwrap().to_string_lossy().into_owned();
                let text = std::fs::read_to_string(&file).unwrap();
                let types = text.lines().find_map(|line| line.strip_prefix("MimeType="));
                for mime in types
                    .unwrap_or_default()
                    .split(';')
                    .filter(|m| !m.is_empty())
                {
                    by_type.entry(mime.to_owned()).or_default().push(id.clone());
                }
            }
            let mut cache = String::from("[MIME Cache]\n");
            for (mime, ids) in by_type {
                cache.push_str(&format!("{mime}={};\n", ids.join(";")));
            }
            std::fs::write(dir.join("mimeinfo.cache"), cache).unwrap();
        }

        fn answer_like_kde(&self) {
            std::fs::write(
                self.root.join("fakebin/xdg-settings"),
                KDE_XDG_SETTINGS_DOUBLE,
            )
            .unwrap();
        }

        fn mimeapps_path(&self) -> PathBuf {
            self.root.join("config/mimeapps.list")
        }

        fn write_mimeapps(&self, text: &str) {
            std::fs::create_dir_all(self.root.join("config")).unwrap();
            std::fs::write(self.mimeapps_path(), text).unwrap();
        }

        fn mimeapps_text(&self) -> String {
            std::fs::read_to_string(self.mimeapps_path()).unwrap_or_default()
        }

        fn mimeapps(&self) -> MimeApps {
            MimeApps::read(&self.mimeapps_path())
        }

        fn register(&self) -> Result<(), String> {
            register_at(&self.desk, Some(&self.beside))
        }
    }

    fn schemes_held(desk: &Desk) -> Vec<(String, bool)> {
        report_at(desk)
            .into_iter()
            .take(SCHEMES.len())
            .map(|(told, held, _)| (told, held))
            .collect()
    }

    fn with_firefox_before(name: &str, xdg: Xdg) -> Fixture {
        let fixture = Fixture::new(name, xdg, true);
        fixture.write_mimeapps(FIREFOX_FIRST);
        fixture
    }

    fn registers_and_keeps_firefox_behind(xdg: Xdg) {
        let fixture = with_firefox_before("register", xdg);
        assert_eq!(fixture.register(), Ok(()));
        assert!(is_default_at(&fixture.desk));
        assert_eq!(
            schemes_held(&fixture.desk),
            [("http".to_owned(), true), ("https".to_owned(), true)]
        );
        let file = fixture.mimeapps();
        for mime in [
            "x-scheme-handler/http",
            "x-scheme-handler/https",
            "text/html",
        ] {
            assert_eq!(
                file.defaults_for(mime),
                ["tabear.desktop", "firefox.desktop"],
                "{mime}\n{}",
                fixture.mimeapps_text()
            );
        }
        let text = fixture.mimeapps_text();
        assert!(text.contains("[Added Associations]"), "{text}");
        assert!(text.contains("image/png=eog.desktop;"), "{text}");
        assert_eq!(file.defaults_for("image/png"), ["eog.desktop"]);
    }

    fn falls_back_to_firefox_when_the_package_is_removed(xdg: Xdg) {
        let fixture = with_firefox_before("removed", xdg);
        assert_eq!(fixture.register(), Ok(()));
        fixture.uninstall("tabear.desktop");
        assert_eq!(
            default_for(&fixture.desk, "x-scheme-handler/https").as_deref(),
            Some("firefox.desktop"),
            "{}",
            fixture.mimeapps_text()
        );
        assert!(!is_default_at(&fixture.desk));
    }

    fn unregisters_to_the_previous_browser(xdg: Xdg) {
        let fixture = with_firefox_before("unregister", xdg);
        assert_eq!(fixture.register(), Ok(()));
        assert_eq!(unregister_at(&fixture.desk), Ok(()));
        assert!(!is_default_at(&fixture.desk));
        let text = fixture.mimeapps_text();
        assert!(!text.contains("tabear"), "{text}");
        assert_eq!(
            default_for(&fixture.desk, "x-scheme-handler/https").as_deref(),
            Some("firefox.desktop"),
            "{text}"
        );
        assert!(text.contains("image/png=eog.desktop;"), "{text}");
    }

    const EVERY_TYPE: [&str; 4] = ["http", "https", "text/html", "application/xhtml+xml"];

    fn owners_by_name_before_and_after_registering(xdg: Xdg) {
        let fixture = with_firefox_before("owners", xdg);
        fixture.install_named(
            "firefox.desktop",
            "Firefox",
            "/usr/bin/true %u",
            BROWSER_TYPES,
        );
        let ours = format!("{} %u", fixture.beside.join(RESIDENT).display());
        fixture.install_named("tabear.desktop", "Tabear", &ours, BROWSER_TYPES);

        let before = report_at(&fixture.desk);
        assert_eq!(
            before.iter().map(|row| row.0.as_str()).collect::<Vec<_>>(),
            EVERY_TYPE
        );
        for row in &before[..3] {
            assert_eq!(
                (row.1, row.2.as_deref()),
                (false, Some("Firefox")),
                "{}",
                row.0
            );
        }
        // The xdg-mime double falls back to mimeinfo.cache (chromium sorts first); without it
        // only mimeapps.list answers, and it names nobody for this type.
        let xhtml = if matches!(xdg, Xdg::Double) {
            Some("chromium.desktop")
        } else {
            None
        };
        assert_eq!((before[3].1, before[3].2.as_deref()), (false, xhtml));

        assert_eq!(fixture.register(), Ok(()));
        let after = report_at(&fixture.desk);
        assert_eq!(
            after.iter().map(|row| row.0.as_str()).collect::<Vec<_>>(),
            EVERY_TYPE
        );
        for row in &after {
            assert_eq!(
                (row.1, row.2.as_deref()),
                (true, Some("Tabear")),
                "{}",
                row.0
            );
        }
    }

    #[test]
    fn the_report_names_the_owner_before_and_after_registering_with_the_xdg_double() {
        owners_by_name_before_and_after_registering(Xdg::Double);
    }

    #[test]
    fn the_report_names_the_owner_before_and_after_registering_without_xdg_utils() {
        owners_by_name_before_and_after_registering(Xdg::Absent);
    }

    #[test]
    fn every_mode_lists_the_same_labels_in_the_same_order() {
        for xdg in EVERY_MODE {
            let fixture = Fixture::new("labels", xdg, true);
            let labels: Vec<String> = report_at(&fixture.desk)
                .into_iter()
                .map(|row| row.0)
                .collect();
            assert_eq!(labels, EVERY_TYPE);
        }
    }

    #[test]
    fn an_entry_takes_its_name_from_the_main_group_alone() {
        let text = "[Desktop Entry]\nName[es]=Navegador\nName= Firefox \nExec=firefox %u\n\n\
            [Desktop Action new-window]\nName=New Window\n";
        assert_eq!(Entry::parse(text).name.as_deref(), Some("Firefox"));

        let only_action = "[Desktop Entry]\nExec=x\n\n[Desktop Action a]\nName=Action\n";
        assert_eq!(Entry::parse(only_action).name, None);
        assert_eq!(
            Entry::parse("[Desktop Entry]\nName[es]=Navegador\n").name,
            None
        );
        assert_eq!(Entry::parse("[Desktop Entry]\nName=\n").name, None);
        assert_eq!(Entry::parse("[Desktop Entry]\nName=   \n").name, None);
    }

    #[test]
    fn name_of_gives_the_name_or_falls_back_to_the_id_without_its_suffix() {
        let fixture = Fixture::new("name-of", Xdg::Absent, false);
        fixture.install_named("named.desktop", "A Name", "/usr/bin/true %u", BROWSER_TYPES);
        std::fs::write(
            fixture.root.join("sys/applications/nameless.desktop"),
            "[Desktop Entry]\nType=Application\nExec=/usr/bin/true\n",
        )
        .unwrap();
        assert_eq!(fixture.desk.name_of("named.desktop"), "A Name");
        assert_eq!(fixture.desk.name_of("nameless.desktop"), "nameless");
        assert_eq!(fixture.desk.name_of("gone.desktop"), "gone");
        assert_eq!(fixture.desk.name_of("no-suffix"), "no-suffix");
    }

    #[test]
    fn the_default_holds_on_http_and_https_alone_when_kde_leaves_text_html_with_firefox() {
        let fixture = Fixture::new("kde-panel", Xdg::Double, true);
        fixture.answer_like_kde();
        let both = concat!(
            "[Default Applications]\n",
            "x-scheme-handler/http=tabear.desktop;\n",
            "x-scheme-handler/https=tabear.desktop;\n",
            "text/html=firefox.desktop;\n",
        );
        fixture.write_mimeapps(both);
        assert_eq!(
            fixture.desk.ask(
                "xdg-settings",
                &["check", "default-web-browser", "tabear.desktop"]
            ),
            Some("no".to_owned())
        );
        assert!(is_default_at(&fixture.desk));
        assert_eq!(
            schemes_held(&fixture.desk),
            [("http".to_owned(), true), ("https".to_owned(), true)]
        );

        fixture.write_mimeapps(&both.replace(
            "x-scheme-handler/https=tabear.desktop;",
            "x-scheme-handler/https=firefox.desktop;",
        ));
        assert!(!is_default_at(&fixture.desk));
        assert_eq!(
            schemes_held(&fixture.desk),
            [("http".to_owned(), true), ("https".to_owned(), false)]
        );
    }

    #[test]
    fn kde_names_its_browser_in_the_general_group_alone() {
        let globals = "[Colors:Window]\nBrowserApplication=no.desktop\n\n\
            [General]\nBrowserApplication[$e]=firefox.desktop\n";
        assert_eq!(
            browser_application_in(globals).as_deref(),
            Some("firefox.desktop")
        );
        assert_eq!(
            browser_application_in("[General]\nBrowserApplication=\n"),
            None
        );
        assert_eq!(
            browser_application_in("[KDE]\nBrowserApplication=x\n"),
            None
        );
        assert!(is_kde("ubuntu:KDE") && is_kde("kde") && !is_kde("GNOME"));
    }

    #[test]
    fn on_kde_the_browser_it_names_must_be_ours_too() {
        let fixture = Fixture::new("kde-globals", Xdg::Double, true);
        fixture.answer_like_kde();
        fixture.write_mimeapps(
            "[Default Applications]\nx-scheme-handler/http=tabear.desktop;\n\
             x-scheme-handler/https=tabear.desktop;\n",
        );
        let mut desk = fixture.desk.clone();
        desk.overrides_for_tests
            .push(("XDG_CURRENT_DESKTOP", OsString::from("KDE")));
        let globals = fixture.root.join("config/kdeglobals");
        assert!(
            is_default_at(&desk),
            "no kdeglobals leaves the schemes to decide"
        );

        for (named, ours) in [
            ("firefox.desktop", false),
            ("tabear.desktop", true),
            ("tabear", true),
        ] {
            std::fs::write(&globals, format!("[General]\nBrowserApplication={named}\n")).unwrap();
            assert_eq!(is_default_at(&desk), ours, "{named}");
        }

        std::fs::write(&globals, "[General]\nBrowserApplication=firefox.desktop\n").unwrap();
        assert!(
            is_default_at(&fixture.desk),
            "outside KDE its browser is not asked"
        );
    }

    #[test]
    fn unregistering_on_kde_hands_the_links_back_though_text_html_stayed_with_firefox() {
        let fixture = Fixture::new("kde-unregister", Xdg::Double, true);
        fixture.answer_like_kde();
        fixture.write_mimeapps(
            "[Default Applications]\nx-scheme-handler/http=tabear.desktop;firefox.desktop;\n\
             x-scheme-handler/https=tabear.desktop;firefox.desktop;\n\
             text/html=firefox.desktop;\n",
        );
        assert!(is_default_at(&fixture.desk));
        assert_eq!(unregister_at(&fixture.desk), Ok(()));
        assert!(!is_default_at(&fixture.desk));
        let text = fixture.mimeapps_text();
        assert!(!text.contains("tabear"), "{text}");
        assert_eq!(
            default_for(&fixture.desk, "x-scheme-handler/https").as_deref(),
            Some("firefox.desktop"),
            "{text}"
        );
    }

    #[test]
    fn it_refuses_when_the_entry_is_not_installed() {
        let fixture = with_firefox_before("not-installed", Xdg::Double);
        fixture.uninstall("tabear.desktop");
        assert_eq!(fixture.register(), Err("notBundled".to_owned()));
        assert_eq!(fixture.mimeapps_text(), FIREFOX_FIRST);
    }

    #[test]
    fn it_refuses_when_there_is_no_resident_beside() {
        let fixture = with_firefox_before("no-resident", Xdg::Double);
        let empty = fixture.root.join("none");
        assert_eq!(
            register_at(&fixture.desk, Some(&empty)),
            Err("notBundled".to_owned())
        );
        assert_eq!(
            register_at(&fixture.desk, None),
            Err("notBundled".to_owned())
        );
        assert_eq!(fixture.mimeapps_text(), FIREFOX_FIRST);
    }

    #[test]
    fn it_refuses_when_the_entry_runs_another_program() {
        let fixture = with_firefox_before("other-program", Xdg::Double);
        let other = fixture.root.join("other");
        std::fs::create_dir_all(&other).unwrap();
        std::fs::write(other.join(RESIDENT), "#!/bin/sh\n").unwrap();
        fixture.install(
            "tabear.desktop",
            &format!("{} %u", other.join(RESIDENT).display()),
            BROWSER_TYPES,
        );
        assert_eq!(fixture.register(), Err("notBundled".to_owned()));
        assert_eq!(fixture.mimeapps_text(), FIREFOX_FIRST);
    }

    #[test]
    fn it_registers_and_keeps_firefox_behind_with_the_xdg_double() {
        registers_and_keeps_firefox_behind(Xdg::Double);
    }

    #[test]
    fn it_registers_and_keeps_firefox_behind_without_xdg_utils() {
        registers_and_keeps_firefox_behind(Xdg::Absent);
    }

    #[test]
    fn removing_the_package_falls_back_to_firefox_with_the_xdg_double() {
        falls_back_to_firefox_when_the_package_is_removed(Xdg::Double);
    }

    #[test]
    fn removing_the_package_falls_back_to_firefox_without_xdg_utils() {
        falls_back_to_firefox_when_the_package_is_removed(Xdg::Absent);
    }

    #[test]
    fn unregistering_hands_links_to_firefox_with_the_xdg_double() {
        unregisters_to_the_previous_browser(Xdg::Double);
    }

    #[test]
    fn unregistering_hands_links_to_firefox_without_xdg_utils() {
        unregisters_to_the_previous_browser(Xdg::Absent);
    }

    #[test]
    fn unregistering_with_no_other_browser_reports_no_previous_browser() {
        for xdg in EVERY_MODE {
            let fixture = Fixture::new("alone", xdg, false);
            assert_eq!(fixture.register(), Ok(()));
            assert_eq!(
                unregister_at(&fixture.desk),
                Err("noPreviousBrowser".to_owned())
            );
        }
    }

    #[test]
    fn unregistering_when_not_the_default_leaves_the_current_browser_alone() {
        for xdg in EVERY_MODE {
            let fixture = Fixture::new("not-default", xdg, true);
            std::fs::write(
                fixture.root.join("sys/applications/mimeinfo.cache"),
                "[MIME Cache]
x-scheme-handler/https=chromium.desktop;firefox.desktop;tabear.desktop;
",
            )
            .unwrap();
            fixture.write_mimeapps(
                "[Default Applications]
x-scheme-handler/https=firefox.desktop;tabear.desktop;
                 image/png=eog.desktop;
",
            );
            assert!(!is_default_at(&fixture.desk));
            assert_eq!(unregister_at(&fixture.desk), Ok(()));
            let text = fixture.mimeapps_text();
            assert!(!text.contains("tabear"), "{text}");
            assert_eq!(
                fixture.mimeapps().defaults_for("x-scheme-handler/https"),
                ["firefox.desktop"],
                "{text}"
            );
            assert!(text.contains("image/png=eog.desktop;"), "{text}");
        }
    }

    #[test]
    fn the_leftover_entry_of_an_earlier_package_is_never_kept_nor_handed_the_links() {
        const OURS: &str = "dev.rgdevment.linkunbound.desktop";
        for xdg in EVERY_MODE {
            let fixture = Fixture::new("leftover", xdg, true);
            let resident = format!("{} %u", fixture.beside.join(RESIDENT).display());
            fixture.install(OURS, &resident, BROWSER_TYPES);
            fixture.install("tabear.desktop", &resident, "");
            fixture.write_mimeapps(
                "[Default Applications]
x-scheme-handler/https=tabear.desktop;firefox.desktop;
",
            );

            assert_eq!(fixture.register(), Ok(()));
            let kept = fixture.mimeapps().defaults_for("x-scheme-handler/https");
            assert_eq!(kept[..2], [OURS, "firefox.desktop"]);
            assert!(
                !fixture.mimeapps_text().contains("tabear"),
                "{}",
                fixture.mimeapps_text()
            );

            assert_eq!(unregister_at(&fixture.desk), Ok(()));
            let text = fixture.mimeapps_text();
            assert!(!text.contains("tabear") && !text.contains(OURS), "{text}");
        }
    }

    #[test]
    fn a_symlinked_list_stays_a_link_and_its_target_gets_the_change() {
        let fixture = Fixture::new("symlink", Xdg::Absent, true);
        let target = fixture.root.join("dotfiles/mimeapps.list");
        std::fs::create_dir_all(target.parent().unwrap()).unwrap();
        std::fs::write(&target, FIREFOX_FIRST).unwrap();
        std::fs::create_dir_all(fixture.root.join("config")).unwrap();
        std::os::unix::fs::symlink(&target, fixture.mimeapps_path()).unwrap();

        assert_eq!(fixture.register(), Ok(()));

        let link = std::fs::symlink_metadata(fixture.mimeapps_path()).unwrap();
        assert!(link.file_type().is_symlink());
        let kept = MimeApps::read(&target);
        assert_eq!(
            kept.defaults_for("x-scheme-handler/https"),
            ["tabear.desktop", "firefox.desktop"]
        );
    }
}
