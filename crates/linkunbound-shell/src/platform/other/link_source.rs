use crate::platform::{Current, LinkSource};
use linkunbound_core::Origin;

impl LinkSource for Current {
    type Watching = ();

    const TOLD_BY_THE_SENDER: bool = false;

    fn watch(&self) {}

    fn clicked_in(&self) -> Option<Origin> {
        None
    }

    fn sent_from(&self) -> Option<Origin> {
        None
    }

    fn program_of(&self, _origin: &Origin) -> Option<String> {
        None
    }
}
