use linkunbound_core::Origin;

pub trait LinkSource {
    /// Kept by the caller while the resident runs: macOS only knows who was in front by watching.
    type Watching;

    /// Whether the app named on the channel is believed. Any process of this user can write
    /// there, so only a system that has no other way to know takes the sender's word.
    const TOLD_BY_THE_SENDER: bool;

    fn watch(&self) -> Self::Watching;

    fn clicked_in(&self) -> Option<Origin>;

    /// Asked by the short process the click started, before it hands the link over.
    fn sent_from(&self) -> Option<Origin>;

    fn program_of(&self, origin: &Origin) -> Option<String>;
}
