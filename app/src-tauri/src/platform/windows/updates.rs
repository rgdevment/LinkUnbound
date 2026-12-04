use crate::platform::Updates;
use linkunbound_platform::System;
use tauri::{AppHandle, Runtime};

impl Updates for System {
    const CHECKS_FOR_A_MOUNT: bool = false;

    fn translated(&self) -> bool {
        false
    }

    /// The plugin ends this process to run the installer, so nothing is left to bring back.
    fn installed<R: Runtime>(
        &self,
        _app: &AppHandle<R>,
        _from_the_window: bool,
    ) -> Result<(), String> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::platform::fake::{self, WindowsLike};
    use crate::platform::{Current, Updates};

    #[test]
    fn windows_answers_its_updates_like_its_double() {
        fake::updates_like_its_double::<WindowsLike, _>(&Current);
        assert!(!Current.translated());
    }
}
