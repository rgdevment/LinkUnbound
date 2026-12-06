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

    fn drain(&self, asks: &Sender<Asked>) {
        forward(
            std::iter::from_fn(|| MenuEvent::receiver().try_recv().ok().map(|event| event.id)),
            std::iter::from_fn(|| TrayIconEvent::receiver().try_recv().ok()),
            (self.settings.id(), self.quit.id()),
            asks,
        );
    }
}

fn opens_settings(event: &TrayIconEvent) -> bool {
    matches!(
        event,
        TrayIconEvent::Click {
            button: tray_icon::MouseButton::Left,
            button_state: tray_icon::MouseButtonState::Up,
            ..
        }
    )
}

/// A left click means the same as the menu entry, so both drain together.
fn forward(
    chosen: impl IntoIterator<Item = muda::MenuId>,
    clicks: impl IntoIterator<Item = TrayIconEvent>,
    (settings, quit): (&muda::MenuId, &muda::MenuId),
    asks: &Sender<Asked>,
) {
    for id in chosen {
        if let Some(asked) = asked_of(&id, settings, quit)
            && asks.send(asked).is_err()
        {
            return;
        }
    }
    for event in clicks {
        if opens_settings(&event) && asks.send(Asked::Settings).is_err() {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Asked, artwork, asked_of, forward};
    use crate::platform::{COLOUR, MENU_BAR_TEMPLATE};
    use std::sync::mpsc::channel;
    use tray_icon::{MouseButton, MouseButtonState, Rect, TrayIconEvent, TrayIconId};

    fn click(button: MouseButton, button_state: MouseButtonState) -> TrayIconEvent {
        TrayIconEvent::Click {
            id: TrayIconId::new("tabear"),
            position: tray_icon::dpi::PhysicalPosition::new(0.0, 0.0),
            rect: Rect::default(),
            button,
            button_state,
        }
    }

    fn ids() -> (muda::MenuId, muda::MenuId) {
        (muda::MenuId::new("settings"), muda::MenuId::new("quit"))
    }

    #[test]
    fn both_drawings_become_an_icon() {
        assert!(artwork(COLOUR).is_some());
        assert!(artwork(MENU_BAR_TEMPLATE).is_some());
        assert!(artwork(b"not a png").is_none());
    }

    #[test]
    fn the_menu_and_a_left_click_ask_in_the_order_they_came() {
        let (settings, quit) = ids();
        let (asks, heard) = channel();
        forward(
            [
                muda::MenuId::new("stranger"),
                quit.clone(),
                settings.clone(),
            ],
            [
                click(MouseButton::Left, MouseButtonState::Down),
                click(MouseButton::Right, MouseButtonState::Up),
                click(MouseButton::Left, MouseButtonState::Up),
                TrayIconEvent::Enter {
                    id: TrayIconId::new("tabear"),
                    position: tray_icon::dpi::PhysicalPosition::new(0.0, 0.0),
                    rect: Rect::default(),
                },
            ],
            (&settings, &quit),
            &asks,
        );
        drop(asks);
        assert_eq!(
            heard.iter().collect::<Vec<_>>(),
            [Asked::Quit, Asked::Settings, Asked::Settings]
        );
    }

    #[test]
    fn nobody_listening_stops_the_draining_at_once() {
        let (settings, quit) = ids();
        let (asks, heard) = channel();
        drop(heard);
        let mut menu_left = 0;
        let mut clicks_left = 0;
        forward(
            std::iter::from_fn(|| {
                menu_left += 1;
                (menu_left < 3).then(|| settings.clone())
            }),
            std::iter::from_fn(|| {
                clicks_left += 1;
                None
            }),
            (&settings, &quit),
            &asks,
        );
        assert_eq!((menu_left, clicks_left), (1, 0));

        let mut clicked = 0;
        forward(
            [],
            std::iter::from_fn(|| {
                clicked += 1;
                (clicked < 3).then(|| click(MouseButton::Left, MouseButtonState::Up))
            }),
            (&settings, &quit),
            &asks,
        );
        assert_eq!(clicked, 1);
    }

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
