use std::fs;
use std::path::PathBuf;

use serde::Serialize;

use crate::store::{Store, save_atomically};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Claim {
    Off,
    Held(String),
    Taken,
    NeedsConfirmation,
    Unsupported,
    Refused,
    /// The desktop held it, then dropped it (its portal restarted) and taking it back did not
    /// take for sure: only a portal says so.
    Lost,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ShortcutWaits {
    NeedsConfirmation,
    Unsupported,
    Refused,
    Lost,
}

impl ShortcutWaits {
    const ALL: [Self; 4] = [
        Self::NeedsConfirmation,
        Self::Unsupported,
        Self::Refused,
        Self::Lost,
    ];

    fn word(self) -> &'static str {
        match self {
            Self::NeedsConfirmation => "needs-confirmation",
            Self::Unsupported => "unsupported",
            Self::Refused => "refused",
            Self::Lost => "lost",
        }
    }

    fn of(claim: &Claim) -> Option<Self> {
        match claim {
            Claim::NeedsConfirmation => Some(Self::NeedsConfirmation),
            Claim::Unsupported => Some(Self::Unsupported),
            Claim::Refused => Some(Self::Refused),
            Claim::Lost => Some(Self::Lost),
            Claim::Off | Claim::Held(_) | Claim::Taken => None,
        }
    }
}

impl Store {
    fn waits_path(&self) -> PathBuf {
        self.dir().join("shortcut-state")
    }

    fn asked_path(&self) -> PathBuf {
        self.dir().join("shortcut-asked")
    }

    // The `shortcut` file keeps the spelling alone, so a settings window of any version reads it.
    pub fn note_shortcut(&self, claim: &Claim) {
        match ShortcutWaits::of(claim) {
            Some(waits) => {
                let _ = save_atomically(&self.waits_path(), waits.word());
            }
            None => {
                let _ = fs::remove_file(self.waits_path());
            }
        }
        self.hold_shortcut(match claim {
            Claim::Held(said) => Some(said),
            _ => None,
        });
    }

    #[must_use]
    pub fn shortcut_waits(&self) -> Option<ShortcutWaits> {
        let said = fs::read_to_string(self.waits_path()).ok()?;
        ShortcutWaits::ALL
            .into_iter()
            .find(|waits| waits.word() == said.trim())
    }

    pub fn ask_for_the_shortcut(&self) {
        let _ = save_atomically(&self.asked_path(), "");
    }

    #[must_use]
    pub fn take_the_shortcut_ask(&self) -> bool {
        fs::remove_file(self.asked_path()).is_ok()
    }

    #[must_use]
    pub fn shortcut_asked(&self) -> bool {
        self.asked_path().exists()
    }
}

#[cfg(test)]
mod tests {
    use super::{Claim, ShortcutWaits};
    use crate::Store;

    fn scratch(name: &str) -> Store {
        let dir = std::env::temp_dir().join(format!(
            "linkunbound-shortcut-{name}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        Store::at(dir)
    }

    #[test]
    fn what_the_system_answered_is_read_back_by_the_settings_window() {
        let store = scratch("answers");
        store.note_shortcut(&Claim::Held("CTRL+SHIFT+l".to_owned()));
        let window = Store::at(store.dir());
        assert_eq!(window.shortcut_held().as_deref(), Some("CTRL+SHIFT+l"));
        assert_eq!(window.shortcut_waits(), None);

        for (claim, waits) in [
            (Claim::NeedsConfirmation, ShortcutWaits::NeedsConfirmation),
            (Claim::Unsupported, ShortcutWaits::Unsupported),
            (Claim::Refused, ShortcutWaits::Refused),
            (Claim::Lost, ShortcutWaits::Lost),
        ] {
            store.note_shortcut(&claim);
            assert_eq!(window.shortcut_held(), None, "{claim:?} holds nothing");
            assert_eq!(window.shortcut_waits(), Some(waits));
        }

        for claim in [Claim::Taken, Claim::Off] {
            store.note_shortcut(&Claim::Refused);
            store.note_shortcut(&claim);
            assert_eq!(window.shortcut_held(), None);
            assert_eq!(
                window.shortcut_waits(),
                None,
                "{claim:?} leaves nothing waiting"
            );
        }
    }

    #[test]
    fn the_shortcut_file_is_the_spelling_alone_as_before() {
        let store = scratch("spelling");
        store.note_shortcut(&Claim::Held("Alt+Shift+L".to_owned()));
        assert_eq!(
            std::fs::read_to_string(store.dir().join("shortcut")).unwrap(),
            "Alt+Shift+L"
        );
        assert!(!store.dir().join("shortcut-state").exists());
    }

    #[test]
    fn a_word_nobody_wrote_waits_for_nothing() {
        let store = scratch("garbled");
        std::fs::create_dir_all(store.dir()).unwrap();
        std::fs::write(store.dir().join("shortcut-state"), "later perhaps").unwrap();
        assert_eq!(store.shortcut_waits(), None);
        std::fs::write(store.dir().join("shortcut-state"), "refused\n").unwrap();
        assert_eq!(store.shortcut_waits(), Some(ShortcutWaits::Refused));
    }

    #[test]
    fn an_ask_is_taken_once() {
        let store = scratch("asked");
        assert!(!store.shortcut_asked());
        assert!(!store.take_the_shortcut_ask());
        store.ask_for_the_shortcut();
        assert!(Store::at(store.dir()).shortcut_asked());
        assert!(store.take_the_shortcut_ask());
        assert!(!store.take_the_shortcut_ask(), "nobody is asked twice");
        assert!(!store.shortcut_asked());
    }

    #[test]
    fn the_settings_window_is_told_the_waiting_in_its_own_words() {
        let said = |waits| serde_json::to_string(&waits).unwrap();
        assert_eq!(
            said(ShortcutWaits::NeedsConfirmation),
            "\"needsConfirmation\""
        );
        assert_eq!(said(ShortcutWaits::Unsupported), "\"unsupported\"");
        assert_eq!(said(ShortcutWaits::Refused), "\"refused\"");
        assert_eq!(said(ShortcutWaits::Lost), "\"lost\"");
    }

    #[test]
    fn a_lost_shortcut_is_read_back_as_lost_and_holds_nothing() {
        let store = scratch("lost");
        store.note_shortcut(&Claim::Held("CTRL+l".to_owned()));
        store.note_shortcut(&Claim::Lost);
        assert_eq!(
            std::fs::read_to_string(store.dir().join("shortcut-state")).unwrap(),
            "lost"
        );
        assert_eq!(store.shortcut_held(), None);
        assert_eq!(store.shortcut_waits(), Some(ShortcutWaits::Lost));
    }
}
