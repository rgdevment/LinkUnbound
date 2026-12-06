use std::sync::mpsc::Sender;

use linkunbound_core::Strings;
use muda::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{TrayIcon, TrayIconBuilder, TrayIconEvent};

use crate::platform::tray_events::{artwork, forward};
use crate::platform::{Asked, TrayHost};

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

    fn drain(&self, asks: &Sender<Asked>) {
        forward(
            std::iter::from_fn(|| MenuEvent::receiver().try_recv().ok().map(|event| event.id)),
            std::iter::from_fn(|| TrayIconEvent::receiver().try_recv().ok()),
            (self.settings.id(), self.quit.id()),
            asks,
        );
    }
}
