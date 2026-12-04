use crate::shop::{Shelf, Trouble};
use tauri::AppHandle;

/// What a system with no store selling this build answers is what the defaults say.
pub trait Shop {
    fn settled(&self) -> Option<Shelf> {
        None
    }

    fn sold_here(&self) -> bool {
        false
    }

    fn owner(&self, _app: &AppHandle) -> Option<isize> {
        None
    }

    fn asked(&self, _window: isize, _waits: bool) -> Shelf {
        Shelf::Silent
    }

    fn take(
        &self,
        _window: isize,
        _told: impl FnMut(&'static str, u64) + Send + 'static,
    ) -> Result<(), Trouble> {
        Err(Trouble::Gone)
    }
}
