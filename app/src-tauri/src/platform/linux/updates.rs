use crate::platform::Updates;
use linkunbound_platform::System;
use std::os::unix::fs::DirBuilderExt;
use std::path::PathBuf;
use std::process::{Command, ExitStatus, Stdio};
use tauri::utils::config::BundleType;
use tauri::{AppHandle, Runtime};

/// GNOME's agent answers a dismissed dialog with 126; KDE's with 127, which also means no agent.
const DISMISSED: i32 = 126;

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
        let (tool, how, extension) =
            package_tool(tauri::utils::platform::bundle_type()).ok_or("updateNotHere")?;
        let dir = private_dir().map_err(|why| crate::update::not_installed(&why))?;
        let package = dir.join(format!("tabear.{extension}"));
        let ran = std::fs::write(&package, bytes).and_then(|()| {
            Command::new("pkexec")
                .arg(tool)
                .args(how)
                .arg(&package)
                .stdin(Stdio::null())
                .status()
        });
        let _ = std::fs::remove_dir_all(&dir);
        answered(ran)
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

type Tool = (&'static str, &'static [&'static str], &'static str);

/// rpm 6 refuses a package without a GPG signature it knows; minisign already checked these bytes.
fn package_tool(bundle: Option<BundleType>) -> Option<Tool> {
    match bundle {
        Some(BundleType::Deb) => Some(("dpkg", &["-i"], "deb")),
        Some(BundleType::Rpm) => Some(("rpm", &["-U", "--nosignature"], "rpm")),
        _ => None,
    }
}

fn private_dir() -> std::io::Result<PathBuf> {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_nanos());
    let dir = std::env::temp_dir().join(format!("tabear-update-{}-{stamp}", std::process::id()));
    std::fs::DirBuilder::new().mode(0o700).create(&dir)?;
    Ok(dir)
}

fn answered(ran: std::io::Result<ExitStatus>) -> Result<(), String> {
    match ran {
        Ok(status) if status.success() => Ok(()),
        Ok(status) if status.code() == Some(DISMISSED) => Err("updateStopped".to_owned()),
        Ok(status) => Err(crate::update::not_installed(&status)),
        Err(why) => Err(crate::update::not_installed(&why)),
    }
}

/// The feed carries a .deb and an .rpm for Linux and nothing a build of another kind could take.
fn installed_from_a_package(bundle: Option<BundleType>) -> bool {
    matches!(bundle, Some(BundleType::Deb | BundleType::Rpm))
}

#[cfg(test)]
mod tests {
    use super::{answered, installed_from_a_package, package_tool};
    use crate::platform::fake::{self, OtherLike};
    use crate::platform::{Current, Updates};
    use std::os::unix::process::ExitStatusExt;
    use std::process::ExitStatus;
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
    fn each_package_is_handed_to_its_own_tool() {
        assert_eq!(
            package_tool(Some(BundleType::Deb)),
            Some(("dpkg", &["-i"][..], "deb"))
        );
        assert_eq!(
            package_tool(Some(BundleType::Rpm)),
            Some(("rpm", &["-U", "--nosignature"][..], "rpm"))
        );
        assert_eq!(package_tool(Some(BundleType::AppImage)), None);
        assert_eq!(package_tool(None), None);
    }

    fn exited(code: i32) -> std::io::Result<ExitStatus> {
        Ok(ExitStatus::from_raw(code << 8))
    }

    #[test]
    fn a_dismissed_password_stops_the_update_and_anything_else_says_it_did_not_install() {
        assert_eq!(answered(exited(0)), Ok(()));
        assert_eq!(answered(exited(126)), Err("updateStopped".to_owned()));
        for code in [1, 127] {
            assert!(
                answered(exited(code)).is_err_and(|why| why.starts_with("updateNotInstalled:")),
                "{code}"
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
