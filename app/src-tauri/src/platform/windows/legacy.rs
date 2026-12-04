use crate::platform::Legacy;
use crate::system;
use linkunbound_platform::System;

impl Legacy for System {
    fn settle(&self) -> bool {
        false
    }

    fn found(&self) -> Option<system::Legacy> {
        None
    }

    fn retire(&self) -> Result<(), String> {
        Err("notOnThisPlatform".to_owned())
    }

    fn reveal(&self) {}
}

#[cfg(test)]
mod tests {
    use crate::platform::Legacy;
    use linkunbound_platform::System;

    #[test]
    fn nothing_is_ever_left_behind_here() {
        let system = System;
        assert!(!system.settle());
        assert!(system.found().is_none());
        assert_eq!(system.retire().err().as_deref(), Some("notOnThisPlatform"));
        system.reveal();
    }
}
