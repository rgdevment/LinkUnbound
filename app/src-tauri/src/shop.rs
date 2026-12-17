use crate::HERE;
use crate::platform::{Current, Shop};
use crate::update::{self, Ahead, Coming, Ready, Route};
use linkunbound_core::update::{Looked, ShopSaid};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Shelf {
    Waiting,
    Landed(String),
    Queued,
    Paused,
    Current,
    Silent,
    NotSold,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Memory {
    pub version: Option<String>,
    pub said: Option<ShopSaid>,
}

impl Memory {
    #[must_use]
    pub fn of(looked: &Looked) -> Self {
        let kept = looked.found_route.as_deref() == Some(Route::Store.name());
        Self {
            version: looked.found_version.clone(),
            said: looked.found_in_the_shop.filter(|_| kept),
        }
    }

    pub fn written_into(self, looked: &mut Looked) {
        looked.found_route = self.said.map(|_| Route::Store.name().to_owned());
        looked.found_installs = self.said.map(|said| said == ShopSaid::Offered);
        looked.found_in_the_shop = self.said;
        looked.found_version = self.version;
    }

    const fn offered(&self) -> bool {
        matches!(self.said, Some(ShopSaid::Offered | ShopSaid::Landed))
    }

    const fn coming(&self) -> bool {
        matches!(
            self.said,
            Some(ShopSaid::Queued | ShopSaid::Paused | ShopSaid::NotYet)
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verdict {
    pub ready: Option<Ready>,
    pub memory: Memory,
    pub unanswered: bool,
}

impl Verdict {
    /// A look nobody pressed for has nobody to tell that the Store did not answer.
    pub fn settled_into(
        self,
        looked: &mut Looked,
        pressed: bool,
    ) -> Result<Option<Ready>, &'static str> {
        self.memory.written_into(looked);
        if pressed && self.unanswered {
            return Err("updateUnanswered");
        }
        Ok(self.ready)
    }
}

#[must_use]
pub fn waits(pressed: bool, ahead: &Ahead) -> bool {
    pressed && *ahead != Ahead::Nothing
}

fn told(said: ShopSaid, version: Option<&str>) -> Ready {
    match said {
        ShopSaid::Offered => update::from_the_shop(version),
        ShopSaid::Landed => Ready {
            installs: false,
            ..update::from_the_shop(version)
        },
        ShopSaid::Queued => update::on_its_way(version, Coming::Queued),
        ShopSaid::Paused => update::on_its_way(version, Coming::Paused),
        ShopSaid::NotYet => update::on_its_way(version, Coming::NotYet),
    }
}

#[must_use]
pub fn last_said(now: &str, was: &Memory) -> Option<Ready> {
    let version = was
        .version
        .as_deref()
        .filter(|one| update::later(now, one))?;
    Some(told(was.said?, Some(version)))
}

#[must_use]
pub fn verdict(shelf: Shelf, ahead: Ahead, now: &str, was: Memory) -> Verdict {
    let number = match &ahead {
        Ahead::Is(version) => Some(version.clone()),
        Ahead::Nothing => None,
        Ahead::Unheard => was.version.clone().filter(|one| update::later(now, one)),
    };
    let tell = |said: ShopSaid, version: Option<String>| Verdict {
        ready: Some(told(said, version.as_deref())),
        memory: Memory {
            version,
            said: Some(said),
        },
        unanswered: false,
    };
    let none = |unanswered: bool| Verdict {
        ready: None,
        memory: Memory::default(),
        unanswered,
    };
    match (shelf, ahead) {
        (Shelf::Waiting, _) => tell(ShopSaid::Offered, number),
        (Shelf::Landed(version), _) => tell(ShopSaid::Landed, Some(version)),
        (Shelf::Queued, _) => tell(ShopSaid::Queued, number),
        (Shelf::Paused, _) => tell(ShopSaid::Paused, number),
        (Shelf::NotSold, _) => none(false),
        (_, Ahead::Is(version)) => tell(ShopSaid::NotYet, Some(version)),
        (Shelf::Current, Ahead::Nothing) => none(false),
        (Shelf::Silent, Ahead::Nothing) if !was.offered() => none(true),
        (Shelf::Current, Ahead::Unheard) if !was.coming() => none(false),
        (shelf, _) => Verdict {
            ready: last_said(now, &was),
            memory: was,
            unanswered: shelf == Shelf::Silent,
        },
    }
}

/// The Store never carries candidates, so only the stable track can stand in for its catalog.
fn coming_from_the_store() -> Ahead {
    update::ahead(HERE, Some(false), update::catalog(HERE), || {
        update::fetch(false)
    })
}

#[must_use]
pub fn look(window: isize, pressed: bool, was: Memory) -> Verdict {
    let (shelf, ahead) = match settled() {
        Some(shelf) => (shelf, Ahead::Unheard),
        None if pressed => {
            let ahead = coming_from_the_store();
            (asked(window, waits(pressed, &ahead)), ahead)
        }
        None => std::thread::scope(|both| {
            let ahead = both.spawn(coming_from_the_store);
            let shelf = asked(window, false);
            (shelf, ahead.join().unwrap_or(Ahead::Unheard))
        }),
    };
    verdict(shelf, ahead, HERE, was)
}

/// The detail behind `updateFailed` when the Store never answers, in the person's language.
#[must_use]
pub fn never_came_back(
    words: &linkunbound_core::Strings,
    left_to_it: std::time::Duration,
) -> String {
    words.update_store_timeout(&(left_to_it.as_secs() / 60).to_string())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Trouble {
    Gone,
    Stopped,
    Failed(String),
}

/// The Store counts the download as the first four fifths of the errand and the install as the rest.
const DOWNLOADED: f64 = 0.8;

#[must_use]
pub fn step(far: f64) -> (&'static str, u64) {
    if far >= DOWNLOADED {
        return ("installing", 100);
    }
    ("getting", (far.max(0.0) / DOWNLOADED * 100.0) as u64)
}

#[must_use]
pub fn settled() -> Option<Shelf> {
    Current.settled()
}

#[must_use]
pub fn sold() -> bool {
    Current.sold_here()
}

#[must_use]
pub fn asked(window: isize, waits: bool) -> Shelf {
    Current.asked(window, waits)
}

pub fn take(
    window: isize,
    told: impl FnMut(&'static str, u64) + Send + 'static,
) -> Result<(), Trouble> {
    Current.take(window, told)
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: &str = "2.8.0";

    fn said_before(said: ShopSaid, version: Option<&str>) -> Memory {
        Memory {
            version: version.map(str::to_owned),
            said: Some(said),
        }
    }

    fn offered_before(version: Option<&str>) -> Memory {
        said_before(ShopSaid::Offered, version)
    }

    fn coming_before(version: &str) -> Memory {
        said_before(ShopSaid::NotYet, Some(version))
    }

    fn known(version: &str) -> Ahead {
        Ahead::Is(version.to_owned())
    }

    #[test]
    fn a_store_that_never_answers_is_told_in_the_chosen_language() {
        let half_an_hour = std::time::Duration::from_secs(30 * 60);
        for (code, said) in [
            ("es", "Microsoft Store no respondió en 30 minutos"),
            ("en", "Microsoft Store did not answer in 30 minutes"),
        ] {
            let words = linkunbound_core::Language::of_code(code)
                .expect("embedded")
                .strings();
            assert_eq!(Current.never_came_back(&words, half_an_hour), said);
        }
    }

    #[test]
    fn the_download_fills_the_bar_on_its_own() {
        assert_eq!(Current.step(0.0), ("getting", 0));
        assert_eq!(Current.step(0.4), ("getting", 50));
        assert_eq!(Current.step(0.79), ("getting", 98));
    }

    #[test]
    fn what_the_store_counts_as_the_install_is_shown_as_installing() {
        assert_eq!(Current.step(0.8), ("installing", 100));
        assert_eq!(Current.step(0.9), ("installing", 100));
        assert_eq!(Current.step(1.0), ("installing", 100));
    }

    #[test]
    fn a_figure_that_makes_no_sense_still_leaves_a_bar_that_does() {
        assert_eq!(Current.step(-1.0), ("getting", 0));
        assert_eq!(Current.step(2.0), ("installing", 100));
    }

    #[test]
    fn the_store_s_offer_can_be_taken_whatever_is_known_of_its_number() {
        let named = verdict(Shelf::Waiting, known("2.9.0"), NOW, Memory::default());
        let ready = named.ready.expect("an offer");
        assert!(ready.installs);
        assert_eq!(ready.version, "2.9.0");
        assert_eq!(named.memory, offered_before(Some("2.9.0")));

        for ahead in [Ahead::Nothing, Ahead::Unheard] {
            let ready = verdict(Shelf::Waiting, ahead, NOW, Memory::default()).ready;
            let ready = ready.expect("an offer with no number is still an offer");
            assert!(ready.installs);
            assert_eq!(ready.version, "");
        }
    }

    #[test]
    fn with_nobody_able_to_say_the_version_known_stays_while_it_is_still_ahead() {
        let ahead_of_us = verdict(Shelf::Waiting, Ahead::Unheard, NOW, coming_before("2.9.0"));
        assert_eq!(ahead_of_us.ready.expect("an offer").version, "2.9.0");

        let behind_us = verdict(Shelf::Waiting, Ahead::Unheard, NOW, coming_before("2.8.0"));
        assert_eq!(behind_us.ready.expect("an offer").version, "");
    }

    #[test]
    fn what_already_landed_offers_nothing_to_press() {
        let landed = verdict(
            Shelf::Landed("2.9.0".into()),
            Ahead::Nothing,
            NOW,
            Memory::default(),
        );
        let ready = landed.ready.expect("it is here");
        assert!(!ready.installs);
        assert_eq!(ready.version, "2.9.0");
        assert_eq!(ready.coming, None);
    }

    #[test]
    fn a_queue_held_up_is_told_apart_from_one_that_finishes_by_itself() {
        let moving = verdict(Shelf::Queued, known("2.9.0"), NOW, Memory::default());
        assert_eq!(
            moving.ready.expect("on its way").coming,
            Some(Coming::Queued)
        );

        let paused = verdict(Shelf::Paused, known("2.9.0"), NOW, Memory::default());
        let paused = paused.ready.expect("paused there");
        assert_eq!(paused.coming, Some(Coming::Paused));
        assert!(!paused.installs, "only the Store can start it again");
    }

    #[test]
    fn a_copy_the_store_did_not_sell_is_never_told_the_store_brings_anything() {
        let said = verdict(
            Shelf::NotSold,
            known("2.9.0"),
            NOW,
            offered_before(Some("2.9.0")),
        );
        assert_eq!(said.ready, None);
        assert_eq!(said.memory, Memory::default());
        assert!(!said.unanswered, "the Store was never asked");
    }

    #[test]
    fn a_version_the_catalog_lists_is_on_its_way_even_when_the_store_says_nothing() {
        for shelf in [Shelf::Current, Shelf::Silent] {
            let said = verdict(shelf, known("2.9.0"), NOW, Memory::default());
            let ready = said.ready.expect("on its way");
            assert_eq!(ready.coming, Some(Coming::NotYet));
            assert!(!ready.installs);
            assert_eq!(said.memory, coming_before("2.9.0"));
            assert!(!said.unanswered);
        }
    }

    #[test]
    fn a_store_that_answered_and_a_catalog_with_nothing_newer_end_the_matter() {
        let said = verdict(
            Shelf::Current,
            Ahead::Nothing,
            NOW,
            offered_before(Some("2.9.0")),
        );
        assert_eq!(said.ready, None);
        assert_eq!(said.memory, Memory::default());
        assert!(!said.unanswered);
    }

    #[test]
    fn a_store_that_did_not_answer_is_reported_even_when_the_catalog_lists_nothing_newer() {
        let offer = verdict(
            Shelf::Silent,
            Ahead::Nothing,
            NOW,
            offered_before(Some("2.9.0")),
        );
        assert!(offer.unanswered);
        assert!(offer.ready.expect("its own offer stands").installs);
        assert_eq!(offer.memory, offered_before(Some("2.9.0")));

        let coming = verdict(Shelf::Silent, Ahead::Nothing, NOW, coming_before("2.9.0"));
        assert!(coming.unanswered);
        assert_eq!(
            coming.ready, None,
            "the catalog says no such version is out"
        );
        assert_eq!(coming.memory, Memory::default());
    }

    #[test]
    fn the_store_saying_it_has_no_offer_takes_back_the_offer_it_made() {
        let said = verdict(
            Shelf::Current,
            Ahead::Unheard,
            NOW,
            offered_before(Some("2.9.0")),
        );
        assert_eq!(said.ready, None);
        assert_eq!(said.memory, Memory::default());

        let coming = verdict(Shelf::Current, Ahead::Unheard, NOW, coming_before("2.9.0"));
        assert!(coming.ready.expect("still on its way").coming.is_some());
        assert_eq!(coming.memory, coming_before("2.9.0"));
    }

    #[test]
    fn a_store_that_did_not_answer_leaves_what_it_last_said_standing() {
        let said = verdict(
            Shelf::Silent,
            Ahead::Unheard,
            NOW,
            offered_before(Some("2.9.0")),
        );
        assert!(said.ready.expect("still standing").installs);
        assert_eq!(said.memory, offered_before(Some("2.9.0")));
        assert!(said.unanswered);
    }

    #[test]
    fn what_was_last_said_ends_when_this_copy_catches_up_or_had_no_number() {
        assert_eq!(last_said(NOW, &offered_before(Some("2.8.0"))), None);
        assert_eq!(last_said(NOW, &coming_before("2.8.0")), None);
        assert_eq!(last_said(NOW, &offered_before(None)), None);
        assert_eq!(last_said(NOW, &Memory::default()), None);
        let offer = last_said(NOW, &offered_before(Some("2.9.0")));
        assert!(offer.expect("an offer").installs);
        let coming = last_said(NOW, &coming_before("2.9.0"));
        assert!(coming.expect("on its way").coming.is_some());
    }

    #[test]
    fn only_a_press_is_waited_for_and_only_when_there_may_be_something() {
        assert!(waits(true, &known("2.9.0")));
        assert!(waits(true, &Ahead::Unheard));
        assert!(!waits(true, &Ahead::Nothing));
        assert!(!waits(false, &known("2.9.0")));
        assert!(!waits(false, &Ahead::Unheard));
    }

    #[test]
    fn only_a_press_is_told_the_store_did_not_answer() {
        let settled = |shelf: Shelf, pressed: bool| {
            let mut looked = Looked::default();
            verdict(shelf, Ahead::Unheard, NOW, offered_before(Some("2.9.0")))
                .settled_into(&mut looked, pressed)
                .map(|ready| (ready.is_some(), looked.found_in_the_shop))
        };

        assert_eq!(settled(Shelf::Silent, true), Err("updateUnanswered"));
        assert_eq!(
            settled(Shelf::Silent, false),
            Ok((true, Some(ShopSaid::Offered))),
            "unpressed, the last offer simply stands"
        );
        assert_eq!(settled(Shelf::Current, true), Ok((false, None)));
    }

    #[test]
    fn the_file_the_resident_reads_keeps_what_the_store_said() {
        for memory in [
            offered_before(Some("2.9.0")),
            coming_before("2.9.0"),
            offered_before(None),
            Memory::default(),
        ] {
            let mut looked = Looked {
                candidates: Some(true),
                ..Looked::default()
            };
            memory.clone().written_into(&mut looked);
            assert_eq!(Memory::of(&looked), memory);
            assert_eq!(
                looked.candidates,
                Some(true),
                "the track is not the Store's"
            );
        }

        let written = |memory: Memory| {
            let mut looked = Looked::default();
            memory.written_into(&mut looked);
            looked
        };
        let offer = written(offered_before(Some("2.9.0")));
        assert_eq!(offer.found_route.as_deref(), Some("store"));
        assert_eq!(offer.found_installs, Some(true));
        assert_eq!(offer.found_in_the_shop, Some(ShopSaid::Offered));

        for said in [
            ShopSaid::Landed,
            ShopSaid::Queued,
            ShopSaid::Paused,
            ShopSaid::NotYet,
        ] {
            let waiting = written(said_before(said, Some("2.9.0")));
            assert_eq!(waiting.found_installs, Some(false), "{said:?}");
            assert_eq!(waiting.found_in_the_shop, Some(said));
        }
    }

    #[test]
    fn what_landed_and_is_remembered_still_offers_nothing_to_press() {
        let landed = said_before(ShopSaid::Landed, Some("2.9.0"));
        let replayed = last_said(NOW, &landed).expect("still here");
        assert!(!replayed.installs);
        assert_eq!(replayed.coming, None);

        let silent = verdict(Shelf::Silent, Ahead::Nothing, NOW, landed);
        assert!(!silent.ready.expect("still here").installs);
    }

    #[test]
    fn a_queue_remembered_keeps_why_it_waits() {
        let paused = said_before(ShopSaid::Paused, Some("2.9.0"));
        assert_eq!(
            last_said(NOW, &paused).expect("still paused").coming,
            Some(Coming::Paused)
        );
    }

    #[test]
    fn a_download_s_offer_written_down_is_not_taken_for_the_store_s() {
        let looked = Looked {
            found_version: Some("2.9.0".into()),
            found_route: Some("download".into()),
            found_installs: Some(true),
            ..Looked::default()
        };
        assert_eq!(Memory::of(&looked).said, None);
    }
}
