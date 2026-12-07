//! The tray as a StatusNotifierItem put up by `ksni`, on the portal's thread whose runtime it needs.

use std::sync::mpsc::{self, Receiver, Sender};

use ksni::menu::{MenuItem, StandardItem};
use ksni::{Icon, Status, ToolTip, TrayMethods as _};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

use crate::portal;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Chosen {
    Settings,
    Quit,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Order {
    Show(bool),
    Relabel { settings: String, quit: String },
}

/// Answers at once even where no watcher ever shows the item.
pub struct Host {
    orders: UnboundedSender<Order>,
    chosen: Receiver<Chosen>,
}

impl Host {
    #[must_use]
    pub fn put_up(settings: &str, quit: &str, pictures: &[(u32, u32, Vec<u8>)]) -> Option<Self> {
        let (heard, chosen) = mpsc::channel();
        let item = Item::new(settings, quit, pictures, heard)?;
        let (orders, inbox) = unbounded_channel();
        portal::run(move || serve(item, inbox)).then_some(Self { orders, chosen })
    }

    /// The protocol cannot hide an item, so a hidden one is `Passive`, which hosts tuck away.
    pub fn set_visible(&self, visible: bool) {
        let _ = self.orders.send(Order::Show(visible));
    }

    pub fn set_labels(&self, settings: &str, quit: &str) {
        let _ = self.orders.send(Order::Relabel {
            settings: settings.to_owned(),
            quit: quit.to_owned(),
        });
    }

    pub fn chosen(&self) -> impl Iterator<Item = Chosen> + '_ {
        std::iter::from_fn(|| self.chosen.try_recv().ok())
    }
}

/// Waits for a missing watcher: at login the resident may beat Ubuntu's AppIndicator extension.
async fn serve(item: Item, mut orders: UnboundedReceiver<Order>) {
    let Ok(handle) = item.assume_sni_available(true).spawn().await else {
        return;
    };
    while let Some(order) = orders.recv().await {
        if handle.update(|item| item.obey(order)).await.is_none() {
            return;
        }
    }
    handle.shutdown().await;
}

struct Item {
    settings: String,
    quit: String,
    visible: bool,
    pictures: Vec<Icon>,
    chosen: Sender<Chosen>,
}

impl Item {
    fn new(
        settings: &str,
        quit: &str,
        pictures: &[(u32, u32, Vec<u8>)],
        chosen: Sender<Chosen>,
    ) -> Option<Self> {
        let pictures: Vec<Icon> = pictures
            .iter()
            .filter_map(|(width, height, rgba)| argb((*width, *height, rgba)))
            .collect();
        if pictures.is_empty() {
            return None;
        }
        Some(Self {
            settings: settings.to_owned(),
            quit: quit.to_owned(),
            visible: true,
            pictures,
            chosen,
        })
    }

    fn obey(&mut self, order: Order) {
        match order {
            Order::Show(visible) => self.visible = visible,
            Order::Relabel { settings, quit } => {
                self.settings = settings;
                self.quit = quit;
            }
        }
    }

    /// The host's token is only readable inside the event, so it is kept before the resident
    /// hears of the choice. One the host sends after the event has started is lost to it.
    fn choose(&self, what: Chosen) {
        if what == Chosen::Settings
            && let Some(token) = ksni::current_xdg_activation_token()
        {
            crate::settings_app::keep_for_settings(token);
        }
        let _ = self.chosen.send(what);
    }
}

impl ksni::Tray for Item {
    fn id(&self) -> String {
        portal::APP_ID.to_owned()
    }

    fn title(&self) -> String {
        linkunbound_core::APP_NAME.to_owned()
    }

    fn status(&self) -> Status {
        if self.visible {
            Status::Active
        } else {
            Status::Passive
        }
    }

    /// No `icon_name`: hosts would prefer it, and the packages install no size between 32 and 128.
    fn icon_pixmap(&self) -> Vec<Icon> {
        self.pictures.clone()
    }

    fn tool_tip(&self) -> ToolTip {
        ToolTip {
            title: linkunbound_core::APP_NAME.to_owned(),
            ..ToolTip::default()
        }
    }

    fn activate(&mut self, _x: i32, _y: i32) {
        self.choose(Chosen::Settings);
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        vec![
            StandardItem {
                label: plain(&self.settings),
                activate: Box::new(|item: &mut Self| item.choose(Chosen::Settings)),
                ..StandardItem::default()
            }
            .into(),
            MenuItem::Separator,
            StandardItem {
                label: plain(&self.quit),
                activate: Box::new(|item: &mut Self| item.choose(Chosen::Quit)),
                ..StandardItem::default()
            }
            .into(),
        ]
    }
}

/// A menu label reads `_` as an access key; doubled, it shows as itself.
fn plain(label: &str) -> String {
    label.replace('_', "__")
}

/// The protocol carries ARGB32 in network byte order.
fn argb((width, height, rgba): (u32, u32, &[u8])) -> Option<Icon> {
    let pixels = usize::try_from(width)
        .ok()?
        .checked_mul(usize::try_from(height).ok()?)?;
    if pixels == 0 || rgba.len() != pixels.checked_mul(4)? {
        return None;
    }
    let data = rgba
        .as_chunks::<4>()
        .0
        .iter()
        .flat_map(|&[r, g, b, a]| [a, r, g, b])
        .collect();
    Some(Icon {
        width: i32::try_from(width).ok()?,
        height: i32::try_from(height).ok()?,
        data,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ksni::Tray as _;

    fn item() -> (Item, Receiver<Chosen>) {
        let (heard, chosen) = mpsc::channel();
        let item = Item {
            settings: "Settings".to_owned(),
            quit: "Quit".to_owned(),
            visible: true,
            pictures: vec![argb((1, 1, &[1, 2, 3, 4])).unwrap()],
            chosen: heard,
        };
        (item, chosen)
    }

    fn standard(menu: Vec<MenuItem<Item>>, at: usize) -> StandardItem<Item> {
        match menu.into_iter().nth(at) {
            Some(MenuItem::Standard(s)) => s,
            _ => panic!("not a standard item"),
        }
    }

    #[test]
    fn a_pixel_goes_from_rgba_to_argb() {
        let icon = argb((2, 1, &[1, 2, 3, 4, 5, 6, 7, 8])).unwrap();
        assert_eq!(icon.data, [4, 1, 2, 3, 8, 5, 6, 7]);
        assert_eq!((icon.width, icon.height), (2, 1));
    }

    #[test]
    fn the_height_and_width_are_kept_apart() {
        let icon = argb((1, 3, &[0; 12])).unwrap();
        assert_eq!((icon.width, icon.height), (1, 3));
    }

    #[test]
    fn a_picture_whose_size_does_not_match_its_bytes_is_refused() {
        assert!(argb((2, 2, &[0; 12])).is_none());
        assert!(argb((1, 1, &[0; 5])).is_none());
        assert!(argb((2, 2, &[0; 20])).is_none());
    }

    #[test]
    fn a_picture_with_no_size_is_refused() {
        assert!(argb((0, 0, &[])).is_none());
        assert!(argb((0, 4, &[])).is_none());
        assert!(argb((4, 0, &[])).is_none());
    }

    #[test]
    fn a_huge_size_is_refused_without_overflowing() {
        assert!(argb((u32::MAX, u32::MAX, &[0; 4])).is_none());
    }

    #[test]
    fn underscores_are_doubled_and_the_rest_is_left_alone() {
        assert_eq!(plain("_a_b__c"), "__a__b____c");
        assert_eq!(plain("Settings & more"), "Settings & more");
        assert_eq!(plain(""), "");
    }

    #[test]
    fn putting_up_with_no_good_picture_gives_nothing() {
        let bad = [(2, 2, vec![0; 3]), (0, 0, Vec::new())];
        assert!(Host::put_up("Settings", "Quit", &bad).is_none());
        assert!(Host::put_up("Settings", "Quit", &[]).is_none());
    }

    #[test]
    fn the_good_pictures_are_offered_in_order_and_the_bad_ones_left_out() {
        let pictures = [(1, 1, vec![0; 4]), (2, 2, vec![0; 3]), (2, 2, vec![0; 16])];
        let item = Item::new("Settings", "Quit", &pictures, mpsc::channel().0).unwrap();
        let widths: Vec<_> = item.icon_pixmap().iter().map(|icon| icon.width).collect();
        assert_eq!(widths, [1, 2]);
    }

    #[test]
    fn hiding_makes_the_item_passive_and_showing_makes_it_active() {
        let (mut item, _chosen) = item();
        assert_eq!(item.status(), Status::Active);
        item.obey(Order::Show(false));
        assert_eq!(item.status(), Status::Passive);
        item.obey(Order::Show(true));
        assert_eq!(item.status(), Status::Active);
    }

    #[test]
    fn relabelling_changes_the_menu_and_escapes_underscores() {
        let (mut item, _chosen) = item();
        item.obey(Order::Relabel {
            settings: "_Ajustes".to_owned(),
            quit: "Sa_lir".to_owned(),
        });
        let menu = item.menu();
        assert_eq!(standard(item.menu(), 0).label, "__Ajustes");
        assert_eq!(standard(menu, 2).label, "Sa__lir");
    }

    #[test]
    fn the_menu_is_settings_then_a_separator_then_quit() {
        let (item, _chosen) = item();
        let menu = item.menu();
        assert_eq!(menu.len(), 3);
        assert!(matches!(&menu[0], MenuItem::Standard(s) if s.label == "Settings"));
        assert!(matches!(&menu[1], MenuItem::Separator));
        assert!(matches!(&menu[2], MenuItem::Standard(s) if s.label == "Quit"));
    }

    #[test]
    fn choosing_a_menu_entry_tells_the_receiver_which() {
        let (mut item, chosen) = item();
        (standard(item.menu(), 0).activate)(&mut item);
        (standard(item.menu(), 2).activate)(&mut item);
        assert_eq!(
            chosen.try_iter().collect::<Vec<_>>(),
            [Chosen::Settings, Chosen::Quit]
        );
    }

    #[test]
    fn activating_the_icon_opens_settings() {
        let (mut item, chosen) = item();
        item.activate(10, 20);
        assert_eq!(chosen.try_recv(), Ok(Chosen::Settings));
        assert!(chosen.try_recv().is_err());
    }

    #[test]
    fn the_item_names_itself() {
        let (item, _chosen) = item();
        assert!(!item.id().is_empty());
        assert!(!item.title().is_empty());
        assert!(!item.tool_tip().title.is_empty());
        assert_eq!(item.icon_pixmap().len(), 1);
    }

    #[test]
    fn nobody_listening_does_not_make_a_choice_panic() {
        let (mut item, chosen) = item();
        drop(chosen);
        item.choose(Chosen::Quit);
        item.activate(0, 0);
        (standard(item.menu(), 2).activate)(&mut item);
    }
}
