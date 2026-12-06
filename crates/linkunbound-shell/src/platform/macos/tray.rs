use crate::platform::tray_icon::TrayIconHost;
use crate::platform::{MENU_BAR_TEMPLATE, Tray};
use linkunbound_core::Strings;
use linkunbound_platform::System;

impl Tray for System {
    const TEMPLATE: bool = true;

    type Host = TrayIconHost;

    fn drawing(&self) -> &'static [u8] {
        MENU_BAR_TEMPLATE
    }

    fn host(&self, words: &Strings) -> Option<TrayIconHost> {
        TrayIconHost::install(words, self.drawing(), Self::TEMPLATE)
    }
}

#[cfg(test)]
mod tests {
    use crate::platform::fake::{self, MacLike};
    use crate::platform::{Current, MENU_BAR_TEMPLATE, Tray};

    #[test]
    fn the_menu_bar_gets_the_template_like_its_double() {
        const { assert!(<Current as Tray>::TEMPLATE) };
        assert_eq!(
            <Current as Tray>::TEMPLATE,
            <fake::System<MacLike> as Tray>::TEMPLATE
        );
        assert_eq!(Current.drawing(), MENU_BAR_TEMPLATE);
    }
}
