use crate::platform::{Current, WindowEvents};
use slint::winit_030::winit::event::WindowEvent;

/// Focus and the keyboard each read what they need from the one listener the picker has.
impl WindowEvents for Current {
    fn heard(&self, window: &slint::Window, event: &WindowEvent) {
        super::focus::heard(window, event);
        super::keyboard::heard(event);
    }
}

#[cfg(test)]
mod tests {
    use crate::platform::{Current, WindowEvents};
    use slint::winit_030::winit::event::WindowEvent;

    #[test]
    fn what_the_picker_hears_is_handed_on_without_a_fuss() {
        let _turn = super::super::focus::heard_alone();
        i_slint_backend_testing::init_no_event_loop();
        let picker = crate::Picker::new().expect("a window");
        let window = slint::ComponentHandle::window(&picker);
        Current.heard(window, &WindowEvent::Focused(true));
        Current.heard(window, &WindowEvent::Focused(false));
    }
}
