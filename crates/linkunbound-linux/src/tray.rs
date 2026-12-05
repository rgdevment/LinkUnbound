//! The tray, and the host that draws it. Until `ksni` takes over, the resident draws it with
//! `tray-icon`, whose menu is GTK: GTK has to be started on the resident's thread and its events
//! pumped there, or `muda` panics on the first menu item.

use std::sync::OnceLock;
use std::thread::{self, ThreadId};

/// The thread GTK runs on, or why it did not start: GTK starts once per process.
static STARTED: OnceLock<Result<ThreadId, String>> = OnceLock::new();

/// Starts GTK on this thread the first time; later calls from it answer the same. A call from any
/// other thread is refused rather than left to GTK, which panics on a second thread.
pub fn start_gtk() -> Result<(), String> {
    let here = thread::current().id();
    match STARTED.get_or_init(|| gtk::init().map(|()| here).map_err(|e| e.to_string())) {
        Ok(owner) if *owner == here => Ok(()),
        Ok(_) => Err("GTK runs on another thread".to_owned()),
        Err(why) => Err(why.clone()),
    }
}

/// Hands GTK what is waiting for it, so the tray's menu and clicks arrive. Only on GTK's thread.
pub fn pump_gtk() {
    if matches!(STARTED.get(), Some(Ok(owner)) if *owner == thread::current().id()) {
        while gtk::events_pending() {
            gtk::main_iteration_do(false);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One test only starts GTK: the test threads would otherwise race for it.
    #[test]
    fn gtk_starts_once_on_one_thread_and_refuses_the_others() {
        pump_gtk();
        let first = start_gtk();
        assert_eq!(start_gtk(), first, "the same thread hears the same answer");
        pump_gtk();
        let elsewhere = thread::spawn(|| {
            pump_gtk();
            start_gtk()
        })
        .join()
        .expect("no panic on another thread");
        assert!(elsewhere.is_err());
        if first.is_err() {
            assert_eq!(
                elsewhere, first,
                "a GTK that failed fails the same everywhere"
            );
        }
    }
}
