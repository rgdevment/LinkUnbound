use crate::system::SystemState;

pub trait Registration {
    fn reconcile(&self);

    fn register_for_the_installer(&self) -> bool;

    fn is_default(&self) -> bool;

    fn state(&self) -> SystemState;

    fn set_registered(&self, enabled: bool) -> Result<SystemState, String>;

    fn register_anyway(&self) -> Result<SystemState, String>;

    fn open_default_apps(&self) -> Result<(), String>;
}
