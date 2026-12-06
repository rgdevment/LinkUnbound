use slint::winit_030::winit::event::WindowEvent;

pub trait WindowEvents {
    /// Slint keeps one listener per window: the picker's hands each event here after the bear.
    fn heard(&self, event: &WindowEvent);
}
