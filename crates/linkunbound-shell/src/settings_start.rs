//! How the resident starts settings, and what it hands it to come to the front.

use std::path::Path;
use std::process::Command;

/// Both names a toolkit reads a leave under, Wayland's and the older startup notification's.
const LEAVE_NAMES: [&str; 2] = ["XDG_ACTIVATION_TOKEN", "DESKTOP_STARTUP_ID"];

/// The settings binary beside `here`. The argument reaches a settings already open, which the
/// single-instance hand-over tells only the command line; the environment, one starting anew.
/// Without a leave the child gets neither name: this process may still hold the one it was
/// started with, good only once.
#[must_use]
pub fn command(here: &Path, args: &[&str], leave: Option<&str>) -> Command {
    let mut command = Command::new(linkunbound_core::settings_binary(here));
    command.args(args);
    let leave = leave.filter(|leave| !leave.trim().is_empty());
    if let Some(leave) = leave {
        command.arg(linkunbound_core::activation_token_arg(leave));
    }
    for name in LEAVE_NAMES {
        match leave {
            Some(leave) => command.env(name, leave),
            None => command.env_remove(name),
        };
    }
    command
}

#[cfg(test)]
mod tests {
    use super::{LEAVE_NAMES, command};
    use std::path::Path;

    fn handed(leave: Option<&str>) -> (Vec<String>, Vec<(String, Option<String>)>) {
        let built = command(
            Path::new("/opt/tabear/linkunbound-shell"),
            &["--browsers"],
            leave,
        );
        let args = built
            .get_args()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect();
        let mut envs: Vec<_> = built
            .get_envs()
            .map(|(name, value)| {
                (
                    name.to_string_lossy().into_owned(),
                    value.map(|value| value.to_string_lossy().into_owned()),
                )
            })
            .collect();
        envs.sort();
        (args, envs)
    }

    #[test]
    fn it_is_the_settings_binary_beside_the_resident() {
        let built = command(Path::new("/opt/tabear/linkunbound-shell"), &[], None);
        assert_eq!(
            Path::new(built.get_program()),
            linkunbound_core::settings_binary(Path::new("/opt/tabear/linkunbound-shell"))
        );
    }

    #[test]
    fn settings_gets_the_leave_as_an_argument_and_under_both_names() {
        let (args, envs) = handed(Some("kwin-4"));
        assert_eq!(args, ["--browsers", "--activation-token=kwin-4"]);
        let mut wanted: Vec<_> = LEAVE_NAMES
            .iter()
            .map(|name| ((*name).to_owned(), Some("kwin-4".to_owned())))
            .collect();
        wanted.sort();
        assert_eq!(envs, wanted);
    }

    #[test]
    fn a_leave_with_an_equals_sign_goes_out_whole() {
        let (args, envs) = handed(Some("host=a b"));
        assert_eq!(args, ["--browsers", "--activation-token=host=a b"]);
        assert!(
            envs.iter()
                .all(|(_, value)| value.as_deref() == Some("host=a b"))
        );
    }

    #[test]
    fn without_a_leave_settings_gets_no_argument_and_neither_name() {
        for leave in [None, Some(""), Some("  ")] {
            let (args, envs) = handed(leave);
            assert_eq!(args, ["--browsers"]);
            assert_eq!(envs.len(), LEAVE_NAMES.len());
            assert!(
                envs.iter().all(|(name, value)| {
                    LEAVE_NAMES.contains(&name.as_str()) && value.is_none()
                })
            );
        }
    }
}
