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

trait Holder {
    fn claim(&mut self, trigger: &str, asked: bool, description: fn() -> String) -> Claim;
    fn release(&mut self);
    fn settled(&mut self) -> Option<Claim>;
    fn pressed(&self) -> bool;
}

impl Holder for Keeper {
    fn claim(&mut self, trigger: &str, asked: bool, description: fn() -> String) -> Claim {
        Self::claim(self, trigger, asked, description)
    }

    fn release(&mut self) {
        Self::release(self);
    }

    fn settled(&mut self) -> Option<Claim> {
        Self::settled(self)
    }

    fn pressed(&self) -> bool {
        Self::pressed(self)
    }
}

fn claim_on<H: Holder>(
    route: Route,
    holder: &mut Option<H>,
    start: impl FnOnce() -> Option<H>,
    wanted: Option<&str>,
    asked: bool,
) -> Claim {
    match route {
        Route::Grab => crate::hotkey::claim(wanted),
        Route::Nowhere => wanted.map_or(Claim::Off, |_| Claim::Unsupported),
        Route::Portal => through_the_portal(holder, start, wanted, asked),
    }
}

fn through_the_portal<H: Holder>(
    holder: &mut Option<H>,
    start: impl FnOnce() -> Option<H>,
    wanted: Option<&str>,
    asked: bool,
) -> Claim {
    let trigger = wanted.map(xdg_trigger);
    let Some(Some(trigger)) = trigger else {
        if let Some(holder) = holder {
            holder.release();
        }
        return if wanted.is_some() {
            Claim::Taken
        } else {
            Claim::Off
        };
    };
    if holder.is_none() {
        *holder = start();
    }
    holder.as_mut().map_or(Claim::Unsupported, |holder| {
        holder.claim(&trigger, asked, description)
    })
}

fn settled_on<H: Holder>(route: Route, holder: &mut Option<H>) -> Option<Claim> {
    match route {
        Route::Portal => holder.as_mut()?.settled(),
        Route::Grab | Route::Nowhere => None,
    }
}

fn pressed_on<H: Holder>(route: Route, holder: Option<&H>) -> bool {
    match route {
        Route::Grab => crate::hotkey::pressed(),
        Route::Portal => holder.is_some_and(H::pressed),
        Route::Nowhere => false,
    }
}

impl Shortcut for Current {
    fn claim(&self, wanted: Option<&str>, asked: bool) -> Claim {
        KEEPER.with_borrow_mut(|keeper| claim_on(route(), keeper, Keeper::start, wanted, asked))
    }

    fn settled(&self) -> Option<Claim> {
        KEEPER.with_borrow_mut(|keeper| settled_on(route(), keeper))
    }

    fn pressed(&self) -> bool {
        KEEPER.with_borrow(|keeper| pressed_on(route(), keeper.as_ref()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use linkunbound_linux::session::Backend;
    use std::cell::Cell;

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

    struct Fake {
        claims: Vec<(String, bool)>,
        releases: usize,
        answers: Vec<Claim>,
        down: bool,
        reply: Claim,
    }

    impl Fake {
        fn replying(reply: Claim) -> Self {
            Self {
                claims: Vec::new(),
                releases: 0,
                answers: Vec::new(),
                down: false,
                reply,
            }
        }
    }

    impl Holder for Fake {
        fn claim(&mut self, trigger: &str, asked: bool, _description: fn() -> String) -> Claim {
            self.claims.push((trigger.to_owned(), asked));
            self.reply.clone()
        }

        fn release(&mut self) {
            self.releases += 1;
        }

        fn settled(&mut self) -> Option<Claim> {
            if self.answers.is_empty() {
                None
            } else {
                Some(self.answers.remove(0))
            }
        }

        fn pressed(&self) -> bool {
            self.down
        }
    }

    fn held() -> Claim {
        Claim::Held("Ctrl+Shift+L".to_owned())
    }

    #[test]
    fn the_portal_starts_the_holder_once_and_forwards_the_translated_trigger() {
        let starts = Cell::new(0);
        let mut holder: Option<Fake> = None;
        let claim = claim_on(
            Route::Portal,
            &mut holder,
            || {
                starts.set(starts.get() + 1);
                Some(Fake::replying(held()))
            },
            Some("Ctrl+Shift+L"),
            true,
        );
        assert_eq!(claim, held());
        assert_eq!(starts.get(), 1);
        assert_eq!(
            holder.unwrap().claims,
            vec![("CTRL+SHIFT+l".to_owned(), true)]
        );
    }

    #[test]
    fn a_second_portal_claim_reuses_the_running_holder() {
        let starts = Cell::new(0);
        let mut holder: Option<Fake> = None;
        for asked in [false, true] {
            claim_on(
                Route::Portal,
                &mut holder,
                || {
                    starts.set(starts.get() + 1);
                    Some(Fake::replying(held()))
                },
                Some("Ctrl+Shift+L"),
                asked,
            );
        }
        assert_eq!(starts.get(), 1);
        assert_eq!(holder.unwrap().claims.len(), 2);
    }

    #[test]
    fn a_portal_holder_that_cannot_start_is_unsupported() {
        let mut holder: Option<Fake> = None;
        let claim = claim_on(
            Route::Portal,
            &mut holder,
            || None,
            Some("Ctrl+Shift+L"),
            false,
        );
        assert_eq!(claim, Claim::Unsupported);
        assert!(holder.is_none());
    }

    #[test]
    fn asking_for_no_shortcut_through_the_portal_releases_the_holder() {
        let mut holder = Some(Fake::replying(held()));
        let claim = claim_on(Route::Portal, &mut holder, || None, None, false);
        assert_eq!(claim, Claim::Off);
        assert_eq!(holder.unwrap().releases, 1);
    }

    #[test]
    fn asking_for_no_shortcut_through_the_portal_starts_nothing() {
        let starts = Cell::new(0);
        let mut holder: Option<Fake> = None;
        let claim = claim_on(
            Route::Portal,
            &mut holder,
            || {
                starts.set(starts.get() + 1);
                Some(Fake::replying(held()))
            },
            None,
            false,
        );
        assert_eq!(claim, Claim::Off);
        assert_eq!(starts.get(), 0);
        assert!(holder.is_none());
    }

    #[test]
    fn an_untranslatable_spelling_is_taken_and_releases_the_holder() {
        let starts = Cell::new(0);
        let mut holder = Some(Fake::replying(held()));
        let claim = claim_on(
            Route::Portal,
            &mut holder,
            || {
                starts.set(starts.get() + 1);
                None
            },
            Some("Ctrl+Banana"),
            false,
        );
        assert_eq!(claim, Claim::Taken);
        assert_eq!(starts.get(), 0);
        let holder = holder.unwrap();
        assert_eq!(holder.releases, 1);
        assert!(holder.claims.is_empty());
    }

    #[test]
    fn an_untranslatable_spelling_without_a_holder_starts_nothing() {
        let mut holder: Option<Fake> = None;
        let claim = claim_on(
            Route::Portal,
            &mut holder,
            || Some(Fake::replying(held())),
            Some("Ctrl+Banana"),
            false,
        );
        assert_eq!(claim, Claim::Taken);
        assert!(holder.is_none());
    }

    #[test]
    fn nowhere_is_unsupported_for_a_shortcut_and_off_for_none() {
        let mut holder = Some(Fake::replying(held()));
        let wanted = claim_on(Route::Nowhere, &mut holder, || None, Some("Ctrl+L"), false);
        let none = claim_on(Route::Nowhere, &mut holder, || None, None, false);
        assert_eq!(wanted, Claim::Unsupported);
        assert_eq!(none, Claim::Off);
        let holder = holder.unwrap();
        assert_eq!(holder.releases, 0);
        assert!(holder.claims.is_empty());
    }

    #[test]
    fn the_grab_route_with_no_shortcut_is_off() {
        let mut holder: Option<Fake> = None;
        assert_eq!(
            claim_on(Route::Grab, &mut holder, || None, None, false),
            Claim::Off
        );
    }

    #[test]
    fn the_grab_route_has_no_settled_answers_and_nothing_pressed() {
        let mut holder = Some(Fake::replying(held()));
        holder.as_mut().unwrap().answers.push(Claim::Taken);
        holder.as_mut().unwrap().down = true;
        assert_eq!(settled_on(Route::Grab, &mut holder), None);
        assert!(!pressed_on(Route::Grab, None::<&Fake>));
    }

    #[test]
    fn the_portal_settles_the_queued_answers_in_order() {
        let mut holder = Some(Fake::replying(held()));
        holder.as_mut().unwrap().answers = vec![held(), Claim::Refused];
        assert_eq!(settled_on(Route::Portal, &mut holder), Some(held()));
        assert_eq!(settled_on(Route::Portal, &mut holder), Some(Claim::Refused));
        assert_eq!(settled_on(Route::Portal, &mut holder), None);
    }

    #[test]
    fn settling_without_a_holder_or_nowhere_gives_nothing() {
        let mut none: Option<Fake> = None;
        assert_eq!(settled_on(Route::Portal, &mut none), None);
        let mut holder = Some(Fake::replying(held()));
        holder.as_mut().unwrap().answers.push(Claim::Taken);
        assert_eq!(settled_on(Route::Nowhere, &mut holder), None);
    }

    #[test]
    fn the_portal_reports_whether_the_key_is_down() {
        let mut fake = Fake::replying(held());
        assert!(!pressed_on(Route::Portal, Some(&fake)));
        fake.down = true;
        assert!(pressed_on(Route::Portal, Some(&fake)));
        assert!(!pressed_on(Route::Portal, None::<&Fake>));
    }

    #[test]
    fn nowhere_never_reports_a_pressed_key() {
        let mut fake = Fake::replying(held());
        fake.down = true;
        assert!(!pressed_on(Route::Nowhere, Some(&fake)));
    }

    #[test]
    fn the_description_is_not_empty() {
        assert!(!description().is_empty());
    }

    #[test]
    fn the_real_keeper_forwards_through_the_holder_trait() {
        let mut keeper = Keeper::start().unwrap();
        assert_eq!(Holder::settled(&mut keeper), None);
        assert!(!Holder::pressed(&keeper));
        assert_eq!(
            Holder::claim(&mut keeper, "CTRL+l", false, description),
            Claim::NeedsConfirmation
        );
        Holder::release(&mut keeper);
    }
}
