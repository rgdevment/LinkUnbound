use std::cell::RefCell;
use std::path::Path;
use std::thread::LocalKey;

use linkunbound_core::{Language, Store, data_dir};
use linkunbound_linux::session::{self, Session};
use linkunbound_linux::shortcut::{Keeper, shown_trigger, xdg_trigger};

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

/// Only the portal writes it, with the key it approved: a key an X11 grab held was never approved
/// by the desktop. Quitting leaves it, so the next run binds that key again without a dialog.
const PORTAL_HELD: &str = "shortcut-portal-held";

/// An empty mark is one an older build left: the key it approved is the one the resident held.
/// The approval stands for the app, not for one key, so a key changed since still binds unasked.
fn held_before_in(dir: &Path) -> Option<String> {
    let approved = std::fs::read_to_string(dir.join(PORTAL_HELD)).ok()?;
    let approved = approved.trim();
    let approved = if approved.is_empty() {
        Store::at(dir).shortcut_held()?
    } else {
        approved.to_owned()
    };
    Some(shown_trigger(&approved))
}

fn held_before() -> Option<String> {
    held_before_in(&data_dir())
}

fn note_portal_answer_in(dir: &Path, claim: &Claim) {
    match claim {
        Claim::Held(held) => {
            let _ = std::fs::create_dir_all(dir);
            let _ = std::fs::write(dir.join(PORTAL_HELD), held);
        }
        Claim::Refused | Claim::Off | Claim::Taken => {
            let _ = std::fs::remove_file(dir.join(PORTAL_HELD));
        }
        Claim::NeedsConfirmation | Claim::Unsupported | Claim::Lost => {}
    }
}

fn note_portal_answer(route: Route, claim: Option<&Claim>) {
    if let (Route::Portal, Some(claim)) = (route, claim) {
        note_portal_answer_in(&data_dir(), claim);
    }
}

fn description() -> String {
    let prefs = Store::at(data_dir()).prefs();
    Language::chosen(&prefs.locale)
        .strings()
        .shortcut_description
        .to_owned()
}

trait Holder {
    fn claim(
        &mut self,
        trigger: &str,
        asked: bool,
        held_before: Option<&str>,
        description: fn() -> String,
    ) -> Claim;
    fn release(&mut self);
    fn settled(&mut self) -> Option<Claim>;
    fn pressed(&self) -> bool;
}

impl Holder for Keeper {
    fn claim(
        &mut self,
        trigger: &str,
        asked: bool,
        held_before: Option<&str>,
        description: fn() -> String,
    ) -> Claim {
        Self::claim(self, trigger, asked, held_before, description)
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

#[derive(Clone, Copy)]
struct Wanted<'a> {
    spelled: Option<&'a str>,
    asked: bool,
    held_before: fn() -> Option<String>,
}

fn claim_on<H: Holder>(
    route: Route,
    holder: &mut Option<H>,
    start: impl FnOnce() -> Option<H>,
    wanted: &Wanted<'_>,
) -> Claim {
    match route {
        Route::Grab => crate::hotkey::claim(wanted.spelled),
        Route::Nowhere => wanted.spelled.map_or(Claim::Off, |_| Claim::Unsupported),
        Route::Portal => through_the_portal(holder, start, wanted),
    }
}

fn through_the_portal<H: Holder>(
    holder: &mut Option<H>,
    start: impl FnOnce() -> Option<H>,
    wanted: &Wanted<'_>,
) -> Claim {
    let Wanted {
        spelled: wanted,
        asked,
        held_before,
    } = *wanted;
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
        holder.claim(&trigger, asked, held_before().as_deref(), description)
    })
}

fn settled_on<H: Holder>(route: Route, holder: &mut Option<H>) -> Option<Claim> {
    match route {
        Route::Portal => holder.as_mut()?.settled(),
        Route::Grab | Route::Nowhere => None,
    }
}

/// Nothing is noted: the approval the portal keeps is still good on the next run.
fn let_go_on<H: Holder>(route: Route, holder: &mut Option<H>) {
    match route {
        Route::Grab => {
            let _ = crate::hotkey::claim(None);
        }
        Route::Portal => {
            if let Some(holder) = holder {
                holder.release();
            }
        }
        Route::Nowhere => {}
    }
}

/// Its last sender wakes the portal's task through tokio's thread-local, gone before `KEEPER`'s.
fn put_down_in<H: Holder>(slot: &'static LocalKey<RefCell<Option<H>>>) {
    if let Some(mut holder) = slot.take() {
        holder.release();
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
        let wanted = Wanted {
            spelled: wanted,
            asked,
            held_before,
        };
        let route = route();
        let claim =
            KEEPER.with_borrow_mut(|keeper| claim_on(route, keeper, Keeper::start, &wanted));
        note_portal_answer(route, Some(&claim));
        claim
    }

    fn settled(&self) -> Option<Claim> {
        let route = route();
        let claim = KEEPER.with_borrow_mut(|keeper| settled_on(route, keeper));
        note_portal_answer(route, claim.as_ref());
        claim
    }

    fn pressed(&self) -> bool {
        KEEPER.with_borrow(|keeper| pressed_on(route(), keeper.as_ref()))
    }

    fn let_go(&self) {
        let route = route();
        KEEPER.with_borrow_mut(|keeper| let_go_on(route, keeper));
    }

    fn put_down(&self) {
        put_down_in(&KEEPER);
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
        claims: Vec<(String, bool, Option<String>)>,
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
        fn claim(
            &mut self,
            trigger: &str,
            asked: bool,
            held_before: Option<&str>,
            _description: fn() -> String,
        ) -> Claim {
            self.claims
                .push((trigger.to_owned(), asked, held_before.map(str::to_owned)));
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

    fn nothing_before() -> Option<String> {
        None
    }

    fn something_before() -> Option<String> {
        Some("CTRL+SHIFT+l".to_owned())
    }

    fn panics_when_read() -> Option<String> {
        panic!("the held-before lookup must not run on this route")
    }

    fn wanted(spelled: Option<&str>, asked: bool) -> Wanted<'_> {
        Wanted {
            spelled,
            asked,
            held_before: nothing_before,
        }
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
            &wanted(Some("Ctrl+Shift+L"), true),
        );
        assert_eq!(claim, held());
        assert_eq!(starts.get(), 1);
        assert_eq!(
            holder.unwrap().claims,
            vec![("CTRL+SHIFT+l".to_owned(), true, None)]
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
                &wanted(Some("Ctrl+Shift+L"), asked),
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
            &wanted(Some("Ctrl+Shift+L"), false),
        );
        assert_eq!(claim, Claim::Unsupported);
        assert!(holder.is_none());
    }

    #[test]
    fn asking_for_no_shortcut_through_the_portal_releases_the_holder() {
        let mut holder = Some(Fake::replying(held()));
        let claim = claim_on(Route::Portal, &mut holder, || None, &wanted(None, false));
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
            &wanted(None, false),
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
            &wanted(Some("Ctrl+Banana"), false),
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
            &wanted(Some("Ctrl+Banana"), false),
        );
        assert_eq!(claim, Claim::Taken);
        assert!(holder.is_none());
    }

    #[test]
    fn nowhere_is_unsupported_for_a_shortcut_and_off_for_none() {
        let mut holder = Some(Fake::replying(held()));
        let spelled = claim_on(
            Route::Nowhere,
            &mut holder,
            || None,
            &wanted(Some("Ctrl+L"), false),
        );
        let none = claim_on(Route::Nowhere, &mut holder, || None, &wanted(None, false));
        assert_eq!(spelled, Claim::Unsupported);
        assert_eq!(none, Claim::Off);
        let holder = holder.unwrap();
        assert_eq!(holder.releases, 0);
        assert!(holder.claims.is_empty());
    }

    #[test]
    fn the_grab_route_with_no_shortcut_is_off() {
        let mut holder: Option<Fake> = None;
        assert_eq!(
            claim_on(Route::Grab, &mut holder, || None, &wanted(None, false)),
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
    fn the_portal_forwards_what_the_desktop_held_before_to_the_holder() {
        let mut holder = Some(Fake::replying(held()));
        let claim = claim_on(
            Route::Portal,
            &mut holder,
            || None,
            &Wanted {
                spelled: Some("Ctrl+Shift+L"),
                asked: false,
                held_before: something_before,
            },
        );
        assert_eq!(claim, held());
        assert_eq!(
            holder.unwrap().claims,
            vec![(
                "CTRL+SHIFT+l".to_owned(),
                false,
                Some("CTRL+SHIFT+l".to_owned())
            )]
        );
    }

    #[test]
    fn the_portal_does_not_read_what_was_held_before_when_it_claims_nothing() {
        let mut holder: Option<Fake> = None;
        let off = Wanted {
            spelled: None,
            asked: false,
            held_before: panics_when_read,
        };
        assert_eq!(
            claim_on(Route::Portal, &mut holder, || None, &off),
            Claim::Off
        );
        let banana = Wanted {
            spelled: Some("Ctrl+Banana"),
            asked: false,
            held_before: panics_when_read,
        };
        assert_eq!(
            claim_on(Route::Portal, &mut holder, || None, &banana),
            Claim::Taken
        );
    }

    #[test]
    fn nowhere_does_not_read_what_was_held_before() {
        let mut holder: Option<Fake> = None;
        let wanted = Wanted {
            spelled: Some("Ctrl+L"),
            asked: false,
            held_before: panics_when_read,
        };
        assert_eq!(
            claim_on(Route::Nowhere, &mut holder, || None, &wanted),
            Claim::Unsupported
        );
    }

    #[test]
    fn the_held_before_lookup_reads_the_store_without_failing() {
        let _ = held_before();
    }

    fn scratch(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "linkunbound-portal-held-{name}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn a_key_held_by_an_x11_grab_is_not_taken_as_approved_by_the_portal() {
        let dir = scratch("grab");
        Store::at(&dir).note_shortcut(&held());
        assert_eq!(held_before_in(&dir), None);
    }

    #[test]
    fn a_key_the_portal_held_is_read_back_as_held_before() {
        let dir = scratch("portal");
        Store::at(&dir).note_shortcut(&held());
        note_portal_answer_in(&dir, &held());
        assert_eq!(held_before_in(&dir), Some("Ctrl+Shift+L".to_owned()));
    }

    #[test]
    fn a_refused_off_or_taken_answer_forgets_the_portal_approval() {
        for claim in [Claim::Refused, Claim::Off, Claim::Taken] {
            let dir = scratch("forget");
            Store::at(&dir).note_shortcut(&held());
            note_portal_answer_in(&dir, &held());
            note_portal_answer_in(&dir, &claim);
            Store::at(&dir).note_shortcut(&held());
            assert_eq!(held_before_in(&dir), None, "{claim:?}");
        }
    }

    #[test]
    fn an_unsettled_unsupported_or_lost_answer_keeps_the_portal_approval() {
        for claim in [Claim::NeedsConfirmation, Claim::Unsupported, Claim::Lost] {
            let dir = scratch("keep");
            note_portal_answer_in(&dir, &held());
            note_portal_answer_in(&dir, &claim);
            Store::at(&dir).note_shortcut(&held());
            assert_eq!(
                held_before_in(&dir),
                Some("Ctrl+Shift+L".to_owned()),
                "{claim:?}"
            );
        }
    }

    #[test]
    fn only_the_portal_route_notes_an_answer() {
        note_portal_answer(Route::Grab, Some(&Claim::Refused));
        note_portal_answer(Route::Nowhere, None);
        note_portal_answer(Route::Portal, None);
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
            Holder::claim(&mut keeper, "CTRL+l", false, None, description),
            Claim::NeedsConfirmation
        );
        Holder::release(&mut keeper);
    }

    #[test]
    fn the_portal_mark_holds_the_approved_key() {
        let dir = scratch("mark-content");
        note_portal_answer_in(&dir, &held());
        assert_eq!(
            std::fs::read_to_string(dir.join(PORTAL_HELD)).unwrap(),
            "Ctrl+Shift+L"
        );
    }

    #[test]
    fn quitting_keeps_the_portal_key_to_bind_again_on_the_next_run() {
        let dir = scratch("quit-round-trip");
        Store::at(&dir).note_shortcut(&held());
        note_portal_answer_in(&dir, &held());
        Store::at(&dir).note_shortcut(&Claim::Off);
        assert_eq!(held_before_in(&dir), Some("Ctrl+Shift+L".to_owned()));
    }

    #[test]
    fn an_empty_mark_from_an_older_build_falls_back_to_the_held_key() {
        let dir = scratch("legacy-with-key");
        Store::at(&dir).note_shortcut(&held());
        std::fs::write(dir.join(PORTAL_HELD), "").unwrap();
        assert_eq!(held_before_in(&dir), Store::at(&dir).shortcut_held());
        assert!(held_before_in(&dir).is_some());
    }

    #[test]
    fn an_empty_mark_with_no_held_key_is_nothing() {
        let dir = scratch("legacy-without-key");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(PORTAL_HELD), "").unwrap();
        assert_eq!(held_before_in(&dir), None);
    }

    #[test]
    fn a_blank_mark_falls_back_like_an_empty_one() {
        let dir = scratch("blank-mark");
        Store::at(&dir).note_shortcut(&held());
        std::fs::write(dir.join(PORTAL_HELD), " \n\t ").unwrap();
        assert_eq!(held_before_in(&dir), Store::at(&dir).shortcut_held());
        assert!(held_before_in(&dir).is_some());
    }

    #[test]
    fn a_mark_with_trailing_whitespace_is_read_trimmed() {
        let dir = scratch("trimmed-mark");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(PORTAL_HELD), "CTRL+l\n").unwrap();
        assert_eq!(held_before_in(&dir), Some("CTRL+l".to_owned()));
    }

    #[test]
    fn a_mark_an_older_build_left_as_gnome_described_it_reads_as_settings_spells_it() {
        let dir = scratch("gnome-mark");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(PORTAL_HELD), "Press <Shift><Alt>l").unwrap();
        assert_eq!(held_before_in(&dir), Some("Alt+Shift+L".to_owned()));
    }

    #[test]
    fn a_missing_mark_is_nothing_even_with_a_held_key() {
        let dir = scratch("missing-mark");
        Store::at(&dir).note_shortcut(&held());
        assert_eq!(held_before_in(&dir), None);
    }

    #[test]
    fn letting_go_through_the_portal_releases_the_holder_once() {
        let mut holder = Some(Fake::replying(held()));
        let_go_on(Route::Portal, &mut holder);
        let holder = holder.unwrap();
        assert_eq!(holder.releases, 1);
        assert!(holder.claims.is_empty());
    }

    #[test]
    fn letting_go_through_the_portal_without_a_holder_does_nothing() {
        let mut holder: Option<Fake> = None;
        let_go_on(Route::Portal, &mut holder);
        assert!(holder.is_none());
    }

    #[test]
    fn letting_go_with_nowhere_to_hold_releases_nothing() {
        let mut holder = Some(Fake::replying(held()));
        let_go_on(Route::Nowhere, &mut holder);
        assert_eq!(holder.unwrap().releases, 0);
    }

    #[test]
    fn putting_down_empties_the_slot() {
        thread_local!(static SLOT: RefCell<Option<Fake>> = const { RefCell::new(None) });
        SLOT.set(Some(Fake::replying(held())));
        put_down_in(&SLOT);
        assert!(SLOT.with_borrow(Option::is_none));
    }

    #[test]
    fn putting_down_an_empty_slot_does_nothing() {
        thread_local!(static SLOT: RefCell<Option<Fake>> = const { RefCell::new(None) });
        put_down_in(&SLOT);
        assert!(SLOT.with_borrow(Option::is_none));
    }

    /// Unfixed, this aborts the whole test binary rather than failing; the sleeps let the task park.
    #[test]
    fn a_thread_that_held_through_the_real_keeper_ends_without_aborting() {
        thread_local!(static SLOT: RefCell<Option<Keeper>> = const { RefCell::new(None) });
        let ended = std::thread::spawn(|| {
            SLOT.set(Keeper::start());
            let answered = SLOT.with_borrow_mut(|keeper| {
                let keeper = keeper.as_mut().expect("the portal's thread starts");
                let _ = Holder::claim(keeper, "CTRL+l", false, None, description);
                wait_for_an_answer(keeper)
            });
            std::thread::sleep(std::time::Duration::from_millis(300));
            SLOT.with_borrow_mut(|keeper| keeper.as_mut().map(Holder::release));
            std::thread::sleep(std::time::Duration::from_millis(300));
            put_down_in(&SLOT);
            answered
        })
        .join();
        assert!(matches!(ended, Ok(true)), "{ended:?}");
    }

    fn wait_for_an_answer(keeper: &mut Keeper) -> bool {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(15);
        while std::time::Instant::now() < deadline {
            if Holder::settled(keeper).is_some() {
                return true;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        false
    }

    #[test]
    fn letting_go_of_a_grab_leaves_the_holder_alone() {
        let mut holder = Some(Fake::replying(held()));
        let_go_on(Route::Grab, &mut holder);
        let holder = holder.unwrap();
        assert_eq!(holder.releases, 0);
        assert!(holder.claims.is_empty());
    }
}
