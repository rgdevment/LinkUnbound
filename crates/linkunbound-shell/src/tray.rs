use std::sync::mpsc::Sender;

use linkunbound_core::Strings;
use muda::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder, TrayIconEvent};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Asked {
    Settings,
    Quit,
}

/// The taskbar shows what it is handed, so it gets the app icon in colour, the same on a light
/// taskbar as on a dark one. The menu bar recolours a template from its alpha alone, so it gets
/// the glyph drawn in one ink and paints it like every other icon beside it.
fn drawing() -> &'static [u8] {
    if cfg!(target_os = "macos") {
        include_bytes!("../../../app/src-tauri/icons/menubar-template-32.png")
    } else {
        include_bytes!("../../../app/src-tauri/icons/32x32.png")
    }
}

fn artwork() -> Option<Icon> {
    let decoded = image_from_png(drawing())?;
    Icon::from_rgba(decoded.2, decoded.0, decoded.1).ok()
}

fn image_from_png(bytes: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    let decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    let mut reader = decoder.read_info().ok()?;
    let mut buffer = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut buffer).ok()?;
    buffer.truncate(info.buffer_size());
    Some((info.width, info.height, buffer))
}

fn asked_of(chosen: &muda::MenuId, settings: &muda::MenuId, quit: &muda::MenuId) -> Option<Asked> {
    if chosen == settings {
        Some(Asked::Settings)
    } else if chosen == quit {
        Some(Asked::Quit)
    } else {
        None
    }
}

pub struct Tray {
    _icon: TrayIcon,
    settings: MenuItem,
    quit: MenuItem,
}

impl Tray {
    pub fn install(words: &Strings) -> Option<Self> {
        let settings = MenuItem::new(words.tray_settings, true, None);
        let quit = MenuItem::new(words.tray_quit, true, None);
        let separator = PredefinedMenuItem::separator();
        let menu = Menu::new();
        menu.append_items(&[&settings, &separator, &quit]).ok()?;

        let icon = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip(linkunbound_core::APP_NAME)
            .with_icon(artwork()?)
            .with_icon_as_template(cfg!(target_os = "macos"))
            .with_menu_on_left_click(false)
            .build()
            .ok()?;

        Some(Self {
            _icon: icon,
            settings,
            quit,
        })
    }

    pub fn relabel(&self, words: &Strings) {
        self.settings.set_text(words.tray_settings);
        self.quit.set_text(words.tray_quit);
    }

    pub fn show(&self, visible: bool) {
        let _ = self._icon.set_visible(visible);
    }

    /// A left click means the same as the menu entry, so both drain together.
    pub fn drain(&self, asks: &Sender<Asked>) {
        while let Ok(event) = MenuEvent::receiver().try_recv() {
            let Some(asked) = asked_of(&event.id, self.settings.id(), self.quit.id()) else {
                continue;
            };
            if asks.send(asked).is_err() {
                return;
            }
        }
        while let Ok(event) = TrayIconEvent::receiver().try_recv() {
            if let TrayIconEvent::Click {
                button: tray_icon::MouseButton::Left,
                button_state: tray_icon::MouseButtonState::Up,
                ..
            } = event
                && asks.send(Asked::Settings).is_err()
            {
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::image_from_png;

    #[test]
    fn the_tray_picture_decodes_to_something_the_shell_can_show() {
        let (width, height, pixels) = image_from_png(super::drawing()).expect("should decode");
        assert_eq!((width, height), (32, 32));
        assert_eq!(pixels.len(), (width * height * 4) as usize);
    }

    /// A template is recoloured from its alpha, so the glyph has to be drawn in it: a picture
    /// with no alpha would arrive as a menu bar icon of nothing.
    #[test]
    fn the_menu_bar_template_carries_the_glyph_in_its_alpha() {
        let template =
            include_bytes!("../../../app/src-tauri/icons/menubar-template-32.png").as_slice();
        let (width, height, pixels) = image_from_png(template).expect("should decode");
        assert_eq!((width, height), (32, 32));
        let ink = pixels
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|p| p[3] > 0)
            .count();
        assert!(ink > 0, "a template with no alpha is an empty menu bar");
    }

    /// The colour icon is a full-colour 32 by 32 picture; the template is one ink told apart
    /// by alpha alone, so every pixel it draws has the same colour.
    #[test]
    fn the_colour_icon_has_many_inks_and_the_template_has_one() {
        let colour = include_bytes!("../../../app/src-tauri/icons/32x32.png").as_slice();
        let template =
            include_bytes!("../../../app/src-tauri/icons/menubar-template-32.png").as_slice();
        let (width, height, pixels) = image_from_png(colour).expect("should decode");
        assert_eq!((width, height), (32, 32));
        let inks = |bytes: &[u8]| {
            let mut seen: Vec<[u8; 3]> = bytes
                .as_chunks::<4>()
                .0
                .iter()
                .filter(|p| p[3] > 0)
                .map(|p| [p[0], p[1], p[2]])
                .collect();
            seen.sort_unstable();
            seen.dedup();
            seen.len()
        };
        assert!(inks(&pixels) > 1);
        let (_, _, glyph) = image_from_png(template).expect("should decode");
        assert_eq!(inks(&glyph), 1);
    }

    #[test]
    fn a_menu_entry_is_told_from_the_other_and_from_a_stranger() {
        use super::{Asked, asked_of};
        let settings = muda::MenuId::new("settings");
        let quit = muda::MenuId::new("quit");
        let other = muda::MenuId::new("other");
        assert_eq!(asked_of(&settings, &settings, &quit), Some(Asked::Settings));
        assert_eq!(asked_of(&quit, &settings, &quit), Some(Asked::Quit));
        assert_eq!(asked_of(&other, &settings, &quit), None);
    }

    #[test]
    fn the_taskbar_gets_the_icon_in_colour_and_the_menu_bar_the_template() {
        let colour = include_bytes!("../../../app/src-tauri/icons/32x32.png").as_slice();
        let template =
            include_bytes!("../../../app/src-tauri/icons/menubar-template-32.png").as_slice();
        assert_ne!(colour, template);
        if cfg!(target_os = "macos") {
            assert_eq!(super::drawing(), template);
        } else {
            assert_eq!(super::drawing(), colour);
        }
    }
}
