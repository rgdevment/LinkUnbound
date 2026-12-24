use crate::{Launching, System, unix};
use std::io;
use std::path::Path;
use std::process::{Child, Command};

impl Launching for System {
    /// `open` reports a missing app on its own exit code, which nothing here waits for.
    fn spawn(&self, exe: &str, args: &[String], _token: Option<&str>) -> io::Result<()> {
        let app = Path::new(exe);
        if !app.exists() {
            return Err(io::Error::new(io::ErrorKind::NotFound, exe.to_owned()));
        }
        let child = command_for(app, args).spawn()?;
        self.forget(child);
        Ok(())
    }

    /// Arc refuses the second instance a switch needs, and the link is lost with it. Told by its
    /// program, which a copy renamed in Finder keeps.
    fn takes_only_links(&self, exe: &str) -> bool {
        Path::new(exe).join("Contents/MacOS/Arc").is_file()
    }

    fn forget(&self, child: Child) {
        unix::forget(child);
    }

    fn windowless(&self, _command: &mut Command) {}
}

#[derive(Debug, PartialEq, Eq)]
enum How {
    Itself,
    Bundle,
    Instance,
}

/// `open` drops what follows `--args` when the app already runs; an instance of its own does not.
/// Either way Launch Services starts the browser, so it answers for its own permissions rather
/// than for ours, and Safari's launch constraints are never tripped by running its executable.
/// A profile, Chromium's or Gecko's, is always a switch, so it never travels as a bare Apple Event.
fn how(app: &Path, args: &[String]) -> How {
    if !app.is_dir() {
        return How::Itself;
    }
    if args.len() > 1 {
        How::Instance
    } else {
        How::Bundle
    }
}

fn command_for(app: &Path, args: &[String]) -> Command {
    match how(app, args) {
        How::Itself => {
            let mut run = Command::new(app);
            run.args(args);
            run
        }
        How::Bundle => {
            let mut run = Command::new("/usr/bin/open");
            run.arg("-a").arg(app).args(args);
            run
        }
        How::Instance => {
            let mut run = Command::new("/usr/bin/open");
            run.arg("-n").arg("-a").arg(app).arg("--args").args(args);
            run
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{How, command_for, how};
    use crate::{Launching, System};
    use std::path::Path;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|a| (*a).to_owned()).collect()
    }

    fn spelled(command: &std::process::Command) -> Vec<String> {
        std::iter::once(command.get_program())
            .chain(command.get_args())
            .map(|a| a.to_string_lossy().into_owned())
            .collect()
    }

    #[test]
    fn a_bundle_with_nothing_but_a_link_is_opened_the_way_the_system_opens_one() {
        let app = Path::new("/Applications");
        assert_eq!(how(app, &args(&["https://a.test"])), How::Bundle);
        assert_eq!(
            spelled(&command_for(app, &args(&["https://a.test"]))),
            ["/usr/bin/open", "-a", "/Applications", "https://a.test"]
        );
    }

    #[test]
    fn a_link_carrying_a_switch_is_opened_as_an_instance_with_the_link_last() {
        let app = Path::new("/Applications");
        let carried = args(&[
            "--profile-directory=Work",
            "--incognito",
            "https://a.test/--x",
        ]);
        assert_eq!(how(app, &carried), How::Instance);
        assert_eq!(
            spelled(&command_for(app, &carried)),
            [
                "/usr/bin/open",
                "-n",
                "-a",
                "/Applications",
                "--args",
                "--profile-directory=Work",
                "--incognito",
                "https://a.test/--x"
            ]
        );
    }

    #[test]
    fn a_gecko_profile_by_name_is_opened_as_an_instance_with_the_link_last() {
        let app = Path::new("/Applications");
        let carried = args(&["-P", "Work", "https://a.test"]);
        assert_eq!(how(app, &carried), How::Instance);
        assert_eq!(
            spelled(&command_for(app, &carried)),
            [
                "/usr/bin/open",
                "-n",
                "-a",
                "/Applications",
                "--args",
                "-P",
                "Work",
                "https://a.test"
            ]
        );
    }

    #[test]
    fn a_gecko_profile_by_folder_keeps_the_spaces_of_its_path_as_one_argument() {
        let app = Path::new("/Applications");
        let folder = "/Users/x/Library/Application Support/Firefox/Profiles/a.b";
        let carried = args(&["--profile", folder, "https://a.test"]);
        assert_eq!(how(app, &carried), How::Instance);
        assert_eq!(
            spelled(&command_for(app, &carried)),
            [
                "/usr/bin/open",
                "-n",
                "-a",
                "/Applications",
                "--args",
                "--profile",
                folder,
                "https://a.test"
            ]
        );
    }

    #[test]
    fn arc_takes_only_links_under_any_name_and_no_other_browser_does() {
        let root = std::env::temp_dir().join(format!("linkunbound-arc-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for (bundle, program) in [
            ("Arc.app", "Arc"),
            ("My browser.app", "Arc"),
            ("Dia.app", "Dia"),
            ("Google Chrome.app", "Google Chrome"),
            ("Firefox.app", "firefox"),
        ] {
            let programs = root.join(bundle).join("Contents/MacOS");
            std::fs::create_dir_all(&programs).expect("a bundle");
            std::fs::write(programs.join(program), "").expect("a program");
            let exe = root.join(bundle).to_string_lossy().into_owned();
            assert_eq!(System.takes_only_links(&exe), program == "Arc", "{bundle}");
        }
        assert!(!System.takes_only_links("/nowhere/Arc.app"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_path_that_is_already_a_program_is_run_as_one() {
        let echo = Path::new("/bin/echo");
        assert_eq!(how(echo, &args(&["https://a.test"])), How::Itself);
        assert_eq!(
            spelled(&command_for(echo, &args(&["--x", "https://a.test"]))),
            ["/bin/echo", "--x", "https://a.test"]
        );
    }
}
