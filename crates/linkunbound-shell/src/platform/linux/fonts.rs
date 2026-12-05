use crate::platform::Fonts;
use linkunbound_core::fonts::Family;
use linkunbound_platform::System;

impl Fonts for System {
    fn system(&self) -> Option<String> {
        None
    }

    fn installed(&self, name: &str) -> bool {
        linkunbound_linux::fonts::installed(name)
    }

    fn families(&self) -> Vec<Family> {
        linkunbound_linux::fonts::families()
    }
}

#[cfg(test)]
mod tests {
    use crate::platform::Fonts;
    use linkunbound_platform::System;

    #[test]
    fn no_family_is_known_and_the_system_one_is_left_to_the_fallback() {
        let system = System;
        assert_eq!(system.system(), None);
        assert!(!system.installed("Inter"));
        assert!(system.families().is_empty());
    }
}
