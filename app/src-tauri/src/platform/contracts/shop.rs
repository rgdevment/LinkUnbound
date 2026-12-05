use crate::shop::{self, Shelf, Trouble};
use std::time::Duration;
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

    /// Where the bar stands while a store installs: one reading for any store that reports it.
    fn step(&self, far: f64) -> (&'static str, u64) {
        shop::step(far)
    }

    /// What a store that never answered is told as, in the person's language.
    fn never_came_back(&self, words: &linkunbound_core::Strings, left_to_it: Duration) -> String {
        shop::never_came_back(words, left_to_it)
    }
}
