use linkunbound_core::{Claim, Store};

use crate::platform::{Current, Shortcut};

/// The resident's hold on the shortcut; tests build a window without one, so nothing is registered.
pub struct Holding(());

impl Holding {
    /// An ask left by a settings window while no resident ran is not this start's to answer.
    #[must_use]
    pub fn here(store: &Store) -> Self {
        let _ = store.take_the_shortcut_ask();
        Self(())
    }

    pub fn hold(&self, store: &Store, wanted: Option<&str>) {
        hold(&Current, store, wanted);
    }

    #[must_use]
    pub fn heard(&self, store: &Store) -> bool {
        heard(&Current, store)
    }
}

pub fn hold(system: &impl Shortcut, store: &Store, wanted: Option<&str>) {
    let asked = store.take_the_shortcut_ask();
    store.note_shortcut(&system.claim(wanted, asked));
}

pub fn heard(system: &impl Shortcut, store: &Store) -> bool {
    while let Some(later) = system.settled() {
        store.note_shortcut(&later);
    }
    system.pressed()
}

pub fn let_go(system: &impl Shortcut, store: &Store) {
    system.let_go();
    store.note_shortcut(&Claim::Off);
}

pub fn put_down(system: &impl Shortcut) {
    system.put_down();
}

#[cfg(test)]
mod tests {
    use super::{Holding, heard, hold, let_go, put_down};
    use crate::platform::fake::{self, OtherLike};
    use linkunbound_core::{Claim, ShortcutWaits, Store};

    fn scratch(name: &str) -> Store {
        let dir =
            std::env::temp_dir().join(format!("linkunbound-holding-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        Store::at(dir)
    }

    fn asked(wanted: &str, asked: bool) -> (Option<String>, bool) {
        (Some(wanted.to_owned()), asked)
    }

    #[test]
    fn starting_up_never_asks_and_saving_asks_once() {
        let store = scratch("asks");
        let desktop = fake::System::<OtherLike>::new().answering_claims([
            Claim::NeedsConfirmation,
            Claim::NeedsConfirmation,
            Claim::Held("CTRL+SHIFT+l".to_owned()),
            Claim::Held("CTRL+SHIFT+l".to_owned()),
        ]);

        hold(&desktop, &store, Some("Ctrl+Shift+L"));
        assert_eq!(
            store.shortcut_waits(),
            Some(ShortcutWaits::NeedsConfirmation)
        );
        assert_eq!(store.shortcut_held(), None);

        hold(&desktop, &store, Some("Ctrl+Shift+L"));
        store.ask_for_the_shortcut();
        hold(&desktop, &store, Some("Ctrl+Shift+L"));
        assert_eq!(store.shortcut_held().as_deref(), Some("CTRL+SHIFT+l"));
        assert_eq!(store.shortcut_waits(), None);

        hold(&desktop, &store, Some("Ctrl+Shift+L"));
        assert_eq!(
            desktop.claims(),
            [
                asked("Ctrl+Shift+L", false),
                asked("Ctrl+Shift+L", false),
                asked("Ctrl+Shift+L", true),
                asked("Ctrl+Shift+L", false),
            ],
            "a look changed later holds again without asking"
        );
    }

    #[test]
    fn an_answer_that_comes_later_reaches_the_settings_window_unasked() {
        let store = scratch("later");
        let desktop = fake::System::<OtherLike>::new().answering_claims([Claim::NeedsConfirmation]);
        hold(&desktop, &store, Some("Ctrl+Shift+L"));

        assert!(!heard(&desktop, &store));
        desktop.settles_later(Claim::Refused);
        assert!(!heard(&desktop, &store));
        assert_eq!(store.shortcut_waits(), Some(ShortcutWaits::Refused));

        desktop.settles_later(Claim::Held("ALT+F9".to_owned()));
        desktop.press();
        assert!(heard(&desktop, &store));
        assert_eq!(store.shortcut_held().as_deref(), Some("ALT+F9"));
        assert_eq!(store.shortcut_waits(), None);
        assert_eq!(desktop.claims().len(), 1, "nobody claimed again");
    }

    #[test]
    fn a_desktop_without_shortcuts_says_so_and_letting_go_leaves_nothing() {
        let store = scratch("unsupported");
        let desktop = fake::System::<OtherLike>::new().answering_claims([Claim::Unsupported]);
        hold(&desktop, &store, Some("Ctrl+Shift+L"));
        assert_eq!(store.shortcut_waits(), Some(ShortcutWaits::Unsupported));

        let_go(&desktop, &store);
        assert_eq!(store.shortcut_held(), None);
        assert_eq!(store.shortcut_waits(), None);
        assert_eq!(desktop.claims().last(), Some(&(None, false)));
    }

    #[test]
    fn an_ask_left_with_no_resident_running_is_dropped_at_start() {
        let store = scratch("stale");
        store.ask_for_the_shortcut();
        let _holding = Holding::here(&store);
        assert!(!store.shortcut_asked());
    }

    #[test]
    fn letting_go_of_a_held_key_asks_the_desktop_for_none_and_forgets_it() {
        let store = scratch("let-go-held");
        let desktop = fake::System::<OtherLike>::new()
            .answering_claims([Claim::Held("CTRL+SHIFT+l".to_owned())]);
        hold(&desktop, &store, Some("Ctrl+Shift+L"));
        assert_eq!(store.shortcut_held().as_deref(), Some("CTRL+SHIFT+l"));

        let_go(&desktop, &store);
        assert_eq!(desktop.claims().last(), Some(&(None, false)));
        assert_eq!(store.shortcut_held(), None);
        assert_eq!(store.shortcut_waits(), None);
    }

    #[test]
    fn putting_down_reaches_the_desktop_once() {
        let desktop = fake::System::<OtherLike>::new();
        put_down(&desktop);
        assert_eq!(desktop.times_put_down(), 1);
    }
}
