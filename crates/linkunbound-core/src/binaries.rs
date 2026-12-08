use linkunbound_platform::{Current, Facts};
use std::path::{Path, PathBuf};

pub const RESIDENT: &str = "linkunbound-shell";
pub const HUSHED: &str = "--hushed";
pub const SETTINGS: &str = "linkunbound-settings";
/// What settings hands the resident to show the picker over a sample link, in place of a link.
pub const PREVIEW: &str = "--preview";
/// What the resident hands settings to open it on the browsers, to add one.
pub const BROWSERS: &str = "--browsers";
/// What the resident hands settings when it quits, so no window is left behind it.
pub const QUIT: &str = "--quit";
/// What the resident hands settings with the leave to come to the front it was given: the
/// single-instance hand-over carries the arguments, never the environment.
pub const ACTIVATION_TOKEN: &str = "--activation-token=";

#[must_use]
pub fn activation_token_arg(token: &str) -> String {
    format!("{ACTIVATION_TOKEN}{token}")
}

/// The last token on the command line that holds anything at all.
#[must_use]
pub fn activation_token_in(args: &[String]) -> Option<&str> {
    args.iter().rev().find_map(|one| {
        one.strip_prefix(ACTIVATION_TOKEN)
            .filter(|token| !token.trim().is_empty())
    })
}

fn named<F: Facts>(beside: &Path, stem: &str) -> PathBuf {
    beside.with_file_name(format!("{stem}{}", F::EXE_SUFFIX))
}

/// The binary the shell must invoke with a link. Registering anything else —
/// the settings window, most of all — leaves Windows handing links to a process
/// that does not know what to do with one.
#[must_use]
pub fn link_handler(running: &Path) -> PathBuf {
    named::<Current>(running, RESIDENT)
}

#[must_use]
pub fn settings_binary(running: &Path) -> PathBuf {
    named::<Current>(running, SETTINGS)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Registered {
    /// The command names the resident, at the place it is running from.
    Correct,
    /// Registered, but the command names something else entirely.
    Elsewhere(String),
    /// Registered to our own settings binary: the failure this check exists for.
    WrongBinary(String),
    Absent,
}

/// Reads a registered command and says what it really points at. The comparison
/// is by path, not by "is it us": a second install, a leftover from a move, or
/// the wrong binary of this very build all read as registered otherwise.
#[must_use]
pub fn what_is_registered(command: Option<&str>, expected: &Path) -> Registered {
    let Some(command) = command else {
        return Registered::Absent;
    };
    let command = command.trim();
    let path = match command.strip_prefix('"') {
        Some(quoted) => quoted.split('"').next().unwrap_or(quoted),
        None => command.strip_suffix("%1").unwrap_or(command).trim(),
    };
    if path.is_empty() {
        return Registered::Absent;
    }
    let tidy = |p: &str| p.replace('/', "\\").to_ascii_lowercase();

    if tidy(path) == tidy(&expected.to_string_lossy()) {
        return Registered::Correct;
    }
    if tidy(path) == tidy(&settings_binary(expected).to_string_lossy()) {
        return Registered::WrongBinary(path.to_owned());
    }
    Registered::Elsewhere(path.to_owned())
}

#[cfg(test)]
mod tests {
    #[cfg(windows)]
    use super::settings_binary;
    use super::{
        Registered, activation_token_arg, activation_token_in, link_handler, named,
        what_is_registered,
    };
    use linkunbound_platform::fake::{self, MacLike, OtherLike, WindowsLike};
    use linkunbound_platform::{Current, Facts};
    use std::path::{Path, PathBuf};

    fn said(args: &[&str]) -> Vec<String> {
        args.iter().map(|&one| one.to_owned()).collect()
    }

    #[test]
    fn the_token_handed_to_settings_reads_back_as_itself() {
        let token = "gnome-shell/tabear/2-host_TIME3";
        let args = said(&["linkunbound-settings", &activation_token_arg(token)]);
        assert_eq!(activation_token_in(&args), Some(token));
    }

    #[test]
    fn no_token_or_a_blank_one_is_no_token() {
        assert_eq!(activation_token_in(&said(&["linkunbound-settings"])), None);
        assert_eq!(
            activation_token_in(&said(&["s", "--activation-token=", "--browsers"])),
            None
        );
        assert_eq!(
            activation_token_in(&said(&["s", &activation_token_arg("  ")])),
            None
        );
        assert_eq!(
            activation_token_in(&said(&["s", "--activation-token", "kwin-4"])),
            None,
            "the name and the token travel as one argument"
        );
    }

    #[test]
    fn a_token_keeps_its_own_equals_signs_and_spaces() {
        for token in ["a=b=c", "two words", "trail=", " lead"] {
            let args = said(&["s", &activation_token_arg(token)]);
            assert_eq!(activation_token_in(&args), Some(token));
        }
    }

    #[test]
    fn the_last_token_given_wins() {
        let args = said(&[
            "s",
            &activation_token_arg("kwin-4"),
            "--browsers",
            &activation_token_arg("kwin-5"),
        ]);
        assert_eq!(activation_token_in(&args), Some("kwin-5"));
        let blank_last = said(&["s", &activation_token_arg("kwin-4"), "--activation-token="]);
        assert_eq!(activation_token_in(&blank_last), Some("kwin-4"));
    }

    #[test]
    fn each_system_names_its_binaries_with_its_own_suffix() {
        let beside = Path::new("/opt/linkunbound/linkunbound-settings");
        assert_eq!(
            named::<fake::System<WindowsLike>>(beside, "linkunbound-shell"),
            Path::new("/opt/linkunbound/linkunbound-shell.exe")
        );
        assert_eq!(
            named::<fake::System<MacLike>>(beside, "linkunbound-shell"),
            Path::new("/opt/linkunbound/linkunbound-shell")
        );
        assert_eq!(
            named::<fake::System<OtherLike>>(beside, "linkunbound-shell"),
            Path::new("/opt/linkunbound/linkunbound-shell")
        );
    }

    fn at(dir: &str) -> PathBuf {
        Path::new(dir).join(format!(
            "linkunbound-shell{}",
            <Current as Facts>::EXE_SUFFIX
        ))
    }

    #[test]
    fn the_handler_is_the_resident_whichever_binary_asks() {
        let from_settings = Path::new(r"C:\Program Files\LinkUnbound\linkunbound-settings.exe");
        let from_resident = Path::new(r"C:\Program Files\LinkUnbound\linkunbound-shell.exe");
        assert_eq!(link_handler(from_settings), link_handler(from_resident));
        assert!(
            link_handler(from_settings)
                .to_string_lossy()
                .contains("shell")
        );
    }

    #[cfg(windows)]
    #[test]
    fn our_own_settings_binary_is_named_as_the_wrong_one() {
        let expected = at(r"C:\Program Files\LinkUnbound");
        let wrong = settings_binary(&expected).to_string_lossy().into_owned();
        assert_eq!(
            what_is_registered(Some(&format!("\"{wrong}\" \"%1\"")), &expected),
            Registered::WrongBinary(wrong)
        );
    }

    #[cfg(windows)]
    #[test]
    fn a_build_tree_left_over_from_debugging_is_not_mistaken_for_ours() {
        let installed = at(r"C:\Program Files\LinkUnbound");
        let debug = at(r"D:\Code\LinkUnbound\target\debug");
        let command = format!("\"{}\" \"%1\"", debug.to_string_lossy());
        assert_eq!(
            what_is_registered(Some(&command), &installed),
            Registered::Elsewhere(debug.to_string_lossy().into_owned())
        );
    }

    #[cfg(windows)]
    #[test]
    fn the_right_command_reads_as_correct_however_it_is_spelled() {
        let expected = at(r"C:\Program Files\LinkUnbound");
        for spelling in [
            format!("\"{}\" \"%1\"", expected.to_string_lossy()),
            format!("{} %1", expected.to_string_lossy()),
            format!(
                "\"{}\" \"%1\"",
                expected.to_string_lossy().to_ascii_uppercase()
            ),
            format!(
                "\"{}\" \"%1\"",
                expected.to_string_lossy().replace('\\', "/")
            ),
        ] {
            assert_eq!(
                what_is_registered(Some(&spelling), &expected),
                Registered::Correct,
                "{spelling}"
            );
        }
    }

    #[test]
    fn nothing_registered_is_not_read_as_something() {
        assert_eq!(
            what_is_registered(None, &at("/opt/linkunbound")),
            Registered::Absent
        );
    }
}
