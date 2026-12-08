//! Where this program keeps things. Under test the folders are the thread's own and go with it:
//! the real ones are the installation of whoever runs the tests.

#[cfg(not(test))]
pub use linkunbound_core::{data_dir, own_dir};

#[cfg(test)]
pub use scratch::{data_dir, own_dir};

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
