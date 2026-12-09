use tauri::{AppHandle, Runtime};

pub trait Updates {
    const CHECKS_FOR_A_MOUNT: bool;

    /// Whether this system takes its releases from tabear's own feed.
    const OFFERS_RELEASES: bool = true;

    const UNATTENDED: bool = true;

    fn translated(&self) -> bool;

    fn replaceable(&self) -> bool {
        true
    }

    fn install_verified(
        &self,
        update: &tauri_plugin_updater::Update,
        bytes: &[u8],
    ) -> Result<(), String> {
        update
            .install(bytes)
            .map_err(|why| crate::update::not_installed(&why))
    }

    /// Where a system package manager keeps the copy, the way a cask answers with `Brew`.
    fn kept_by_the_system(&self) -> Option<crate::update::Kept> {
        None
    }

    fn installed<R: Runtime>(
        &self,
        app: &AppHandle<R>,
        from_the_window: bool,
    ) -> Result<(), String>;

    /// An errand leaves the restart to the resident; only the window comes back as itself.
    fn come_back<R: Runtime>(
        &self,
        app: &AppHandle<R>,
        from_the_window: bool,
    ) -> Result<(), String> {
        if from_the_window {
            let handle = app.clone();
            app.run_on_main_thread(move || handle.restart())
                .map_err(|why| crate::update_failed(&why))?;
        }
        Ok(())
    }
}
