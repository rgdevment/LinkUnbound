use crate::platform::{NoTray, Tray};
use linkunbound_core::Strings;
use linkunbound_platform::System;

/// No tray until the StatusNotifierItem host lands here: tabear is reached from its settings.
impl Tray for System {
    const TEMPLATE: bool = false;

    type Host = NoTray;

    fn host(&self, _words: &Strings) -> Option<NoTray> {
        None
    }
}

#[cfg(test)]
mod tests {
    use crate::platform::fake::{self, OtherLike};
    use crate::platform::{COLOUR, Current, Tray};

    #[test]
    fn a_tray_that_takes_no_template_shows_the_icon_in_colour_like_its_double() {
        const { assert!(!<Current as Tray>::TEMPLATE) };
        assert_eq!(
            <Current as Tray>::TEMPLATE,
            <fake::System<OtherLike> as Tray>::TEMPLATE
        );
        assert_eq!(Current.drawing(), COLOUR);
    }
}
