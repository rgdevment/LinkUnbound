//! Which app the link was clicked in, read by the short process from its own cgroup, never guessed.

use freedesktop_desktop_entry::{DesktopEntry, get_languages_from_env};
use linkunbound_core::Origin;
use std::path::{Path, PathBuf};

const OUR_IDS: [&str; 3] = ["dev.rgdevment.linkunbound", "tabear", "linkunbound"];

const IN_BETWEEN: [&str; 13] = [
    "xdg-open",
    "exo-open",
    "gio",
    "gio-launch-desktop",
    "kde-open",
    "kioclient",
    "sh",
    "bash",
    "dash",
    "zsh",
    "fish",
    "env",
    "flatpak-spawn",
];

const NOBODY_ABOVE: [&str; 8] = [
    "systemd",
    "gnome-shell",
    "dbus-daemon",
    "dbus-broker",
    "snap",
    "snapd",
    "linkunbound-shell",
    "linkunbound-settings",
];

const PTYXIS: &str = "org.gnome.Ptyxis";

const MOST_PARENTS: usize = 16;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Placed {
    App(String),
    Nobody,
    NotYetMovedOutOfGnomeShell,
    Unknown,
}

pub fn source_app() -> Option<Origin> {
    let placed = std::fs::read_to_string("/proc/self/cgroup")
        .map(|text| placed_in(&text))
        .unwrap_or(Placed::Unknown);
    let id = match placed {
        Placed::App(id) => id,
        Placed::Nobody => return None,
        Placed::NotYetMovedOutOfGnomeShell | Placed::Unknown => {
            first_app_above(&LiveProcs, std::os::unix::process::parent_id())?
        }
    };
    Some(origin_of(
        &id,
        &application_dirs(),
        &get_languages_from_env(),
    ))
}

fn placed_in(cgroup: &str) -> Placed {
    let unified = cgroup.lines().find_map(|line| line.strip_prefix("0::"));
    let systemd = || {
        cgroup.lines().find_map(|line| {
            let (_, rest) = line.split_once(':')?;
            rest.strip_prefix("name=systemd:")
        })
    };
    let Some(path) = unified
        .filter(|p| !p.is_empty() && *p != "/")
        .or_else(systemd)
    else {
        return Placed::Unknown;
    };
    path.split('/')
        .rev()
        .filter(|unit| !unit.is_empty())
        .find_map(unit_says)
        .unwrap_or(Placed::Unknown)
}

fn unit_says(unit: &str) -> Option<Placed> {
    if unit == "dbus.service" || unit == "init.scope" || unit.contains("xdg-desktop-portal") {
        return Some(Placed::Nobody);
    }
    if unit.starts_with("org.gnome.Shell@") && unit.ends_with(".service") {
        return Some(Placed::NotYetMovedOutOfGnomeShell);
    }
    if is_a_ptyxis_tab(unit) {
        return Some(Placed::App(PTYXIS.to_owned()));
    }
    let id = app_id_of(unit).or_else(|| {
        let named = unit.strip_suffix(".service")?.split('@').next()?;
        activated_over_dbus(named).map(str::to_owned)
    })?;
    if id.contains("xdg-desktop-portal") || OUR_IDS.iter().any(|ours| id.eq_ignore_ascii_case(ours))
    {
        return Some(Placed::Nobody);
    }
    Some(Placed::App(id))
}

/// Ptyxis puts each tab in a scope of its own named after itself, not after its `.desktop`:
/// `ptyxis-spawn-<uuid>.scope` straight under `app.slice` (Ubuntu 26.04), or with the `app-` prefix.
fn is_a_ptyxis_tab(unit: &str) -> bool {
    let unit = unit.strip_prefix("app-").unwrap_or(unit);
    unit.strip_prefix("ptyxis-spawn-")
        .and_then(|rest| rest.strip_suffix(".scope"))
        .is_some_and(|id| !id.is_empty())
}

fn app_id_of(unit: &str) -> Option<String> {
    let rest = unit.strip_prefix("app-")?;
    let words: Vec<&str> = if let Some(scope) = rest.strip_suffix(".scope") {
        let (named, random) = scope.rsplit_once('-')?;
        if random.is_empty() {
            return None;
        }
        named.split('-').collect()
    } else if let Some(service) = rest.strip_suffix(".service") {
        service
            .split_once('@')
            .map_or(service, |(named, _)| named)
            .split('-')
            .collect()
    } else {
        rest.strip_suffix(".slice")?.split('-').collect()
    };
    let escaped = match words.as_slice() {
        [id] | [_, id] => *id,
        _ => return None,
    };
    let unescaped = unescaped(escaped)?;
    let id = activated_over_dbus(&unescaped)
        .unwrap_or(&unescaped)
        .to_owned();
    let plausible = !id.is_empty()
        && !id.starts_with('.')
        && id
            .chars()
            .all(|c| !c.is_control() && c != '/' && !c.is_whitespace());
    plausible.then_some(id)
}

/// dbus-broker names an activated app `dbus-:<bus name>-<id>`, and the bus name changes every login.
fn activated_over_dbus(id: &str) -> Option<&str> {
    let (bus, app) = id.strip_prefix("dbus-:")?.split_once('-')?;
    bus.chars()
        .all(|c| c.is_ascii_digit() || c == '.')
        .then_some(app)
}

fn unescaped(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at] == b'\\' {
            if bytes.get(at + 1) != Some(&b'x') {
                return None;
            }
            let hex = text.get(at + 2..at + 4)?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            at += 4;
        } else {
            out.push(bytes[at]);
            at += 1;
        }
    }
    String::from_utf8(out).ok()
}

trait Procs {
    fn parent_of(&self, pid: u32) -> Option<u32>;
    fn program_of(&self, pid: u32) -> Option<PathBuf>;
}

struct LiveProcs;

impl Procs for LiveProcs {
    fn parent_of(&self, pid: u32) -> Option<u32> {
        parent_in(&std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?)
    }

    fn program_of(&self, pid: u32) -> Option<PathBuf> {
        std::fs::read_link(format!("/proc/{pid}/exe")).ok()
    }
}

/// The program picks the name in parentheses, `)` included, so fields count from the last one.
fn parent_in(stat: &str) -> Option<u32> {
    let (_, after) = stat.rsplit_once(')')?;
    let mut fields = after.split_whitespace();
    let _state = fields.next()?;
    fields.next()?.parse().ok()
}

fn program_name(path: &Path) -> Option<String> {
    let name = path.file_name()?.to_str()?;
    let name = name.strip_suffix(" (deleted)").unwrap_or(name);
    (!name.is_empty()).then(|| name.to_owned())
}

fn unversioned(name: &str) -> &str {
    name.trim_end_matches(|c: char| c.is_ascii_digit())
}

fn first_app_above(procs: &impl Procs, mut pid: u32) -> Option<String> {
    for _ in 0..MOST_PARENTS {
        if pid <= 1 {
            return None;
        }
        let name = program_name(&procs.program_of(pid)?)?;
        if NOBODY_ABOVE.contains(&name.as_str()) || name.starts_with("xdg-desktop-portal") {
            return None;
        }
        if !IN_BETWEEN.contains(&unversioned(&name)) {
            return Some(name);
        }
        pid = procs.parent_of(pid)?;
    }
    None
}

fn application_dirs() -> Vec<PathBuf> {
    let var = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty());
    let data_home = var("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|dir| dir.is_absolute())
        .or_else(|| var("HOME").map(|home| PathBuf::from(home).join(".local/share")));
    let system = var("XDG_DATA_DIRS").unwrap_or_else(|| "/usr/local/share:/usr/share".into());
    data_home
        .into_iter()
        .chain(std::env::split_paths(&system).filter(|dir| dir.is_absolute()))
        .map(|dir| dir.join("applications"))
        .collect()
}

fn origin_of(id: &str, applications: &[PathBuf], locales: &[String]) -> Origin {
    Origin {
        key: id.to_owned(),
        label: name_in(id, applications, locales).unwrap_or_else(|| id.to_owned()),
    }
}

fn name_in(id: &str, applications: &[PathBuf], locales: &[String]) -> Option<String> {
    let file = format!("{id}.desktop");
    let nested = file.replace('-', "/");
    let found = applications.iter().find_map(|dir| {
        [dir.join(&file), dir.join(&nested)]
            .into_iter()
            .find(|path| path.is_file())
    })?;
    let entry = DesktopEntry::from_path(found, Some(locales)).ok()?;
    // Not `entry.name()`: on Ubuntu entries it reaches gettext, which resets the process's locale.
    let name = entry
        .groups
        .desktop_entry()?
        .localized_entry("Name", locales)?
        .trim();
    (!name.is_empty()).then(|| name.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    const USER: &str = "0::/user.slice/user-1000.slice/user@1000.service/app.slice/";
    const SESSION: &str = "0::/user.slice/user-1000.slice/user@1000.service/session.slice/";

    fn app(id: &str) -> Placed {
        Placed::App(id.to_owned())
    }

    fn in_app_slice(unit: &str) -> Placed {
        placed_in(&format!("{USER}{unit}\n"))
    }

    fn in_session_slice(unit: &str) -> Placed {
        placed_in(&format!("{SESSION}{unit}\n"))
    }

    #[test]
    fn a_gnome_scope_gives_its_app_id() {
        assert_eq!(in_app_slice("app-gnome-firefox-4242.scope"), app("firefox"));
    }

    #[test]
    fn escaped_dashes_in_a_gnome_scope_come_back_as_dashes() {
        assert_eq!(
            in_app_slice(r"app-gnome-probe\x2dapp-4242.scope"),
            app("probe-app")
        );
    }

    #[test]
    fn every_escaped_dash_comes_back() {
        assert_eq!(in_app_slice(r"app-gnome-a\x2db\x2dc-9.scope"), app("a-b-c"));
    }

    #[test]
    fn a_flatpak_scope_gives_the_flatpak_id() {
        assert_eq!(
            in_app_slice("app-flatpak-org.mozilla.firefox-12.scope"),
            app("org.mozilla.firefox")
        );
    }

    #[test]
    fn a_scope_without_a_launcher_word_gives_its_id() {
        assert_eq!(
            in_app_slice("app-org.kde.dolphin-777.scope"),
            app("org.kde.dolphin")
        );
    }

    #[test]
    fn a_service_with_a_hash_gives_the_id_before_the_at() {
        assert_eq!(
            in_app_slice("app-org.kde.dolphin@a1b2.service"),
            app("org.kde.dolphin")
        );
    }

    #[test]
    fn a_service_without_an_at_gives_its_id() {
        assert_eq!(
            in_app_slice("app-org.kde.dolphin.service"),
            app("org.kde.dolphin")
        );
    }

    #[test]
    fn a_konsole_tab_scope_is_konsole() {
        assert_eq!(
            in_app_slice("app-org.kde.konsole-2468.scope/tab(3).scope"),
            app("org.kde.konsole")
        );
    }

    #[test]
    fn a_gnome_terminal_vte_scope_is_gnome_terminal() {
        assert_eq!(
            in_app_slice(
                "app-org.gnome.Terminal.slice/vte-spawn-0f3c1c1e-6a53-4a8e-9a5e-0c1d2e3f4a5b.scope"
            ),
            app("org.gnome.Terminal")
        );
    }

    #[test]
    fn the_gnome_terminal_server_service_is_gnome_terminal() {
        assert_eq!(
            in_app_slice("app-org.gnome.Terminal.slice/gnome-terminal-server.service"),
            app("org.gnome.Terminal")
        );
    }

    #[test]
    fn a_ptyxis_spawn_scope_is_ptyxis() {
        assert_eq!(
            in_app_slice("app-ptyxis-spawn-0f3c1c1e-6a53-4a8e-9a5e-0c1d2e3f4a5b.scope"),
            app("org.gnome.Ptyxis")
        );
    }

    /// The line Ubuntu 26.04 wrote for a Ptyxis tab: no `app-`, and no `.desktop` id at all.
    #[test]
    fn a_ptyxis_tab_without_the_app_prefix_is_ptyxis() {
        assert_eq!(
            placed_in(
                "0::/user.slice/user-1000.slice/user@1000.service/app.slice/ptyxis-spawn-e5dd4626-1708-4dc9-bad3-7da0164db145.scope
"
            ),
            app("org.gnome.Ptyxis")
        );
    }

    #[test]
    fn a_ptyxis_spawn_scope_with_nothing_after_it_is_not_ptyxis() {
        assert_eq!(in_app_slice("ptyxis-spawn-.scope"), Placed::Unknown);
        assert_eq!(in_app_slice("app-ptyxis-spawn-.scope"), Placed::Unknown);
        assert_eq!(in_app_slice("ptyxis-spawn-1.service"), Placed::Unknown);
    }

    #[test]
    fn a_ptyxis_spawn_name_without_a_scope_is_not_ptyxis() {
        assert_eq!(
            in_app_slice("app-ptyxis-spawn-0f3c1c1e-6a53.service"),
            Placed::Unknown
        );
    }

    #[test]
    fn the_session_bus_service_means_nobody() {
        assert_eq!(in_session_slice("dbus.service"), Placed::Nobody);
    }

    #[test]
    fn kio_naming_our_reverse_dns_id_means_nobody() {
        assert_eq!(
            in_app_slice("app-dev.rgdevment.linkunbound@x.service"),
            Placed::Nobody
        );
    }

    #[test]
    fn kio_naming_our_short_names_means_nobody() {
        assert_eq!(in_app_slice("app-tabear@x.service"), Placed::Nobody);
        assert_eq!(in_app_slice("app-linkunbound@x.service"), Placed::Nobody);
    }

    #[test]
    fn our_names_are_recognised_in_any_case() {
        assert_eq!(in_app_slice("app-TABEAR@x.service"), Placed::Nobody);
        assert_eq!(
            in_app_slice("app-Dev.RgDevment.LinkUnbound@x.service"),
            Placed::Nobody
        );
    }

    #[test]
    fn our_own_scope_means_nobody() {
        assert_eq!(in_app_slice("app-gnome-tabear-31.scope"), Placed::Nobody);
    }

    #[test]
    fn the_desktop_portal_means_nobody() {
        assert_eq!(
            in_session_slice("xdg-desktop-portal.service"),
            Placed::Nobody
        );
    }

    #[test]
    fn a_portal_backend_service_means_nobody() {
        assert_eq!(
            in_session_slice("xdg-desktop-portal-gnome.service"),
            Placed::Nobody
        );
    }

    #[test]
    fn an_app_id_naming_the_portal_means_nobody() {
        assert_eq!(
            in_app_slice("app-xdg-desktop-portal@x.service"),
            Placed::Nobody
        );
    }

    #[test]
    fn systemd_init_scope_means_nobody() {
        assert_eq!(placed_in("0::/init.scope\n"), Placed::Nobody);
    }

    #[test]
    fn gnome_shell_services_are_not_yet_moved_out_of_gnome_shell() {
        for flavour in ["wayland", "ubuntu", "x11"] {
            assert_eq!(
                in_session_slice(&format!("org.gnome.Shell@{flavour}.service")),
                Placed::NotYetMovedOutOfGnomeShell
            );
        }
    }

    #[test]
    fn a_gnome_shell_name_without_an_at_is_unknown() {
        assert_eq!(in_session_slice("org.gnome.Shell.service"), Placed::Unknown);
    }

    #[test]
    fn a_login_session_scope_is_unknown() {
        assert_eq!(
            placed_in("0::/user.slice/user-1000.slice/session-2.scope\n"),
            Placed::Unknown
        );
    }

    #[test]
    fn the_root_cgroup_is_unknown() {
        assert_eq!(placed_in("0::/\n"), Placed::Unknown);
        assert_eq!(placed_in("0::\n"), Placed::Unknown);
    }

    #[test]
    fn empty_text_is_unknown() {
        assert_eq!(placed_in(""), Placed::Unknown);
    }

    #[test]
    fn garbage_is_unknown() {
        assert_eq!(placed_in("not a cgroup at all"), Placed::Unknown);
        assert_eq!(placed_in("::::\n\n///"), Placed::Unknown);
    }

    #[test]
    fn too_many_dash_words_are_unknown() {
        assert_eq!(in_app_slice("app-gnome-a-b-c-1.scope"), Placed::Unknown);
    }

    #[test]
    fn an_empty_random_part_is_unknown() {
        assert_eq!(in_app_slice("app-x-.scope"), Placed::Unknown);
    }

    #[test]
    fn a_scope_without_any_dash_after_the_prefix_is_unknown() {
        assert_eq!(in_app_slice("app-firefox.scope"), Placed::Unknown);
    }

    #[test]
    fn an_unknown_escape_is_unknown() {
        assert_eq!(in_app_slice(r"app-gnome-bad\q-1.scope"), Placed::Unknown);
    }

    #[test]
    fn a_truncated_escape_is_unknown() {
        assert_eq!(in_app_slice(r"app-gnome-bad\x2-1.scope"), Placed::Unknown);
    }

    #[test]
    fn a_non_hex_escape_is_unknown() {
        assert_eq!(in_app_slice(r"app-gnome-bad\xzz-1.scope"), Placed::Unknown);
    }

    #[test]
    fn an_escape_that_is_not_utf8_is_unknown() {
        assert_eq!(in_app_slice(r"app-gnome-bad\xff-1.scope"), Placed::Unknown);
    }

    #[test]
    fn an_escaped_slash_or_space_is_not_an_app_id() {
        assert_eq!(in_app_slice(r"app-gnome-a\x2fb-1.scope"), Placed::Unknown);
        assert_eq!(in_app_slice(r"app-gnome-a\x20b-1.scope"), Placed::Unknown);
    }

    #[test]
    fn an_id_starting_with_a_dot_is_not_an_app_id() {
        assert_eq!(in_app_slice("app-gnome-.hidden-1.scope"), Placed::Unknown);
    }

    #[test]
    fn units_that_do_not_start_with_app_are_unknown() {
        assert_eq!(in_app_slice("gnome-firefox-1.scope"), Placed::Unknown);
    }

    #[test]
    fn the_deepest_unit_decides() {
        assert_eq!(
            placed_in(&format!(
                "{USER}app-org.gnome.Terminal.slice/vte-spawn-1.scope\n"
            )),
            app("org.gnome.Terminal")
        );
        assert_eq!(
            placed_in(&format!("{USER}app-org.kde.konsole-5.scope/dbus.service\n")),
            Placed::Nobody
        );
    }

    #[test]
    fn a_cgroup_v1_systemd_line_is_read_among_other_lines() {
        let text = "12:cpu,cpuacct:/user.slice\n\
                    3:memory:/user.slice\n\
                    1:name=systemd:/user.slice/user-1000.slice/user@1000.service/app.slice/app-gnome-firefox-77.scope\n";
        assert_eq!(placed_in(text), app("firefox"));
    }

    #[test]
    fn the_v1_systemd_line_is_used_when_the_unified_line_is_the_root() {
        let text = "1:name=systemd:/user.slice/app-gnome-firefox-77.scope\n0::/\n";
        assert_eq!(placed_in(text), app("firefox"));
    }

    #[test]
    fn the_unified_line_wins_over_the_v1_line() {
        let text = "1:name=systemd:/user.slice/app-gnome-firefox-77.scope\n\
                    0::/user.slice/app-gnome-chromium-5.scope\n";
        assert_eq!(placed_in(text), app("chromium"));
    }

    #[test]
    fn v1_lines_without_a_systemd_controller_are_unknown() {
        assert_eq!(
            placed_in("12:cpu:/user.slice/app-gnome-firefox-77.scope\n"),
            Placed::Unknown
        );
    }

    #[test]
    fn unescaping_plain_text_changes_nothing() {
        assert_eq!(
            unescaped("org.kde.dolphin").as_deref(),
            Some("org.kde.dolphin")
        );
    }

    #[test]
    fn unescaping_reads_hex_in_either_case() {
        assert_eq!(unescaped(r"a\x2Db").as_deref(), Some("a-b"));
        assert_eq!(unescaped(r"a\x2db").as_deref(), Some("a-b"));
    }

    #[test]
    fn unescaping_a_lone_backslash_fails() {
        assert_eq!(unescaped("a\\"), None);
    }

    #[test]
    fn the_parent_is_the_fourth_field_of_a_stat_line() {
        assert_eq!(parent_in("1234 (firefox) S 567 1234 1234 0 -1"), Some(567));
    }

    #[test]
    fn the_parent_is_found_after_the_last_parenthesis() {
        assert_eq!(parent_in("1234 (we) ird) (name) R 89 1 1 0 -1"), Some(89));
    }

    #[test]
    fn a_stat_line_that_stops_short_has_no_parent() {
        assert_eq!(parent_in("1234 (firefox) S"), None);
        assert_eq!(parent_in("1234 (firefox)"), None);
        assert_eq!(parent_in("no parentheses"), None);
        assert_eq!(parent_in(""), None);
    }

    #[test]
    fn a_stat_line_with_a_parent_that_is_not_a_number_has_no_parent() {
        assert_eq!(parent_in("1234 (firefox) S abc 1"), None);
    }

    #[derive(Default)]
    struct Tree {
        parents: HashMap<u32, u32>,
        programs: HashMap<u32, String>,
    }

    impl Tree {
        fn with(mut self, pid: u32, parent: u32, program: &str) -> Self {
            self.parents.insert(pid, parent);
            self.programs.insert(pid, program.to_owned());
            self
        }

        fn chain(programs: &[&str]) -> Self {
            programs
                .iter()
                .enumerate()
                .fold(Self::default(), |tree, (at, program)| {
                    let pid = 100 + at as u32;
                    tree.with(pid, pid + 1, &format!("/usr/bin/{program}"))
                })
        }
    }

    impl Procs for Tree {
        fn parent_of(&self, pid: u32) -> Option<u32> {
            self.parents.get(&pid).copied()
        }

        fn program_of(&self, pid: u32) -> Option<PathBuf> {
            self.programs.get(&pid).map(PathBuf::from)
        }
    }

    #[test]
    fn the_first_program_that_is_not_a_launcher_is_the_app() {
        let tree = Tree::chain(&["xdg-open", "gio", "thunderbird"]);
        assert_eq!(first_app_above(&tree, 100).as_deref(), Some("thunderbird"));
    }

    #[test]
    fn a_program_right_at_the_start_is_the_app() {
        let tree = Tree::chain(&["thunderbird"]);
        assert_eq!(first_app_above(&tree, 100).as_deref(), Some("thunderbird"));
    }

    #[test]
    fn every_launcher_is_walked_past() {
        for launcher in IN_BETWEEN {
            let tree = Tree::chain(&[launcher, "evolution"]);
            assert_eq!(
                first_app_above(&tree, 100).as_deref(),
                Some("evolution"),
                "{launcher}"
            );
        }
    }

    #[test]
    fn a_launcher_with_a_version_number_is_walked_past() {
        let tree = Tree::chain(&["kde-open5", "kioclient6", "kate"]);
        assert_eq!(first_app_above(&tree, 100).as_deref(), Some("kate"));
    }

    #[test]
    fn a_program_that_only_starts_like_a_launcher_is_the_app() {
        let tree = Tree::chain(&["shotwell"]);
        assert_eq!(first_app_above(&tree, 100).as_deref(), Some("shotwell"));
    }

    #[test]
    fn a_deleted_program_keeps_its_name() {
        let tree = Tree::default()
            .with(100, 101, "/usr/bin/xdg-open (deleted)")
            .with(101, 1, "/opt/mail/mailer (deleted)");
        assert_eq!(first_app_above(&tree, 100).as_deref(), Some("mailer"));
    }

    #[test]
    fn programs_that_are_nobody_stop_the_walk_with_nothing() {
        for program in NOBODY_ABOVE {
            let tree = Tree::chain(&["xdg-open", program, "thunderbird"]);
            assert_eq!(first_app_above(&tree, 100), None, "{program}");
        }
    }

    #[test]
    fn a_portal_backend_stops_the_walk_with_nothing() {
        let tree = Tree::chain(&["xdg-open", "xdg-desktop-portal-gnome", "thunderbird"]);
        assert_eq!(first_app_above(&tree, 100), None);
    }

    #[test]
    fn an_app_activated_over_dbus_is_named_without_its_bus_name() {
        for unit in [
            r"app-dbus\x2d:1.2\x2dorg.gnome.Nautilus@0.service",
            "dbus-:1.2-org.gnome.Nautilus@0.service",
        ] {
            assert_eq!(
                placed_in(&format!("{USER}{unit}")),
                app("org.gnome.Nautilus"),
                "{unit}"
            );
        }
        assert_eq!(
            placed_in(&format!("{USER}dbus-:x-y@0.service")),
            Placed::Unknown
        );
    }

    #[test]
    fn a_program_at_pid_one_or_below_gives_nothing() {
        let tree = Tree::chain(&["xdg-open"]).with(101, 1, "/usr/bin/thunderbird");
        assert_eq!(first_app_above(&tree, 1), None);
        assert_eq!(first_app_above(&tree, 0), None);
    }

    #[test]
    fn reaching_pid_one_through_launchers_gives_nothing() {
        let tree = Tree::default()
            .with(100, 50, "/usr/bin/xdg-open")
            .with(50, 1, "/usr/bin/sh");
        assert_eq!(first_app_above(&tree, 100), None);
    }

    #[test]
    fn an_unreadable_program_gives_nothing() {
        let tree = Tree::default().with(100, 101, "/usr/bin/xdg-open");
        assert_eq!(first_app_above(&tree, 100), None);
    }

    #[test]
    fn a_launcher_whose_parent_is_unknown_gives_nothing() {
        let mut tree = Tree::default().with(100, 101, "/usr/bin/xdg-open");
        tree.parents.clear();
        assert_eq!(first_app_above(&tree, 100), None);
    }

    #[test]
    fn the_app_can_be_the_sixteenth_program_but_not_the_seventeenth() {
        let mut programs = vec!["sh"; 15];
        programs.push("thunderbird");
        assert_eq!(
            first_app_above(&Tree::chain(&programs), 100).as_deref(),
            Some("thunderbird")
        );
        let mut programs = vec!["sh"; 16];
        programs.push("thunderbird");
        assert_eq!(first_app_above(&Tree::chain(&programs), 100), None);
    }

    #[test]
    fn a_parent_loop_gives_nothing() {
        let tree = Tree::default()
            .with(100, 101, "/usr/bin/sh")
            .with(101, 100, "/usr/bin/bash");
        assert_eq!(first_app_above(&tree, 100), None);
    }

    struct Scratch(PathBuf);

    impl Scratch {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!(
                "linkunbound-link-source-{name}-{}",
                std::process::id()
            ));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).expect("a scratch directory");
            Self(dir)
        }

        fn dir(&self, name: &str) -> PathBuf {
            let dir = self.0.join(name);
            std::fs::create_dir_all(&dir).expect("an applications directory");
            dir
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn desktop(path: &Path, lines: &str) {
        std::fs::create_dir_all(path.parent().expect("a parent")).expect("a directory");
        std::fs::write(
            path,
            format!("[Desktop Entry]\nType=Application\nExec=app\n{lines}\n"),
        )
        .expect("a desktop entry");
    }

    fn spanish() -> Vec<String> {
        vec!["es".to_owned()]
    }

    #[test]
    fn the_label_is_the_name_of_the_desktop_entry() {
        let scratch = Scratch::new("name");
        let apps = scratch.dir("applications");
        desktop(&apps.join("org.kde.kate.desktop"), "Name=Kate");
        let origin = origin_of("org.kde.kate", &[apps], &[]);
        assert_eq!(origin.key, "org.kde.kate");
        assert_eq!(origin.label, "Kate");
    }

    #[test]
    fn the_label_follows_the_locale() {
        let scratch = Scratch::new("locale");
        let apps = scratch.dir("applications");
        desktop(
            &apps.join("mail.desktop"),
            "Name=Mail\nName[es]=Correo\nName[fr]=Courrier",
        );
        assert_eq!(
            origin_of("mail", std::slice::from_ref(&apps), &spanish()).label,
            "Correo"
        );
        assert_eq!(origin_of("mail", &[apps], &[]).label, "Mail");
    }

    #[test]
    fn a_locale_without_a_translation_falls_back_to_the_plain_name() {
        let scratch = Scratch::new("fallback");
        let apps = scratch.dir("applications");
        desktop(&apps.join("mail.desktop"), "Name=Mail\nName[fr]=Courrier");
        assert_eq!(origin_of("mail", &[apps], &spanish()).label, "Mail");
    }

    #[test]
    fn the_first_directory_with_the_entry_wins() {
        let scratch = Scratch::new("first");
        let first = scratch.dir("first");
        let second = scratch.dir("second");
        desktop(&second.join("mail.desktop"), "Name=System Mail");
        desktop(&first.join("mail.desktop"), "Name=My Mail");
        assert_eq!(origin_of("mail", &[first, second], &[]).label, "My Mail");
    }

    #[test]
    fn a_later_directory_is_used_when_the_first_has_no_entry() {
        let scratch = Scratch::new("later");
        let first = scratch.dir("first");
        let second = scratch.dir("second");
        desktop(&second.join("mail.desktop"), "Name=System Mail");
        assert_eq!(
            origin_of("mail", &[first, second], &[]).label,
            "System Mail"
        );
    }

    #[test]
    fn a_dashed_id_is_also_found_in_nested_directories() {
        let scratch = Scratch::new("nested");
        let apps = scratch.dir("applications");
        desktop(&apps.join("kde").join("kate.desktop"), "Name=Kate Nested");
        let origin = origin_of("kde-kate", &[apps], &[]);
        assert_eq!(origin.key, "kde-kate");
        assert_eq!(origin.label, "Kate Nested");
    }

    #[test]
    fn the_flat_file_wins_over_the_nested_one_in_the_same_directory() {
        let scratch = Scratch::new("flat");
        let apps = scratch.dir("applications");
        desktop(&apps.join("kde-kate.desktop"), "Name=Flat");
        desktop(&apps.join("kde").join("kate.desktop"), "Name=Nested");
        assert_eq!(origin_of("kde-kate", &[apps], &[]).label, "Flat");
    }

    #[test]
    fn an_app_without_a_desktop_entry_is_labelled_with_its_id() {
        let scratch = Scratch::new("missing");
        let apps = scratch.dir("applications");
        let origin = origin_of("ghost", &[apps], &[]);
        assert_eq!(origin.key, "ghost");
        assert_eq!(origin.label, "ghost");
    }

    #[test]
    fn no_directories_label_the_app_with_its_id() {
        assert_eq!(origin_of("ghost", &[], &[]).label, "ghost");
    }

    #[test]
    fn an_entry_with_a_blank_name_is_labelled_with_its_id() {
        let scratch = Scratch::new("blank");
        let apps = scratch.dir("applications");
        desktop(&apps.join("blank.desktop"), "Name=   ");
        assert_eq!(origin_of("blank", &[apps], &[]).label, "blank");
    }

    #[test]
    fn an_entry_without_a_name_is_labelled_with_its_id() {
        let scratch = Scratch::new("nameless");
        let apps = scratch.dir("applications");
        desktop(&apps.join("nameless.desktop"), "Comment=No name here");
        assert_eq!(origin_of("nameless", &[apps], &[]).label, "nameless");
    }

    #[test]
    fn the_name_is_trimmed() {
        let scratch = Scratch::new("trim");
        let apps = scratch.dir("applications");
        desktop(&apps.join("spaced.desktop"), "Name= Spaced \t");
        assert_eq!(origin_of("spaced", &[apps], &[]).label, "Spaced");
    }

    #[test]
    fn a_directory_named_like_an_entry_is_not_an_entry() {
        let scratch = Scratch::new("directory");
        let apps = scratch.dir("applications");
        std::fs::create_dir_all(apps.join("odd.desktop")).expect("a directory");
        assert_eq!(origin_of("odd", &[apps], &[]).label, "odd");
    }
}
