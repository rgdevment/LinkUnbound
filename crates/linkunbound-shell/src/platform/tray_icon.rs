use std::sync::mpsc::Sender;

use linkunbound_core::Strings;
use muda::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder, TrayIconEvent};

use crate::platform::{Asked, TrayHost};
use crate::tray::image_from_png;

fn artwork(drawing: &[u8]) -> Option<Icon> {
    let decoded = image_from_png(drawing)?;
    Icon::from_rgba(decoded.2, decoded.0, decoded.1).ok()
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

pub struct TrayIconHost {
    icon: TrayIcon,
    settings: MenuItem,
    quit: MenuItem,
}

impl TrayIconHost {
    pub fn install(words: &Strings, drawing: &[u8], template: bool) -> Option<Self> {
        let settings = MenuItem::new(words.tray_settings, true, None);
        let quit = MenuItem::new(words.tray_quit, true, None);
        let separator = PredefinedMenuItem::separator();
        let menu = Menu::new();
        menu.append_items(&[&settings, &separator, &quit]).ok()?;

        let icon = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip(linkunbound_core::APP_NAME)
            .with_icon(artwork(drawing)?)
            .with_icon_as_template(template)
            .with_menu_on_left_click(false)
            .build()
            .ok()?;

        Some(Self {
            icon,
            settings,
            quit,
        })
    }
}

impl TrayHost for TrayIconHost {
    fn show(&self, visible: bool) {
        let _ = self.icon.set_visible(visible);
    }

    fn relabel(&self, words: &Strings) {
        self.settings.set_text(words.tray_settings);
        self.quit.set_text(words.tray_quit);
    }

    /// A left click means the same as the menu entry, so both drain together.
    fn drain(&self, asks: &Sender<Asked>) {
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
    use super::{Asked, asked_of};

    #[test]
    fn a_menu_entry_is_told_from_the_other_and_from_a_stranger() {
        let settings = muda::MenuId::new("settings");
        let quit = muda::MenuId::new("quit");
        let other = muda::MenuId::new("other");
        assert_eq!(asked_of(&settings, &settings, &quit), Some(Asked::Settings));
        assert_eq!(asked_of(&quit, &settings, &quit), Some(Asked::Quit));
        assert_eq!(asked_of(&other, &settings, &quit), None);
    }
}
