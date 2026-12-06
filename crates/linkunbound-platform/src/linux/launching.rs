use crate::{Launching, System, unix};
use std::io;
use std::process::{Child, Command};

/// Both names a compositor reads the token under: Wayland's and the older startup notification's.
const TOKEN_NAMES: [&str; 2] = ["XDG_ACTIVATION_TOKEN", "DESKTOP_STARTUP_ID"];

/// The token goes to the child alone: this process's own environment is never written.
fn command(exe: &str, args: &[String], token: Option<&str>) -> Command {
    let mut command = Command::new(exe);
    command.args(args);
    if let Some(token) = token.filter(|token| !token.is_empty()) {
        for name in TOKEN_NAMES {
            command.env(name, token);
        }
    }
    command
}

impl Launching for System {
    fn spawn(&self, exe: &str, args: &[String], token: Option<&str>) -> io::Result<()> {
        let child = command(exe, args, token).spawn()?;
        self.forget(child);
        Ok(())
    }

    fn forget(&self, child: Child) {
        unix::forget(child);
    }

    fn windowless(&self, _command: &mut Command) {}
}

#[cfg(test)]
mod tests {
    use super::{TOKEN_NAMES, command};
    use std::ffi::OsStr;

    fn handed(token: Option<&str>) -> Vec<(String, Option<String>)> {
        let built = command("browser", &["https://a.test/".to_owned()], token);
        built
            .get_envs()
            .map(|(name, value)| {
                (
                    name.to_string_lossy().into_owned(),
                    value.map(|v| v.to_string_lossy().into_owned()),
                )
            })
            .collect()
    }

    #[test]
    fn the_token_reaches_the_child_under_both_names() {
        let mut got = handed(Some("gnome-shell/Files/1-2-host_TIME3"));
        got.sort();
        let mut wanted: Vec<_> = TOKEN_NAMES
            .iter()
            .map(|name| {
                (
                    (*name).to_owned(),
                    Some("gnome-shell/Files/1-2-host_TIME3".to_owned()),
                )
            })
            .collect();
        wanted.sort();
        assert_eq!(got, wanted);
    }

    #[test]
    fn without_a_token_the_child_gets_the_environment_as_it_is() {
        assert!(handed(None).is_empty());
        assert!(handed(Some("")).is_empty(), "an empty token is no token");
    }

    #[test]
    fn the_arguments_are_kept_as_given() {
        let built = command("browser", &["--new-window".to_owned()], Some("t"));
        assert_eq!(built.get_program(), OsStr::new("browser"));
        assert!(built.get_args().eq([OsStr::new("--new-window")]));
    }
}
