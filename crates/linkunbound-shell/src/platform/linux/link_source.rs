use crate::platform::{Current, LinkSource};
use linkunbound_core::Origin;

impl LinkSource for Current {
    type Watching = ();

    /// Wayland names no front window, so the app the short process found travels with the link.
    const TOLD_BY_THE_SENDER: bool = true;

    fn watch(&self) {}

    /// The resident sees nothing of the click: what arrived with the link is all there is.
    fn clicked_in(&self) -> Option<Origin> {
        None
    }

    fn sent_from(&self) -> Option<Origin> {
        linkunbound_linux::source_app()
    }

    fn program_of(&self, _origin: &Origin) -> Option<String> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sender_is_believed_and_the_resident_sees_nothing() {
        const { assert!(<Current as LinkSource>::TOLD_BY_THE_SENDER) };
        assert_eq!(Current.clicked_in(), None);
        assert_eq!(Current.program_of(&Origin::named("mail")), None);
    }

    #[test]
    fn the_sender_names_the_app_this_process_was_born_in() {
        assert_eq!(Current.sent_from(), linkunbound_linux::source_app());
    }
}
