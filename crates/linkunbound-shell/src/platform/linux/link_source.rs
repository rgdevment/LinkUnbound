use crate::platform::{Current, LinkSource};
use linkunbound_core::Origin;

impl LinkSource for Current {
    type Watching = ();

    fn watch(&self) {}

    fn clicked_in(&self) -> Option<Origin> {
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
    fn nobody_is_asked_and_nothing_is_found() {
        assert_eq!(Current.clicked_in(), None);
        assert_eq!(Current.program_of(&Origin::named("mail")), None);
    }
}
