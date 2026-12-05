use crate::platform::Updates;
use linkunbound_platform::System;
use tauri::{AppHandle, Runtime};

impl Updates for System {
    const CHECKS_FOR_A_MOUNT: bool = true;

    fn translated(&self) -> bool {
        linkunbound_mac::translated()
    }

    /// The resident still runs from the bundle just replaced, whoever asked for the install.
    fn installed<R: Runtime>(
        &self,
        app: &AppHandle<R>,
        from_the_window: bool,
    ) -> Result<(), String> {
        relaunch_resident();
        self.come_back(app, from_the_window)
    }
}

fn relaunch_resident() {
    let Ok(here) = std::env::current_exe() else {
        return;
    };
    let resident = linkunbound_core::link_handler(&here);
    let _ = linkunbound_mac::retire(linkunbound_core::RESIDENT);
    let _ = linkunbound_core::spawn_and_forget(
        std::process::Command::new(resident).arg(linkunbound_core::HUSHED),
    );
}

#[cfg(test)]
mod tests {
    use crate::platform::fake::{self, MacLike};
    use crate::platform::{Current, Updates};

    #[test]
    fn macos_answers_its_updates_like_its_double() {
        fake::updates_like_its_double::<MacLike, Current>();
    }

    #[test]
    fn macos_says_whether_it_runs_translated_as_the_machine_does() {
        assert_eq!(Current.translated(), linkunbound_mac::translated());
    }
}
