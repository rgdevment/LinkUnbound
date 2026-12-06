use crate::platform::{Current, LinkSource};
use linkunbound_core::Origin;

impl LinkSource for Current {
    type Watching = ();

    /// Wayland names no front window, so the app the short process found travels with the link.
    const TOLD_BY_THE_SENDER: bool = true;

    fn watch(&self) {}

    fn clicked_in(&self) -> Option<Origin> {
        linkunbound_linux::source_app()
    }

    fn sent_from(&self) -> Option<Origin> {
        None
    }

    fn program_of(&self, _origin: &Origin) -> Option<String> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nobody_is_asked_and_nothing_is_found() {
        const { assert!(<Current as LinkSource>::TOLD_BY_THE_SENDER) };
        assert_eq!(Current.clicked_in(), None);
        assert_eq!(Current.sent_from(), None);
        assert_eq!(Current.program_of(&Origin::named("mail")), None);
    }
}
