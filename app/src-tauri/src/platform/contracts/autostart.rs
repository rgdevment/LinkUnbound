use crate::system::SystemState;

pub trait Autostart {
    /// The state, because whether it starts with the system travels inside it.
    fn set_starts_with_system(&self, enabled: bool) -> Result<SystemState, String>;
}
