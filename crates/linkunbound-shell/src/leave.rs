use std::cell::RefCell;
use std::thread::LocalKey;

/// Slint's thread-locals may die before ours at exit, and a window dropped after them aborts.
pub fn put_down<T>(slot: &'static LocalKey<RefCell<Option<T>>>, pump: slint::Timer) {
    drop(pump);
    drop(slot.take());
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::rc::{Rc, Weak};
    use std::time::Duration;

    struct Noted(&'static str, Rc<RefCell<Vec<&'static str>>>);

    impl Drop for Noted {
        fn drop(&mut self) {
            self.1.borrow_mut().push(self.0);
        }
    }

    fn a_started_pump<T: 'static>(held: T) -> slint::Timer {
        let pump = slint::Timer::default();
        pump.start(
            slint::TimerMode::Repeated,
            Duration::from_secs(60),
            move || {
                let _ = &held;
            },
        );
        pump
    }

    #[test]
    fn a_value_held_by_the_slot_and_the_pump_is_gone_after_putting_down() {
        thread_local!(static SLOT: RefCell<Option<Rc<u8>>> = const { RefCell::new(None) });
        i_slint_backend_testing::init_no_event_loop();
        let value = Rc::new(7u8);
        let weak: Weak<u8> = Rc::downgrade(&value);
        SLOT.with(|slot| *slot.borrow_mut() = Some(value.clone()));
        let pump = a_started_pump(value);
        assert!(weak.upgrade().is_some());
        put_down(&SLOT, pump);
        assert!(weak.upgrade().is_none());
        assert!(SLOT.with(|slot| slot.borrow().is_none()));
    }

    #[test]
    fn the_pump_lets_go_before_the_slot_does() {
        thread_local!(static SLOT: RefCell<Option<Noted>> = const { RefCell::new(None) });
        i_slint_backend_testing::init_no_event_loop();
        let log = Rc::new(RefCell::new(Vec::new()));
        SLOT.with(|slot| *slot.borrow_mut() = Some(Noted("slot", log.clone())));
        let pump = a_started_pump(Noted("pump", log.clone()));
        put_down(&SLOT, pump);
        assert_eq!(*log.borrow(), vec!["pump", "slot"]);
    }

    #[test]
    fn putting_down_an_empty_slot_only_drops_the_pump() {
        thread_local!(static SLOT: RefCell<Option<Noted>> = const { RefCell::new(None) });
        i_slint_backend_testing::init_no_event_loop();
        let log = Rc::new(RefCell::new(Vec::new()));
        let pump = a_started_pump(Noted("pump", log.clone()));
        put_down(&SLOT, pump);
        assert_eq!(*log.borrow(), vec!["pump"]);
    }

    #[test]
    fn a_thread_that_put_its_timers_down_ends_without_panicking() {
        struct Windowed {
            _timer: slint::Timer,
        }

        thread_local!(static SLOT: RefCell<Option<Rc<Windowed>>> = const { RefCell::new(None) });
        let ended = std::thread::spawn(|| {
            i_slint_backend_testing::init_no_event_loop();
            let inner = slint::Timer::default();
            inner.start(slint::TimerMode::Repeated, Duration::from_secs(60), || {});
            let held = Rc::new(Windowed { _timer: inner });
            SLOT.with(|slot| *slot.borrow_mut() = Some(held.clone()));
            let pump = a_started_pump(held);
            put_down(&SLOT, pump);
        })
        .join();
        assert!(ended.is_ok());
    }

    #[test]
    fn a_thread_with_an_empty_slot_ends_without_panicking() {
        thread_local!(static SLOT: RefCell<Option<u8>> = const { RefCell::new(None) });
        let ended = std::thread::spawn(|| {
            i_slint_backend_testing::init_no_event_loop();
            put_down(&SLOT, a_started_pump(1u8));
        })
        .join();
        assert!(ended.is_ok());
    }
}
