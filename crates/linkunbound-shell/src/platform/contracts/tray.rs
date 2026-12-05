/// The app icon in colour, as the taskbar shows what it is handed.
pub const COLOUR: &[u8] = include_bytes!("../../../../../app/src-tauri/icons/32x32.png");

/// The glyph in one ink, for a menu bar that recolours a template from its alpha alone.
pub const MENU_BAR_TEMPLATE: &[u8] =
    include_bytes!("../../../../../app/src-tauri/icons/menubar-template-32.png");

pub trait Tray {
    const TEMPLATE: bool;

    fn drawing(&self) -> &'static [u8] {
        COLOUR
    }
}
