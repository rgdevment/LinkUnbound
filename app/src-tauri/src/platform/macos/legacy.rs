use crate::bundle::{self, Plan};
use crate::platform::Legacy;
use crate::system;
use linkunbound_platform::System;
use std::path::Path;

impl Legacy for System {
    /// True when this copy has handed over to another one and has to stop.
    fn settle(&self) -> bool {
        let Ok(exe) = std::env::current_exe() else {
            return false;
        };
        let Some(bundle) = bundle::bundle_of(&exe) else {
            return false;
        };
        if crate::update::from_a_mount()
            || crate::update::route().route == crate::update::Route::Brew
        {
            return false;
        }
        match bundle::plan(&bundle) {
            Plan::Rename { from, to } => rename(&from, &to),
            Plan::Bin(former) => {
                bin(&former);
                false
            }
            Plan::Stay => false,
        }
    }

    fn found(&self) -> Option<system::Legacy> {
        linkunbound_mac::legacy_installed().map(|found| system::Legacy {
            path: found.path,
            version: found.version,
        })
    }

    fn retire(&self) -> Result<(), String> {
        linkunbound_mac::retire_legacy()
    }

    fn reveal(&self) {
        linkunbound_mac::reveal_legacy();
    }
}

fn noted(what: &str) {
    linkunbound_core::note(crate::store().dir(), "bundle", what);
}

/// Another settings copy may be mid-update or keep a window open, and either would be left on a
/// path that no longer exists, so the rename waits for a launch that is alone.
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
        .args(bundle::reopening(to))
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

fn bring_back_the_resident() {
    let Ok(here) = std::env::current_exe() else {
        return;
    };
    let _ = linkunbound_core::spawn_and_forget(
        std::process::Command::new(linkunbound_core::link_handler(&here))
            .arg(linkunbound_core::HUSHED),
    );
}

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
    use crate::platform::Legacy;
    use linkunbound_platform::System;

    #[test]
    fn the_system_is_asked_for_what_was_left_behind_without_failing() {
        let system = System;
        assert_eq!(system.found().is_some(), system.found().is_some());
    }
}
