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

    fn app_icon(&self, _source: &str, _id: &str, _side: u32) -> Option<String> {
        None
    }
}
