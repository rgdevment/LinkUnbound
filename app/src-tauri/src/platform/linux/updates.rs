use crate::platform::Updates;
use linkunbound_platform::System;
use std::io::Write as _;
use std::process::{Command, Output, Stdio};
use tauri::utils::config::BundleType;
use tauri::{AppHandle, Runtime};

/// GNOME's agent says the dialog was dismissed; KDE's only that nobody was authorized.
const DISMISSED: i32 = 126;

/// pkexec's own failures, and a program the root step could not find.
const NOT_RUN: i32 = 127;

/// pkexec never translates it, and says something else when no agent could ask.
const NOT_AUTHORIZED: &str = "Error executing command as another user: Not authorized";

impl Updates for System {
    const CHECKS_FOR_A_MOUNT: bool = false;

    const UNATTENDED: bool = false;

    fn translated(&self) -> bool {
        false
    }

    fn replaceable(&self) -> bool {
        installed_from_a_package(tauri::utils::platform::bundle_type())
    }

    /// pkexec alone: the plugin falls back to an English password box and to sudo on a terminal.
    fn install_verified(
        &self,
        _update: &tauri_plugin_updater::Update,
        bytes: &[u8],
    ) -> Result<(), String> {
        let kind = package_kind(tauri::utils::platform::bundle_type()).ok_or("updateNotHere")?;
        answered(handed_to_root(kind, bytes))
    }

    fn installed<R: Runtime>(
        &self,
        app: &AppHandle<R>,
        from_the_window: bool,
    ) -> Result<(), String> {
        renew_the_resident();
        self.come_back(app, from_the_window)
    }
}

/// An upgrade made by hand is caught here too, the next time settings opens.
pub fn renew_the_resident() {
    if let Ok(here) = tauri::utils::platform::current_exe() {
        let _ = linkunbound_linux::resident::renew(&linkunbound_core::link_handler(&here));
    }
}

/// Run as root. The package comes on the standard input, so no file the person's other programs
/// can write ever reaches root, and root installs its own copy once it is the one verified.
/// rpm 6 refuses a package without a GPG signature it knows; minisign already checked these bytes.
const INSTALL_AS_ROOT: &str = r#"set -eu
case "$1" in deb | rpm) ;; *) exit 2 ;; esac
umask 077
kept=$(mktemp -d)
trap 'rm -rf "$kept"' EXIT
package="$kept/tabear.$1"
head -c "$2" > "$package"
[ "$(wc -c < "$package" | tr -d ' ')" = "$2" ]
[ "$(sha256sum < "$package" | cut -d ' ' -f 1)" = "$3" ]
umask 022
case "$1" in
  deb) /usr/bin/dpkg -i "$package" ;;
  rpm) /usr/bin/rpm -U --nosignature "$package" ;;
esac
"#;

fn package_kind(bundle: Option<BundleType>) -> Option<&'static str> {
    match bundle {
        Some(BundleType::Deb) => Some("deb"),
        Some(BundleType::Rpm) => Some("rpm"),
        _ => None,
    }
}

/// Every program by its full path: pkexec looks a bare name up in the caller's own PATH.
fn elevated(kind: &str, bytes: &[u8]) -> Command {
    let mut command = Command::new("/usr/bin/pkexec");
    command
        .args(["/bin/sh", "-c", INSTALL_AS_ROOT, "tabear-update", kind])
        .arg(bytes.len().to_string())
        .arg(print_of(bytes));
    command
}

fn print_of(bytes: &[u8]) -> String {
    ring::digest::digest(&ring::digest::SHA256, bytes)
        .as_ref()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// A dismissed password closes the other end before a byte is read: the status says so, not the write.
fn handed_to_root(kind: &str, bytes: &[u8]) -> std::io::Result<Output> {
    let mut root = elevated(kind, bytes)
        .stdin(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    if let Some(mut package) = root.stdin.take() {
        let _ = package.write_all(bytes);
    }
    let ran = root.wait_with_output()?;
    let _ = std::io::stderr().write_all(&ran.stderr);
    Ok(ran)
}

fn answered(ran: std::io::Result<Output>) -> Result<(), String> {
    match ran {
        Ok(ran) if ran.status.success() => Ok(()),
        Ok(ran) if dismissed(&ran) => Err("updateStopped".to_owned()),
        Ok(ran) => Err(crate::update::not_installed(&ran.status)),
        Err(why) => Err(crate::update::not_installed(&why)),
    }
}

fn dismissed(ran: &Output) -> bool {
    match ran.status.code() {
        Some(DISMISSED) => true,
        Some(NOT_RUN) => String::from_utf8_lossy(&ran.stderr)
            .lines()
            .any(|line| line == NOT_AUTHORIZED),
        _ => false,
    }
}

/// The feed carries a .deb and an .rpm for Linux and nothing a build of another kind could take.
fn installed_from_a_package(bundle: Option<BundleType>) -> bool {
    matches!(bundle, Some(BundleType::Deb | BundleType::Rpm))
}

#[cfg(test)]
mod tests {
    use super::{
        INSTALL_AS_ROOT, answered, elevated, installed_from_a_package, package_kind, print_of,
    };
    use crate::platform::fake::{self, OtherLike};
    use crate::platform::{Current, Updates};
    use std::os::unix::process::ExitStatusExt;
    use std::process::{ExitStatus, Output};
    use tauri::utils::config::BundleType;

    #[test]
    fn linux_answers_its_updates_like_its_double() {
        fake::updates_like_its_double::<OtherLike, Current>();
        assert!(!Current.translated());
        const {
            assert!(<Current as Updates>::OFFERS_RELEASES);
            assert!(!<Current as Updates>::UNATTENDED);
        };
        assert_eq!(Current.kept_by_the_system(), None);
    }

    #[test]
    fn only_a_copy_installed_from_the_deb_or_the_rpm_replaces_itself() {
        assert!(installed_from_a_package(Some(BundleType::Deb)));
        assert!(installed_from_a_package(Some(BundleType::Rpm)));
        assert!(!installed_from_a_package(Some(BundleType::AppImage)));
        assert!(!installed_from_a_package(None));
    }

    #[test]
    fn each_package_is_installed_as_its_own_kind() {
        assert_eq!(package_kind(Some(BundleType::Deb)), Some("deb"));
        assert_eq!(package_kind(Some(BundleType::Rpm)), Some("rpm"));
        assert_eq!(package_kind(Some(BundleType::AppImage)), None);
        assert_eq!(package_kind(None), None);
    }

    /// Root is given the length and the print of the verified bytes, never a path to them.
    #[test]
    fn root_is_told_what_to_expect_and_handed_no_file() {
        let asked = elevated("deb", b"abc");
        assert_eq!(asked.get_program(), "/usr/bin/pkexec");
        let args: Vec<_> = asked
            .get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            args,
            [
                "/bin/sh",
                "-c",
                INSTALL_AS_ROOT,
                "tabear-update",
                "deb",
                "3",
                "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
            ]
        );
        let temp = std::env::temp_dir();
        assert!(
            args.iter()
                .all(|a| !a.starts_with(&*temp.to_string_lossy()))
        );
        for program in ["/usr/bin/dpkg -i", "/usr/bin/rpm -U --nosignature"] {
            assert!(INSTALL_AS_ROOT.contains(program), "{program}");
        }
    }

    /// The root step as written, with the install swapped for the print of what it would install.
    fn root_step(kind: &str, said: &[u8], sent: &[u8]) -> (Option<i32>, String) {
        use std::io::Write as _;
        let step = INSTALL_AS_ROOT
            .replace("/usr/bin/dpkg -i", "sha256sum")
            .replace("/usr/bin/rpm -U --nosignature", "sha256sum");
        let told = elevated(kind, said);
        let args: Vec<_> = told.get_args().skip(3).collect();
        let mut sh = std::process::Command::new("/bin/sh")
            .args(["-c", &step])
            .args(args)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::null())
            .spawn()
            .expect("sh starts");
        let _ = sh.stdin.take().expect("piped").write_all(sent);
        let out = sh.wait_with_output().expect("sh ends");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).into_owned(),
        )
    }

    #[test]
    fn root_installs_the_bytes_it_was_told_of_and_nothing_after_them() {
        let told = print_of(b"the package");
        for (kind, sent) in [
            ("deb", &b"the package"[..]),
            ("rpm", b"the package"),
            ("deb", b"the package and more"),
        ] {
            let (code, said) = root_step(kind, b"the package", sent);
            assert_eq!(code, Some(0), "{kind} {sent:?}");
            assert!(said.starts_with(&format!("{told}  /")), "{said}");
            assert!(
                said.trim_end().ends_with(&format!("/tabear.{kind}")),
                "{said}"
            );
        }
    }

    #[test]
    fn root_installs_nothing_but_the_bytes_it_was_told_of() {
        for sent in [&b"the packagf"[..], b"the pack", b""] {
            let (code, said) = root_step("deb", b"the package", sent);
            assert_ne!(code, Some(0), "{sent:?}");
            assert_eq!(said, "", "{sent:?}");
        }
        let (code, said) = root_step("appimage", b"x", b"x");
        assert_eq!((code, said.as_str()), (Some(2), ""));
    }

    fn exited(code: i32, said: &str) -> std::io::Result<Output> {
        Ok(Output {
            status: ExitStatus::from_raw(code << 8),
            stdout: Vec::new(),
            stderr: said.as_bytes().to_vec(),
        })
    }

    #[test]
    fn a_dismissed_password_stops_the_update_on_gnome_and_on_kde() {
        assert_eq!(answered(exited(0, "")), Ok(()));
        for (code, said) in [
            (
                126,
                "Error executing command as another user: Request dismissed\n",
            ),
            (
                127,
                "Error executing command as another user: Not authorized\n\nThis incident has been reported.\n",
            ),
        ] {
            assert_eq!(
                answered(exited(code, said)),
                Err("updateStopped".to_owned()),
                "{code} {said}"
            );
        }
    }

    #[test]
    fn a_password_nobody_could_ask_for_and_a_failed_install_say_it_did_not_install() {
        for (code, said) in [
            (
                127,
                "Error executing command as another user: No authentication agent found.\n",
            ),
            (
                127,
                "Error creating textual authentication agent: Error opening current controlling terminal for the process (`/dev/tty'): No such device or address\n",
            ),
            (127, "tabear-update: 14: /usr/bin/dpkg: not found\n"),
            (127, ""),
            (
                1,
                "error: Failed dependencies: Error executing command as another user: Not authorized\n",
            ),
        ] {
            assert!(
                answered(exited(code, said))
                    .is_err_and(|why| why.starts_with("updateNotInstalled:")),
                "{code} {said}"
            );
        }
        let missing = std::io::Error::new(std::io::ErrorKind::NotFound, "pkexec");
        assert!(answered(Err(missing)).is_err_and(|why| why.starts_with("updateNotInstalled:")));
    }

    #[test]
    fn a_build_that_no_package_marked_does_not_replace_itself() {
        assert_eq!(
            Current.replaceable(),
            installed_from_a_package(tauri::utils::platform::bundle_type())
        );
        assert!(!Current.replaceable(), "cargo marks no bundle");
    }
}
