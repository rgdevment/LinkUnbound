use crate::platform::Updates;
use linkunbound_platform::System;
use tauri::{AppHandle, Runtime};

impl Updates for System {
    const CHECKS_FOR_A_MOUNT: bool = false;

    // The package manager updates it, and the feed carries no Linux package.
    const OFFERS_RELEASES: bool = false;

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

#[cfg(test)]
mod tests {
    use crate::platform::fake::{self, OtherLike};
    use crate::platform::{Current, Updates};

    #[test]
    fn linux_answers_its_updates_like_its_double() {
        fake::updates_like_its_double::<OtherLike, Current>();
        assert!(!Current.translated());
        const { assert!(!<Current as Updates>::OFFERS_RELEASES) };
    }
}
