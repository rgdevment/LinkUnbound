use crate::system;

pub trait Legacy {
    fn settle(&self) -> bool;

    fn found(&self) -> Option<system::Legacy>;

    fn retire(&self) -> Result<(), String>;

    fn reveal(&self);
}
