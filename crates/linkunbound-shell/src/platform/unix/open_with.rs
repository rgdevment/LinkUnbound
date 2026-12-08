use crate::opener::Offered;
use crate::platform::OpenWith;
use linkunbound_platform::System;
use std::path::Path;

impl OpenWith for System {
    fn offered(&self, _kind: &str) -> Vec<Offered> {
        Vec::new()
    }

    fn open(&self, _key: &str, _kind: &str, _path: &Path) -> bool {
        false
    }

    fn key_of(&self, exe: &str) -> String {
        exe.to_owned()
    }

    fn is_this_package(&self, _key: &str) -> bool {
        false
    }

    fn app_icon(&self, _source: &str, _id: &str, _dir: &Path, _side: u32) -> Option<String> {
        None
    }
}

#[cfg(test)]
mod tests {
    use crate::platform::OpenWith;
    use linkunbound_platform::System;
    use std::path::Path;

    #[test]
    fn no_app_is_offered_and_none_is_opened() {
        let system = System;
        assert!(system.offered("pdf").is_empty());
        assert!(!system.open("viewer", "pdf", Path::new("page.pdf")));
    }

    #[test]
    fn a_key_stays_as_it_is_and_no_package_or_icon_is_known() {
        let system = System;
        assert_eq!(system.key_of("/usr/bin/viewer"), "/usr/bin/viewer");
        assert!(!system.is_this_package("viewer"));
        assert_eq!(system.package_of("/usr/bin/viewer"), None);
        assert_eq!(
            system.app_icon("src", "app:viewer", Path::new("icons"), 32),
            None
        );
    }
}
