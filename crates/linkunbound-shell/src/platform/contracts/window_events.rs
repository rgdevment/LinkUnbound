use slint::winit_030::winit::event::WindowEvent;

pub trait WindowEvents {
    /// Slint keeps one listener per window: the picker's hands each event here after the bear,
    /// with the window it came to.
    fn heard(&self, window: &slint::Window, event: &WindowEvent);
}
