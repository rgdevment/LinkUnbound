use crate::platform::{Current, WindowEvents};
use slint::winit_030::winit::event::WindowEvent;

/// Focus and the keyboard each read what they need from the one listener the picker has.
impl WindowEvents for Current {
    fn heard(&self, event: &WindowEvent) {
        super::focus::heard(event);
        super::keyboard::heard(event);
    }
}

#[cfg(test)]
mod tests {
    use crate::platform::{Current, WindowEvents};
    use slint::winit_030::winit::event::WindowEvent;

    #[test]
    fn what_the_picker_hears_is_handed_on_without_a_fuss() {
        Current.heard(&WindowEvent::Focused(true));
        Current.heard(&WindowEvent::Focused(false));
    }
}
