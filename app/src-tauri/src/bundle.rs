//! After an update the bundle on disk is still `LinkUnbound.app`, because the updater replaces it
//! in place. The name a person sees in Finder and the Dock is the bundle's, so it is renamed.
//! The bundle id does not change, so the default browser, the permissions and the login item
//! stay with the app.

use std::path::{Path, PathBuf};

use crate::update::{Kept, Route};

const FORMER: &str = "LinkUnbound.app";
const NAMED: &str = "tabear.app";
/// The exact tag, so the id the 1.x line used (`com.rgdevment.linkunbound`) is not taken for it:
/// that copy is the person's to retire, and asks first.
const OURS: &str = "<string>dev.rgdevment.linkunbound</string>";

#[derive(Debug, PartialEq, Eq)]
pub enum Plan {
    Rename { from: PathBuf, to: PathBuf },
    Bin(PathBuf),
    Stay,
}

pub fn bundle_of(exe: &Path) -> Option<PathBuf> {
    let bundle = exe.parent()?.parent()?.parent()?;
    let named = bundle.extension().is_some_and(|one| one == "app");
    named.then(|| bundle.to_path_buf())
}

pub fn plan(bundle: &Path) -> Plan {
    let name = bundle.file_name().and_then(|one| one.to_str());
    if name == Some(FORMER) {
        let to = bundle.with_file_name(NAMED);
        if to.exists() {
            return Plan::Stay;
        }
        return Plan::Rename {
            from: bundle.to_path_buf(),
            to,
        };
    }
    if name == Some(NAMED) {
        let former = bundle.with_file_name(FORMER);
        if ours(&former) {
            return Plan::Bin(former);
        }
    }
    Plan::Stay
}

/// Homebrew keeps the path it installed, so its copy keeps the old name until reinstalled.
pub fn reinstall(bundle: &Path, kept: Kept) -> Option<&'static str> {
    if kept.route != Route::Brew {
        return None;
    }
    if bundle.file_name().and_then(|one| one.to_str()) != Some(FORMER) {
        return None;
    }
    match kept.package? {
        "tabear" | "linkunbound" => Some("tabear"),
        "tabear-beta" | "linkunbound-beta" => Some("tabear-beta"),
        _ => None,
    }
}

#[tauri::command]
pub fn bundle_reinstall() -> Option<&'static str> {
    let exe = std::env::current_exe().ok()?;
    reinstall(&bundle_of(&exe)?, crate::update::route())
}

fn ours(bundle: &Path) -> bool {
    std::fs::read_to_string(bundle.join("Contents").join("Info.plist"))
        .is_ok_and(|plist| plist.contains(OURS))
}

/// Waits a second so this copy has let go of its single-instance lock before the renamed one
/// starts, and passes the new path as an argument rather than inside the script.
pub fn reopening(named: &Path) -> Vec<String> {
    vec![
        "-c".to_owned(),
        "sleep 1; exec /usr/bin/open \"$0\"".to_owned(),
        named.display().to_string(),
    ]
}

/// True when this copy has handed over to another one and has to stop.
#[cfg(target_os = "macos")]
pub fn settle() -> bool {
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    let Some(bundle) = bundle_of(&exe) else {
        return false;
    };
    if crate::update::from_a_mount() || crate::update::route().route == crate::update::Route::Brew {
        return false;
    }
    match plan(&bundle) {
        Plan::Rename { from, to } => rename(&from, &to),
        Plan::Bin(former) => {
            bin(&former);
            false
        }
        Plan::Stay => false,
    }
}

#[cfg(target_os = "macos")]
fn noted(what: &str) {
    linkunbound_core::note(crate::store().dir(), "bundle", what);
}

/// Another settings copy may be mid-update or keep a window open, and either would be left on a
/// path that no longer exists, so the rename waits for a launch that is alone.
#[cfg(target_os = "macos")]
fn rename(from: &Path, to: &Path) -> bool {
    if linkunbound_mac::others_running(linkunbound_core::SETTINGS) {
        return false;
    }
    if let Err(why) = std::fs::rename(from, to) {
        noted(&format!("the app could not take the name tabear: {why}"));
        return false;
    }
    // The resident still runs from the old path; the new name brings it back.
    linkunbound_mac::retire(linkunbound_core::RESIDENT);
    let reopened = std::process::Command::new("/bin/sh")
        .args(reopening(to))
        .spawn()
        .is_ok();
    if reopened {
        noted(&format!("the app now lives at {}", to.display()));
        return true;
    }
    if let Err(why) = std::fs::rename(to, from) {
        noted(&format!("the app could not go back to its old name: {why}"));
    }
    bring_back_the_resident();
    false
}

#[cfg(target_os = "macos")]
fn bring_back_the_resident() {
    let Ok(here) = std::env::current_exe() else {
        return;
    };
    let _ = linkunbound_core::spawn_and_forget(
        std::process::Command::new(linkunbound_core::link_handler(&here))
            .arg(linkunbound_core::HUSHED),
    );
}

#[cfg(target_os = "macos")]
fn bin(former: &Path) {
    if linkunbound_mac::running_from(former) {
        return;
    }
    match linkunbound_mac::trash(former) {
        Ok(()) => noted(&format!("{} went to the Trash", former.display())),
        Err(why) => noted(&format!("{} stayed: {why}", former.display())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("linkunbound-bundle-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("scratch");
        dir
    }

    fn app(at: &Path, id: &str) -> PathBuf {
        std::fs::create_dir_all(at.join("Contents").join("MacOS")).expect("bundle");
        std::fs::write(
            at.join("Contents").join("Info.plist"),
            format!("<key>CFBundleIdentifier</key>\n<string>{id}</string>"),
        )
        .expect("plist");
        at.to_path_buf()
    }

    #[test]
    fn the_bundle_is_three_folders_above_the_program() {
        let exe = Path::new("/Applications/LinkUnbound.app/Contents/MacOS/linkunbound-settings");
        assert_eq!(
            bundle_of(exe),
            Some(PathBuf::from("/Applications/LinkUnbound.app"))
        );
        assert_eq!(
            bundle_of(Path::new("/usr/local/bin/linkunbound-settings")),
            None
        );
    }

    #[test]
    fn a_copy_updated_in_place_is_meant_to_take_the_new_name() {
        let dir = scratch("rename");
        let old = app(&dir.join("LinkUnbound.app"), "dev.rgdevment.linkunbound");
        assert_eq!(
            plan(&old),
            Plan::Rename {
                from: old.clone(),
                to: dir.join("tabear.app")
            }
        );
    }

    #[test]
    fn the_old_name_stays_put_when_the_new_one_is_already_there() {
        let dir = scratch("stay");
        let old = app(&dir.join("LinkUnbound.app"), "dev.rgdevment.linkunbound");
        app(&dir.join("tabear.app"), "dev.rgdevment.linkunbound");
        assert_eq!(plan(&old), Plan::Stay);
    }

    #[test]
    fn the_new_copy_means_to_bin_the_old_one() {
        let dir = scratch("bin");
        let old = app(&dir.join("LinkUnbound.app"), "dev.rgdevment.linkunbound");
        let new = app(&dir.join("tabear.app"), "dev.rgdevment.linkunbound");
        assert_eq!(plan(&new), Plan::Bin(old));
    }

    #[test]
    fn an_app_of_someone_else_under_the_old_name_is_left_alone() {
        let dir = scratch("theirs");
        app(&dir.join("LinkUnbound.app"), "com.example.linkunbound");
        let new = app(&dir.join("tabear.app"), "dev.rgdevment.linkunbound");
        assert_eq!(plan(&new), Plan::Stay);
    }

    #[test]
    fn the_copy_of_the_1x_line_is_not_binned_without_asking() {
        let dir = scratch("legacy");
        app(&dir.join("LinkUnbound.app"), "com.rgdevment.linkunbound");
        let new = app(&dir.join("tabear.app"), "dev.rgdevment.linkunbound");
        assert_eq!(plan(&new), Plan::Stay);
    }

    #[test]
    fn the_new_name_alone_has_nothing_to_settle() {
        let dir = scratch("alone");
        let new = app(&dir.join("tabear.app"), "dev.rgdevment.linkunbound");
        assert_eq!(plan(&new), Plan::Stay);
    }

    #[test]
    fn any_other_name_is_left_alone() {
        let dir = scratch("other");
        let other = app(&dir.join("Browser Picker.app"), "dev.rgdevment.linkunbound");
        assert_eq!(plan(&other), Plan::Stay);
    }

    #[test]
    fn the_new_name_is_passed_to_the_shell_as_an_argument_and_not_spliced_into_it() {
        let named = Path::new("/Applications/it's here/tabear.app");
        let command = reopening(named);
        assert_eq!(command[2], named.display().to_string());
        assert!(!command[1].contains("tabear"));
    }

    fn kept(route: Route, package: Option<&'static str>) -> Kept {
        Kept { route, package }
    }

    #[test]
    fn a_brew_copy_under_the_old_name_is_told_the_cask_to_reinstall_for_each_of_the_four_casks() {
        let old = Path::new("/Applications/LinkUnbound.app");
        for (package, cask) in [
            ("tabear", "tabear"),
            ("linkunbound", "tabear"),
            ("tabear-beta", "tabear-beta"),
            ("linkunbound-beta", "tabear-beta"),
        ] {
            assert_eq!(reinstall(old, kept(Route::Brew, Some(package))), Some(cask));
        }
    }

    #[test]
    fn a_brew_copy_already_named_tabear_has_nothing_to_reinstall() {
        let named = Path::new("/Applications/tabear.app");
        assert_eq!(reinstall(named, kept(Route::Brew, Some("tabear"))), None);
    }

    #[test]
    fn a_download_or_store_copy_under_the_old_name_is_not_sent_to_brew() {
        let old = Path::new("/Applications/LinkUnbound.app");
        assert_eq!(reinstall(old, kept(Route::Download, None)), None);
        assert_eq!(reinstall(old, kept(Route::Store, None)), None);
        assert_eq!(reinstall(old, kept(Route::Download, Some("tabear"))), None);
    }

    #[test]
    fn a_brew_copy_with_no_known_cask_is_not_told_one() {
        let old = Path::new("/Applications/LinkUnbound.app");
        assert_eq!(reinstall(old, kept(Route::Brew, None)), None);
        assert_eq!(reinstall(old, kept(Route::Brew, Some("other"))), None);
    }
}
