use std::path::PathBuf;

/// The macOS crate keeps its own; `macos/` turns it into this one variant by variant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    Link(String),
    Document(PathBuf),
    Launched { as_login_item: bool },
    Reopened,
}

pub trait Arrival {
    type Listening;

    const DECIDES_LATER_ON_A_PLAIN_LAUNCH: bool;

    const INSTALLS_UNATTENDED: bool = true;

    fn listen(&self, on: impl Fn(Event) + 'static) -> Option<Self::Listening>;

    fn is_bundled(&self) -> bool;

    fn before_the_first_window(&self) -> Result<(), slint::PlatformError>;

    fn comes_back_after_updates(&self);

    /// The leave to come to the front that settings is opened with: what the input asking for it
    /// carried, where the system lends one to the process it starts.
    fn leave_for_settings(&self) -> Option<String>;
    fn settles_in(&self) {}

    /// Whether this copy, started with more rights than the desktop has, started again without
    /// them: what it opens would otherwise run with them too.
    fn started_over_on_the_desktop(&self) -> bool {
        false
    }

    /// Whether the other copies would tell this one their links, were it the resident.
    fn may_be_the_resident(&self) -> bool {
        true
    }

    fn on_session_end(&self, _then: fn()) {}

    /// For a platform whose stack walk does not say where the program's image starts.
    fn image_base(&self) -> Option<usize> {
        None
    }
}
