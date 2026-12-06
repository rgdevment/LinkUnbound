use crate::platform::Tray;
use crate::platform::tray_icon::TrayIconHost;
use linkunbound_core::Strings;
use linkunbound_platform::System;

impl Tray for System {
    const TEMPLATE: bool = false;

    type Host = TrayIconHost;

    fn host(&self, words: &Strings) -> Option<TrayIconHost> {
        TrayIconHost::install(words, self.drawing(), Self::TEMPLATE)
    }
}

#[cfg(test)]
mod tests {
    use crate::platform::fake::{self, WindowsLike};
    use crate::platform::{COLOUR, Current, Tray};

    #[test]
    fn the_taskbar_shows_the_icon_in_colour_like_its_double() {
        const { assert!(!<Current as Tray>::TEMPLATE) };
        assert_eq!(
            <Current as Tray>::TEMPLATE,
            <fake::System<WindowsLike> as Tray>::TEMPLATE
        );
        assert_eq!(Current.drawing(), COLOUR);
    }
}
