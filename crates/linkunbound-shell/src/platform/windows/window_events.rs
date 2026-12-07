use crate::platform::{Current, WindowEvents};
use slint::winit_030::winit::event::WindowEvent;

impl WindowEvents for Current {
    fn heard(&self, _window: &slint::Window, _event: &WindowEvent) {}
}
