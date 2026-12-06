use std::sync::mpsc::Sender;

use crate::platform::{Asked, Tray, TrayHost};
use crate::tray::image_from_png;
use linkunbound_core::Strings;
use linkunbound_linux::tray::{Chosen, Host};
use linkunbound_platform::System;

impl Tray for System {
    const TEMPLATE: bool = false;

    type Host = Host;

    fn host(&self, words: &Strings) -> Option<Host> {
        let (width, height, rgba) = image_from_png(self.drawing())?;
        Host::put_up(words.tray_settings, words.tray_quit, (width, height, &rgba))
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
        forward(self.chosen(), asks);
    }
}

const fn asked(chosen: Chosen) -> Asked {
    match chosen {
        Chosen::Settings => Asked::Settings,
        Chosen::Quit => Asked::Quit,
    }
}

fn forward(chosen: impl IntoIterator<Item = Chosen>, asks: &Sender<Asked>) {
    for what in chosen {
        if asks.send(asked(what)).is_err() {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{asked, forward};
    use crate::platform::fake::{self, OtherLike};
    use crate::platform::{Asked, COLOUR, Current, Tray};
    use linkunbound_linux::tray::Chosen;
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
    fn each_choice_asks_for_its_own_thing() {
        assert_eq!(asked(Chosen::Settings), Asked::Settings);
        assert_eq!(asked(Chosen::Quit), Asked::Quit);
    }

    #[test]
    fn the_choices_are_forwarded_in_the_order_they_came() {
        let (asks, heard) = channel();
        forward([Chosen::Quit, Chosen::Settings, Chosen::Quit], &asks);
        drop(asks);
        assert_eq!(
            heard.iter().collect::<Vec<_>>(),
            [Asked::Quit, Asked::Settings, Asked::Quit]
        );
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
        );
        assert_eq!(taken, 1);
    }
}
