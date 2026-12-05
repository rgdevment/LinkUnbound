use crate::platform::Updates;
use linkunbound_platform::System;
use tauri::{AppHandle, Runtime};

impl Updates for System {
    const CHECKS_FOR_A_MOUNT: bool = false;

    fn translated(&self) -> bool {
        false
    }

    fn installed<R: Runtime>(
        &self,
        app: &AppHandle<R>,
        from_the_window: bool,
    ) -> Result<(), String> {
        self.come_back(app, from_the_window)
    }
}
