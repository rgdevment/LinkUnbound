use std::time::{Duration, Instant};

use linkunbound_core::capture::{PICKER_SLOW_AFTER, SLOW_PICKER, catch_panics, slow};
use linkunbound_core::journal::{Role, adopt_the_old_log, keep};
use linkunbound_core::runs::{run_ended, run_started};
use linkunbound_shell::platform::{Arrival, Current};

use crate::folders::{data_dir, store};

pub fn begin() {
    keep(data_dir, Role::Resident);
    catch_panics(|| Current.image_base());
    linkunbound_core::capture::listen_to_libraries();
}

/// Only the copy that stays as the resident: one that hands its link over has no run of its own.
pub fn settled() {
    Current.settles_in();
    Current.comes_back_after_updates();
    adopt_the_old_log(store().dir());
    run_started(store().dir(), linkunbound_shell::HERE);
    Current.on_session_end(goodbye);
}

/// The shortcut is let go of before this, so all that is left is to say the run ended well.
pub fn left() {
    goodbye();
}

fn goodbye() {
    run_ended(store().dir());
}

pub fn picker(present: impl FnOnce() -> bool) -> bool {
    timed(SLOW_PICKER, PICKER_SLOW_AFTER, present)
}

fn timed<T>(what: &'static str, after: Duration, run: impl FnOnce() -> T) -> T {
    let began = Instant::now();
    let done = run();
    slow(what, began.elapsed(), after);
    done
}
