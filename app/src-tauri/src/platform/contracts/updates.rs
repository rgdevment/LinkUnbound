use tauri::{AppHandle, Runtime};

pub trait Updates {
    const CHECKS_FOR_A_MOUNT: bool;

    fn translated(&self) -> bool;

    fn installed<R: Runtime>(
        &self,
        app: &AppHandle<R>,
        from_the_window: bool,
    ) -> Result<(), String>;
}
