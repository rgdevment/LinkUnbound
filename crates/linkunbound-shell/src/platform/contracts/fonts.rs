use linkunbound_core::fonts::Family;

pub trait Fonts {
    fn system(&self) -> Option<String>;

    fn installed(&self, name: &str) -> bool;

    fn families(&self) -> Vec<Family>;
}
