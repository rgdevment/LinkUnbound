use crate::Browser;
use linkunbound_platform::{Current, Launching};
use std::io;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Opens {
    Manager,
    Browser,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileManager {
    pub exe: String,
    pub args: Vec<String>,
    pub opens: Opens,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Family {
    Picker(&'static str),
    Gecko,
    Other,
}

const PICKERS: [(&str, &str); 5] = [
    ("brave", "brave://profile-picker"),
    ("vivaldi", "vivaldi://profile-picker"),
    ("thorium", "chrome://profile-picker"),
    ("chromium", "chrome://profile-picker"),
    ("chrome", "chrome://profile-picker"),
];

const GECKO: [&str; 4] = ["firefox", "librewolf", "waterfox", "floorp"];

const GROUPS: &str = "Profile Groups";

#[must_use]
pub fn profile_manager(browser: &Browser) -> ProfileManager {
    profile_manager_on(browser, is_bundle(&browser.exe))
}

pub fn open_profile_manager(browser: &Browser) -> io::Result<Opens> {
    open_on(&Current, browser)
}

fn open_on(system: &impl Launching, browser: &Browser) -> io::Result<Opens> {
    let manager = profile_manager(browser);
    system.spawn(&manager.exe, &manager.args, None)?;
    Ok(manager.opens)
}

fn profile_manager_on(browser: &Browser, bundle: bool) -> ProfileManager {
    let way_in = match family_of(browser) {
        // With a single profile Chromium drops the address and opens a new tab.
        Family::Picker(address) if browser.profiles.len() >= 2 => Some(address),
        Family::Gecko if uses_the_new_manager(browser) => Some("about:profilemanager"),
        Family::Gecko => Some("-P"),
        Family::Picker(_) | Family::Other => None,
    };
    let opens = if way_in.is_some() {
        Opens::Manager
    } else {
        Opens::Browser
    };
    let mut args = browser.extra_args.clone();
    args.extend(inferred_user_data_dir(browser));
    args.extend(way_in.map(str::to_owned));

    if bundle && opens == Opens::Manager {
        // `open -a` drops `--args` when the app already runs and sends a lone `-P` as a document.
        let mut wrapped = vec![
            "-n".to_owned(),
            "-a".to_owned(),
            browser.exe.clone(),
            "--args".to_owned(),
        ];
        wrapped.extend(args);
        return ProfileManager {
            exe: "/usr/bin/open".to_owned(),
            args: wrapped,
            opens,
        };
    }
    ProfileManager {
        exe: browser.exe.clone(),
        args,
        opens,
    }
}

/// A browser added by hand carries the data folder found beside it on its profiles, not in its own arguments.
fn inferred_user_data_dir(browser: &Browser) -> Option<String> {
    let typed = |arg: &String| arg.starts_with("--user-data-dir=");
    if browser.extra_args.iter().any(typed) {
        return None;
    }
    browser
        .profiles
        .first()?
        .args
        .iter()
        .find(|arg| typed(arg))
        .cloned()
}

/// Only macOS has app bundles, and they are folders: the same test its launcher makes.
fn is_bundle(exe: &str) -> bool {
    exe.trim_end_matches('/')
        .to_ascii_lowercase()
        .ends_with(".app")
        && Path::new(exe).is_dir()
}

fn family_of(browser: &Browser) -> Family {
    let named = name_of(browser);
    if let Some((_, address)) = PICKERS.iter().find(|(marker, _)| named.contains(marker)) {
        return Family::Picker(address);
    }
    let zen = named
        .split(|c: char| !c.is_ascii_alphanumeric())
        .any(|word| word == "zen");
    if zen || GECKO.iter().any(|marker| named.contains(marker)) {
        return Family::Gecko;
    }
    Family::Other
}

fn name_of(browser: &Browser) -> String {
    let mut parts = browser
        .exe
        .rsplit(['\\', '/'])
        .filter(|part| !part.is_empty());
    let file = parts.next().unwrap_or_default();
    let named = if file.eq_ignore_ascii_case("flatpak") {
        flatpak_app(&browser.extra_args).unwrap_or_default()
    } else {
        match parts.next() {
            Some(folder) => format!("{folder}/{file}"),
            None => file.to_owned(),
        }
    };
    named.to_ascii_lowercase()
}

fn flatpak_app(args: &[String]) -> Option<String> {
    args.iter()
        .skip_while(|arg| *arg != "run")
        .skip(1)
        .find(|arg| !arg.starts_with('-'))
        .cloned()
}

fn uses_the_new_manager(browser: &Browser) -> bool {
    browser.profile_sources.iter().any(|source| {
        source
            .parent()
            .and_then(Path::file_name)
            .is_some_and(|folder| folder == GROUPS)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Profile;
    use linkunbound_platform::fake::{self, WindowsLike};
    use std::path::PathBuf;

    fn browser(exe: &str, profiles: usize, extra: &[&str]) -> Browser {
        Browser {
            id: "b".to_owned(),
            name: "B".to_owned(),
            exe: exe.to_owned(),
            profiles: (0..profiles)
                .map(|n| Profile {
                    id: format!("p{n}"),
                    name: format!("P{n}"),
                    ..Default::default()
                })
                .collect(),
            extra_args: extra.iter().map(|a| (*a).to_owned()).collect(),
            ..Default::default()
        }
    }

    fn strings(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| (*s).to_owned()).collect()
    }

    fn answer(b: &Browser) -> (Opens, Vec<String>) {
        let m = profile_manager_on(b, false);
        assert_eq!(m.exe, b.exe);
        (m.opens, m.args)
    }

    #[test]
    fn chromium_pickers_open_only_with_two_profiles() {
        let cases = [
            ("C:\\Brave\\brave.exe", "brave://profile-picker"),
            ("C:\\Vivaldi\\vivaldi.exe", "vivaldi://profile-picker"),
            ("/usr/bin/google-chrome", "chrome://profile-picker"),
            ("/usr/bin/chromium", "chrome://profile-picker"),
            ("C:\\Thorium\\thorium.exe", "chrome://profile-picker"),
        ];
        for (exe, address) in cases {
            for n in [0, 1] {
                assert_eq!(answer(&browser(exe, n, &[])), (Opens::Browser, vec![]));
            }
            assert_eq!(
                answer(&browser(exe, 2, &[])),
                (Opens::Manager, strings(&[address]))
            );
        }
    }

    #[test]
    fn edge_opera_safari_and_unknown_browsers_only_open_the_browser() {
        for exe in [
            "C:\\Microsoft\\Edge\\msedge.exe",
            "/usr/bin/microsoft-edge",
            "/usr/bin/flatpak",
            "C:\\Opera\\opera.exe",
            "/Applications/Safari.app",
            "/usr/bin/whatever",
        ] {
            let extra: &[&str] = if exe.ends_with("flatpak") {
                &["run", "com.microsoft.Edge"]
            } else {
                &["--x"]
            };
            let b = browser(exe, 3, extra);
            assert_eq!(answer(&b), (Opens::Browser, strings(extra)));
        }
    }

    #[test]
    fn gecko_is_a_manager_whatever_the_profile_count() {
        for exe in [
            "C:\\Mozilla Firefox\\firefox.exe",
            "/usr/bin/librewolf",
            "C:\\Waterfox\\waterfox.exe",
            "C:\\Zen Browser\\zen.exe",
            "/opt/zen/zen",
            "C:\\Floorp\\floorp.exe",
        ] {
            for n in [0, 1, 3] {
                assert_eq!(
                    answer(&browser(exe, n, &[])),
                    (Opens::Manager, strings(&["-P"]))
                );
            }
        }
    }

    #[test]
    fn profile_groups_selects_the_new_manager_and_profiles_ini_alone_does_not() {
        let mut b = browser("/usr/bin/firefox", 0, &[]);
        b.profile_sources = vec![PathBuf::from("/home/u/Firefox/profiles.ini")];
        assert_eq!(answer(&b).1, strings(&["-P"]));
        b.profile_sources
            .push(PathBuf::from("/home/u/Firefox/Profile Groups/abc.sqlite"));
        assert_eq!(
            answer(&b),
            (Opens::Manager, strings(&["about:profilemanager"]))
        );
        b.profile_sources = vec![PathBuf::from("/home/u/Profile Groups/x/abc.sqlite")];
        assert_eq!(answer(&b).1, strings(&["-P"]));
    }

    #[test]
    fn zen_only_counts_as_a_whole_word_in_the_file_or_its_folder() {
        for exe in [
            "C:\\Users\\Zen\\Apps\\foo.exe",
            "/home/chrome/bin/foo",
            "/usr/bin/zenith",
            "/usr/bin/citizen",
        ] {
            assert_eq!(answer(&browser(exe, 5, &[])), (Opens::Browser, vec![]));
        }
        assert_eq!(
            answer(&browser("/home/u/Zen/foo", 0, &[])).0,
            Opens::Manager
        );
        assert_eq!(
            answer(&browser("/opt/zen-browser/zen-bin", 0, &[])).0,
            Opens::Manager
        );
    }

    #[test]
    fn flatpak_reads_the_app_id_from_the_last_argument_that_names_one() {
        let cases = [
            (
                "com.brave.Browser",
                2,
                Opens::Manager,
                "brave://profile-picker",
            ),
            ("com.brave.Browser", 1, Opens::Browser, ""),
            (
                "org.chromium.Chromium",
                2,
                Opens::Manager,
                "chrome://profile-picker",
            ),
            ("org.mozilla.firefox", 0, Opens::Manager, "-P"),
            ("app.zen_browser.zen", 0, Opens::Manager, "-P"),
            ("com.microsoft.Edge", 4, Opens::Browser, ""),
        ];
        for (app, n, opens, way_in) in cases {
            let extra = ["run", "--branch=stable", app];
            let (got, args) = answer(&browser("/usr/bin/flatpak", n, &extra));
            let mut expected = strings(&extra);
            if !way_in.is_empty() {
                expected.push(way_in.to_owned());
            }
            assert_eq!((got, args), (opens, expected), "{app}");
        }
        assert_eq!(
            answer(&browser("/usr/bin/flatpak", 3, &["run"])).0,
            Opens::Browser
        );
    }

    #[test]
    fn flatpak_takes_the_app_after_run_and_not_what_follows_it() {
        let extra = [
            "run",
            "--branch=stable",
            "--command=chromium",
            "org.chromium.Chromium",
            "example.org",
        ];
        let (opens, args) = answer(&browser("/usr/bin/flatpak", 2, &extra));
        let mut expected = strings(&extra);
        expected.push("chrome://profile-picker".to_owned());
        assert_eq!((opens, args), (Opens::Manager, expected));

        let without_run = ["--branch=stable", "org.chromium.Chromium"];
        assert_eq!(
            answer(&browser("/usr/bin/flatpak", 2, &without_run)),
            (Opens::Browser, strings(&without_run))
        );
    }

    #[test]
    fn extra_arguments_always_go_before_the_way_in() {
        let b = browser("C:\\Brave\\brave.exe", 2, &["--user-data-dir=D:\\x"]);
        assert_eq!(
            answer(&b).1,
            strings(&["--user-data-dir=D:\\x", "brave://profile-picker"])
        );
    }

    #[test]
    fn a_mac_bundle_is_wrapped_in_open_only_when_it_opens_the_manager() {
        for exe in ["/Applications/Firefox.app", "/Applications/Firefox.APP/"] {
            let m = profile_manager_on(&browser(exe, 0, &["--x"]), true);
            assert_eq!(m.exe, "/usr/bin/open");
            assert_eq!(m.opens, Opens::Manager);
            assert_eq!(m.args, strings(&["-n", "-a", exe, "--args", "--x", "-P"]));
        }
        let m = profile_manager_on(&browser("/Applications/Brave.app", 2, &[]), true);
        assert_eq!(
            m.args,
            strings(&[
                "-n",
                "-a",
                "/Applications/Brave.app",
                "--args",
                "brave://profile-picker"
            ])
        );
    }

    #[test]
    fn a_browser_is_left_alone_without_a_manager_or_a_bundle_folder() {
        let single = profile_manager_on(&browser("/Applications/Brave.app", 1, &["--x"]), true);
        assert_eq!(single.exe, "/Applications/Brave.app");
        assert_eq!(single.args, strings(&["--x"]));
        assert_eq!(single.opens, Opens::Browser);

        let not_bundle = profile_manager_on(&browser("/Applications/Firefox.app", 0, &[]), false);
        assert_eq!(not_bundle.exe, "/Applications/Firefox.app");
        assert_eq!(not_bundle.args, strings(&["-P"]));
    }

    #[test]
    fn open_spawns_what_the_manager_asks_and_says_what_opened() {
        let system = fake::System::<WindowsLike>::new().with_installed("C:\\Brave\\brave.exe");
        let opens = open_on(&system, &browser("C:\\Brave\\brave.exe", 2, &["--x"]))
            .expect("an installed browser starts");
        assert_eq!(opens, Opens::Manager);
        assert_eq!(
            system.spawned(),
            [(
                "C:\\Brave\\brave.exe".to_owned(),
                strings(&["--x", "brave://profile-picker"])
            )]
        );

        let opens = open_on(&system, &browser("C:\\Brave\\brave.exe", 1, &[]))
            .expect("an installed browser starts");
        assert_eq!(opens, Opens::Browser);
    }

    #[test]
    fn a_spawn_error_comes_back_to_the_caller() {
        let system = fake::System::<WindowsLike>::new();
        let err = open_on(&system, &browser("C:\\Gone\\firefox.exe", 0, &[]))
            .expect_err("nothing is installed");
        assert_eq!(err.kind(), io::ErrorKind::NotFound);
        assert_eq!(system.spawned().len(), 1);
    }

    #[test]
    fn a_wrapped_bundle_that_exists_is_opened_through_open() {
        let dir = tempfile::tempdir().expect("a temp dir");
        let bundle = dir.path().join("Firefox.app");
        std::fs::create_dir(&bundle).expect("a bundle folder");
        let system = fake::System::<WindowsLike>::new().with_installed("/usr/bin/open");
        let b = browser(&bundle.to_string_lossy(), 0, &["--y"]);
        let opens = open_on(&system, &b).expect("an existing bundle opens");
        assert_eq!(opens, Opens::Manager);
        assert_eq!(
            system.spawned(),
            [(
                "/usr/bin/open".to_owned(),
                strings(&["-n", "-a", &b.exe, "--args", "--y", "-P"])
            )]
        );
    }

    #[test]
    fn a_missing_bundle_is_not_wrapped_and_its_own_path_is_spawned() {
        let dir = tempfile::tempdir().expect("a temp dir");
        let exe = dir
            .path()
            .join("Firefox.app")
            .to_string_lossy()
            .into_owned();
        let system = fake::System::<WindowsLike>::new();
        let err = open_on(&system, &browser(&exe, 0, &["--y"])).expect_err("no such bundle");
        assert_eq!(err.kind(), io::ErrorKind::NotFound);
        assert_eq!(system.spawned(), [(exe, strings(&["--y", "-P"]))]);
    }

    #[test]
    fn only_an_app_named_folder_that_exists_is_a_bundle() {
        let dir = tempfile::tempdir().expect("a temp dir");
        let folder = dir.path().join("X.app");
        std::fs::create_dir(&folder).expect("a bundle folder");
        let upper = dir.path().join("Y.APP");
        std::fs::create_dir(&upper).expect("a bundle folder");
        let file = dir.path().join("x.app.file");
        std::fs::write(&file, "").expect("a file");
        let plain_file = dir.path().join("z.app");
        std::fs::write(&plain_file, "").expect("a file");
        let named = |p: &std::path::Path| p.to_string_lossy().into_owned();

        assert!(is_bundle(&named(&folder)));
        assert!(is_bundle(&format!("{}/", named(&upper))));
        assert!(!is_bundle(&named(&plain_file)));
        assert!(!is_bundle(&named(&file)));
        assert!(!is_bundle(&named(dir.path())));
        assert!(!is_bundle("/Applications/X.app"));
    }

    #[test]
    fn a_hand_added_chromium_opens_the_picker_of_the_folder_its_profiles_came_from() {
        let beside = "--user-data-dir=/apps/chrome/User Data";
        let mut b = browser("/apps/chrome/chrome", 2, &[]);
        for p in &mut b.profiles {
            p.args = strings(&[beside, "--profile-directory=x"]);
        }
        assert_eq!(
            answer(&b),
            (
                Opens::Manager,
                strings(&[beside, "chrome://profile-picker"])
            )
        );

        b.extra_args = strings(&["--user-data-dir=/mine"]);
        assert_eq!(
            answer(&b).1,
            strings(&["--user-data-dir=/mine", "chrome://profile-picker"])
        );
    }
}
