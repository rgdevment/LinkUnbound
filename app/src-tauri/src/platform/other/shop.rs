use crate::platform::{Current, Shop};
use crate::shop::{Shelf, Trouble};
use tauri::AppHandle;

/// No store sells this build: nothing is settled, it is never asked and there is nothing to take.
impl Shop for Current {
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
}

#[cfg(test)]
mod tests {
    use crate::platform::fake::{self, OtherLike};
    use crate::platform::{Current, Shop};
    use crate::shop::{Shelf, Trouble};

    #[test]
    fn a_system_with_no_store_sells_nothing_like_its_untold_double() {
        let double = fake::System::<OtherLike>::new();
        assert_eq!(Current.settled(), None);
        assert_eq!(Current.settled(), Shop::settled(&double));
        assert!(!Current.sold_here());
        assert_eq!(Current.sold_here(), double.sold_here());
        assert_eq!(Current.asked(1, true), Shelf::Silent);
        assert_eq!(Current.asked(1, true), Shop::asked(&double, 1, true));
        assert_eq!(Current.take(1, |_, _| {}), Err(Trouble::Gone));
        assert_eq!(Current.take(1, |_, _| {}), double.take(1, |_, _| {}));
    }
}
