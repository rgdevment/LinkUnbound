use crate::bundle::{self, Plan};
use crate::system;
use std::path::Path;

pub trait Legacy {
    fn settle(&self) -> bool;

    fn found(&self) -> Option<system::Legacy>;

    fn retire(&self) -> Result<(), String>;

    fn reveal(&self);

    /// What a copy living in this bundle does with it: one decision wherever a bundle is found.
    fn plan(&self, bundle: &Path) -> Plan {
        bundle::plan(bundle)
    }

    /// The command that opens the bundle under its new name once this copy has let go.
    fn reopening(&self, named: &Path) -> Vec<String> {
        bundle::reopening(named)
    }
}
