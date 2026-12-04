use linkunbound_core::Origin;

pub trait LinkSource {
    /// Kept by the caller while the resident runs: macOS only knows who was in front by watching.
    type Watching;

    fn watch(&self) -> Self::Watching;

    fn clicked_in(&self) -> Option<Origin>;

    fn program_of(&self, origin: &Origin) -> Option<String>;
}
