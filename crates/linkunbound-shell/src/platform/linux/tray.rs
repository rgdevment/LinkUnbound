use std::sync::mpsc::Sender;

use crate::platform::{Asked, Tray, TrayHost};
use crate::tray::image_from_png;
use linkunbound_core::Strings;
use linkunbound_linux::tray::{Chosen, Host};
use linkunbound_platform::System;

/// Larger drawings, so a HiDPI panel scales one down instead of the small one up.
const LARGER: [&[u8]; 2] = [
    include_bytes!("../../../../../app/src-tauri/icons/128x128.png"),
    include_bytes!("../../../../../app/src-tauri/icons/256x256.png"),
];

fn pictures(small: &[u8]) -> Vec<(u32, u32, Vec<u8>)> {
    std::iter::once(small)
        .chain(LARGER)
        .filter_map(image_from_png)
        .collect()
}

impl Tray for System {
    const TEMPLATE: bool = false;

    type Host = Host;

    fn host(&self, words: &Strings) -> Option<Host> {
        Host::put_up(
            words.tray_settings,
            words.tray_quit,
            &pictures(self.drawing()),
        )
    }
}

impl TrayHost for Host {
    fn show(&self, visible: bool) {
        self.set_visible(visible);
    }

    fn relabel(&self, words: &Strings) {
        self.set_labels(words.tray_settings, words.tray_quit);
    }

    fn drain(&self, asks: &Sender<Asked>) {
        forward(self.chosen(), asks, || {
            let _ = linkunbound_linux::settings_app::close_settings();
        });
    }
}

const fn asked(chosen: Chosen) -> Asked {
    match chosen {
        Chosen::Settings => Asked::Settings,
        Chosen::Quit => Asked::Quit,
    }
}

/// Quitting takes the settings window along: «Quit» left it open on its own.
fn forward(
    chosen: impl IntoIterator<Item = Chosen>,
    asks: &Sender<Asked>,
    quit_settings: impl Fn(),
) {
    for what in chosen {
        if what == Chosen::Quit {
            quit_settings();
        }
        if asks.send(asked(what)).is_err() {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{asked, forward, pictures};
    use crate::platform::fake::{self, OtherLike};
    use crate::platform::{Asked, COLOUR, Current, Tray, TrayHost as _};
    use linkunbound_core::Language;
    use linkunbound_linux::tray::Chosen;
    use std::cell::Cell;
    use std::sync::mpsc::channel;

    #[test]
    fn a_tray_that_takes_no_template_shows_the_icon_in_colour_like_its_double() {
        const { assert!(!<Current as Tray>::TEMPLATE) };
        assert_eq!(
            <Current as Tray>::TEMPLATE,
            <fake::System<OtherLike> as Tray>::TEMPLATE
        );
        assert_eq!(Current.drawing(), COLOUR);
    }

    #[test]
    fn the_resident_gets_a_tray_that_answers_at_once_whether_or_not_one_shows() {
        let words = Language::of_code("en").expect("en is embedded").strings();
        let tray = Current
            .host(&words)
            .expect("the portal's thread takes the item");
        tray.show(true);
        tray.relabel(&Language::of_code("es").expect("es is embedded").strings());
        tray.show(false);
        let (asks, heard) = channel();
        tray.drain(&asks);
        drop(asks);
        assert_eq!(heard.iter().count(), 0, "nobody clicked");
    }

    #[test]
    fn the_panel_is_offered_the_drawing_in_three_sizes_from_the_smallest() {
        let offered = pictures(Current.drawing());
        let sizes: Vec<_> = offered.iter().map(|(w, h, _)| (*w, *h)).collect();
        assert_eq!(sizes, [(32, 32), (128, 128), (256, 256)]);
        for (width, height, rgba) in offered {
            assert_eq!(rgba.len(), (width * height * 4) as usize);
        }
    }

    #[test]
    fn each_choice_asks_for_its_own_thing() {
        assert_eq!(asked(Chosen::Settings), Asked::Settings);
        assert_eq!(asked(Chosen::Quit), Asked::Quit);
    }

    #[test]
    fn the_choices_are_forwarded_in_the_order_they_came() {
        let (asks, heard) = channel();
        forward([Chosen::Quit, Chosen::Settings, Chosen::Quit], &asks, || {});
        drop(asks);
        assert_eq!(
            heard.iter().collect::<Vec<_>>(),
            [Asked::Quit, Asked::Settings, Asked::Quit]
        );
    }

    #[test]
    fn each_quit_tells_settings_before_the_resident_hears_it_and_settings_alone_does_not() {
        let (asks, heard) = channel();
        let told = Cell::new(0);
        forward([Chosen::Settings], &asks, || told.set(told.get() + 1));
        assert_eq!(told.get(), 0);
        forward([Chosen::Quit], &asks, || {
            assert_eq!(
                heard.try_iter().last(),
                Some(Asked::Settings),
                "not yet heard"
            );
            told.set(told.get() + 1);
        });
        assert_eq!(told.get(), 1);
        assert_eq!(heard.try_recv(), Ok(Asked::Quit));
    }

    #[test]
    fn nobody_listening_stops_the_forwarding_at_the_first_failed_send() {
        let (asks, heard) = channel();
        drop(heard);
        let mut taken = 0;
        forward(
            std::iter::from_fn(|| {
                taken += 1;
                (taken < 5).then_some(Chosen::Settings)
            }),
            &asks,
            || {},
        );
        assert_eq!(taken, 1);
    }
}
