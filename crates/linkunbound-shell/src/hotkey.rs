use std::cell::RefCell;

use global_hotkey::hotkey::HotKey;
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use linkunbound_core::Claim;

pub struct Hotkey {
    manager: GlobalHotKeyManager,
    held: Option<HotKey>,
}

impl Hotkey {
    #[must_use]
    pub fn new() -> Option<Self> {
        GlobalHotKeyManager::new().ok().map(|manager| Self {
            manager,
            held: None,
        })
    }

    pub fn claim(&mut self, wanted: Option<&str>) -> Option<String> {
        if let Some(held) = self.held.take() {
            let _ = self.manager.unregister(held);
        }
        let spelled = wanted?;
        let parsed: HotKey = spelled.parse().ok()?;
        self.manager.register(parsed).ok()?;
        self.held = Some(parsed);
        Some(spelled.to_owned())
    }

    pub fn pressed(&self) -> bool {
        let mut asked = false;
        while let Ok(event) = GlobalHotKeyEvent::receiver().try_recv() {
            if event.state() == HotKeyState::Pressed
                && self.held.is_some_and(|held| held.id() == event.id())
            {
                asked = true;
            }
        }
        asked
    }
}

impl Drop for Hotkey {
    fn drop(&mut self) {
        if let Some(held) = self.held.take() {
            let _ = self.manager.unregister(held);
        }
    }
}

thread_local! {
    static HERE: RefCell<Option<Hotkey>> = const { RefCell::new(None) };
}

/// The systems whose shortcut is a plain registration share this one, kept on the resident's thread.
#[must_use]
pub fn claim(wanted: Option<&str>) -> Claim {
    let readable = wanted.is_none_or(|said| said.parse::<HotKey>().is_ok());
    HERE.with_borrow_mut(|here| {
        if here.is_none() && wanted.is_some() && readable {
            *here = Hotkey::new();
        }
        let held = here.as_mut().and_then(|hotkey| hotkey.claim(wanted));
        match (wanted, held) {
            (None, _) => Claim::Off,
            (Some(_), Some(spelled)) => Claim::Held(spelled),
            (Some(_), None) => Claim::Taken,
        }
    })
}

#[must_use]
pub fn pressed() -> bool {
    HERE.with_borrow(|here| here.as_ref().is_some_and(Hotkey::pressed))
}

#[cfg(test)]
mod tests {
    use super::{Claim, HotKey, claim, pressed};

    #[test]
    fn the_spellings_the_core_can_produce_all_parse() {
        for said in [
            "Alt+Shift+L",
            "Ctrl+Shift+L",
            "Control+Alt+Digit1",
            "F9",
            "Super+L",
        ] {
            assert!(said.parse::<HotKey>().is_ok(), "{said} should parse");
        }
    }

    #[test]
    fn nonsense_is_refused_rather_than_claiming_something_else() {
        assert!("".parse::<HotKey>().is_err());
        assert!("Shift".parse::<HotKey>().is_err());
    }

    #[test]
    fn nothing_asked_for_is_off_and_nothing_unreadable_is_held() {
        assert_eq!(claim(None), Claim::Off);
        assert!(!pressed());
        assert_eq!(claim(Some("Shift")), Claim::Taken);
        assert_eq!(claim(None), Claim::Off);
    }
}
