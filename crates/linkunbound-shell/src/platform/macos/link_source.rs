use crate::platform::{Current, LinkSource};
use linkunbound_core::Origin;

impl LinkSource for Current {
    type Watching = linkunbound_mac::Watching;

    const TOLD_BY_THE_SENDER: bool = false;

    fn watch(&self) -> Self::Watching {
        linkunbound_mac::watch_activations()
    }

    fn clicked_in(&self) -> Option<Origin> {
        linkunbound_mac::source_app()
    }

    fn sent_from(&self) -> Option<Origin> {
        None
    }

    fn program_of(&self, _origin: &Origin) -> Option<String> {
        None
    }
}
