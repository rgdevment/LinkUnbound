//! Where this program keeps things. Under test the folders are the thread's own and go with it:
//! the real ones are the installation of whoever runs the tests.

use linkunbound_core::Store;

#[cfg(not(test))]
pub use linkunbound_core::{data_dir, own_dir};

#[cfg(test)]
pub use scratch::{data_dir, own_dir};

pub fn store() -> Store {
    Store::at(data_dir())
}

#[cfg(test)]
mod scratch {
    use std::path::PathBuf;

    thread_local! {
        static ROOT: tempfile::TempDir = tempfile::tempdir().expect("a scratch folder");
    }

    pub fn data_dir() -> PathBuf {
        ROOT.with(|root| root.path().join("data"))
    }

    pub fn own_dir() -> PathBuf {
        ROOT.with(|root| root.path().join("own"))
    }
}

#[cfg(test)]
mod tests {
    use super::{own_dir, store};

    #[test]
    fn under_test_nothing_is_kept_where_the_installation_keeps_it() {
        let kept = store();
        assert!(!kept.dir().starts_with(linkunbound_core::data_dir()));
        assert!(!own_dir().starts_with(linkunbound_core::own_dir()));
        assert!(kept.dir().starts_with(std::env::temp_dir()));
        assert!(own_dir().starts_with(std::env::temp_dir()));
    }
}
