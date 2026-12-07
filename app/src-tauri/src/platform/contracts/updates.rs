use tauri::{AppHandle, Runtime};

pub trait Updates {
    const CHECKS_FOR_A_MOUNT: bool;

    /// Whether this system takes its releases from tabear's own feed.
    const OFFERS_RELEASES: bool = true;

    fn translated(&self) -> bool;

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
