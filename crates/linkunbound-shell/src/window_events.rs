use crate::Picker;
use crate::platform::{Clipboard, Current, WindowEvents};
use slint::ComponentHandle;
use slint::winit_030::winit::event::WindowEvent;
use slint::winit_030::{EventResult, WinitWindowAccessor};

/// Slint keeps one listener per window, so the bear and the system share this one.
pub fn listen(picker: &Picker, bear: impl Fn(&WindowEvent) -> EventResult + 'static) {
    picker
        .window()
        .on_winit_window_event(move |window, event| hand_on(&Current, &bear, window, event));
}

fn hand_on(
    system: &impl WindowEvents,
    bear: &impl Fn(&WindowEvent) -> EventResult,
    window: &slint::Window,
    event: &WindowEvent,
) -> EventResult {
    let answered = bear(event);
    system.heard(window, event);
    answered
}

#[must_use]
pub fn copy(picker: &Picker, url: &str) -> bool {
    copy_on(&Current, picker, url)
}

fn copy_on<S: Clipboard>(system: &S, picker: &Picker, url: &str) -> bool {
    if S::COPIES_THROUGH_THE_WINDOW {
        picker.invoke_copy_through(url.into());
    }
    system.copy_text(url)
}

#[cfg(test)]
mod tests {
    use super::{copy_on, hand_on};
    use crate::Picker;
    use crate::platform::fake::{self, OtherLike};
    use slint::winit_030::EventResult;
    use slint::winit_030::winit::event::WindowEvent;
    use std::cell::Cell;

    #[test]
    fn the_bear_hears_first_and_its_answer_stands() {
        i_slint_backend_testing::init_no_event_loop();
        let picker = Picker::new().expect("a window");
        let system = fake::System::<OtherLike>::new();
        let bear_heard = Cell::new(0);
        let bear = |_: &WindowEvent| {
            bear_heard.set(bear_heard.get() + 1);
            EventResult::Propagate
        };
        let answered = hand_on(
            &system,
            &bear,
            slint::ComponentHandle::window(&picker),
            &WindowEvent::Focused(true),
        );
        assert!(matches!(answered, EventResult::Propagate));
        assert_eq!((bear_heard.get(), system.events_heard()), (1, 1));
    }

    #[test]
    fn a_system_that_copies_itself_is_asked_and_the_picker_stays_out_of_it() {
        i_slint_backend_testing::init_no_event_loop();
        let picker = Picker::new().expect("a window");
        let system = fake::System::<OtherLike>::new().copying();
        assert!(copy_on(&system, &picker, "https://a.test/"));
        assert_eq!(system.copied(), ["https://a.test/"]);
    }
}
