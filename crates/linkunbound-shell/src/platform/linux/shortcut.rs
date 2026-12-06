use std::cell::RefCell;

use linkunbound_core::{Language, Store, data_dir};
use linkunbound_linux::session::{self, Session};
use linkunbound_linux::shortcut::{Keeper, xdg_trigger};

use crate::platform::{Claim, Current, Shortcut};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Route {
    Grab,
    Portal,
    Nowhere,
}

/// Never `XGrabKey` past a Wayland compositor, even with X11 forced over it.
fn route_on(session: Session) -> Route {
    if session.x11_only_features() {
        Route::Grab
    } else if session.wayland_underneath {
        Route::Portal
    } else {
        Route::Nowhere
    }
}

fn route() -> Route {
    route_on(session::current())
}

thread_local! {
    static KEEPER: RefCell<Option<Keeper>> = const { RefCell::new(None) };
}

fn description() -> String {
    let prefs = Store::at(data_dir()).prefs();
    Language::chosen(&prefs.locale)
        .strings()
        .shortcut_description
        .to_owned()
}

fn release() {
    KEEPER.with_borrow_mut(|keeper| {
        if let Some(keeper) = keeper {
            keeper.release();
        }
    });
}

fn through_the_portal(wanted: Option<&str>, asked: bool) -> Claim {
    let Some(spelled) = wanted else {
        release();
        return Claim::Off;
    };
    let Some(trigger) = xdg_trigger(spelled) else {
        release();
        return Claim::Taken;
    };
    KEEPER.with_borrow_mut(|keeper| {
        if keeper.is_none() {
            *keeper = Keeper::start();
        }
        keeper.as_mut().map_or(Claim::Unsupported, |keeper| {
            keeper.claim(&trigger, asked, description)
        })
    })
}

impl Shortcut for Current {
    fn claim(&self, wanted: Option<&str>, asked: bool) -> Claim {
        match route() {
            Route::Grab => crate::hotkey::claim(wanted),
            Route::Portal => through_the_portal(wanted, asked),
            Route::Nowhere => wanted.map_or(Claim::Off, |_| Claim::Unsupported),
        }
    }

    fn settled(&self) -> Option<Claim> {
        match route() {
            Route::Portal => KEEPER.with_borrow_mut(|keeper| keeper.as_mut()?.settled()),
            Route::Grab | Route::Nowhere => None,
        }
    }

    fn pressed(&self) -> bool {
        match route() {
            Route::Grab => crate::hotkey::pressed(),
            Route::Portal => {
                KEEPER.with_borrow(|keeper| keeper.as_ref().is_some_and(Keeper::pressed))
            }
            Route::Nowhere => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use linkunbound_linux::session::Backend;

    fn session(backend: Backend, wayland_underneath: bool) -> Session {
        Session {
            backend,
            wayland_underneath,
            forced: false,
        }
    }

    #[test]
    fn a_real_x11_session_grabs_the_key() {
        assert_eq!(route_on(session(Backend::X11, false)), Route::Grab);
    }

    #[test]
    fn a_wayland_session_goes_through_the_portal() {
        assert_eq!(route_on(session(Backend::Wayland, true)), Route::Portal);
    }

    #[test]
    fn x11_forced_over_wayland_still_goes_through_the_portal() {
        let mut forced = session(Backend::X11, true);
        forced.forced = true;
        assert_eq!(route_on(forced), Route::Portal);
    }

    #[test]
    fn no_display_server_and_no_wayland_goes_nowhere() {
        assert_eq!(route_on(session(Backend::None, false)), Route::Nowhere);
    }
}
