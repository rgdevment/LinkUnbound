use crate::platform::Tray;
use linkunbound_platform::System;

impl Tray for System {
    const TEMPLATE: bool = false;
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
