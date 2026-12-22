//! Where this program keeps things. Under test the folders are the thread's own and go with it:
//! the real ones are the installation of whoever runs the tests.

#[cfg(not(test))]
pub use linkunbound_core::{data_dir, own_dir};

/// Where a build kept its files before they were shared: this one's, and the Store copy's.
#[cfg(not(test))]
pub fn former_dirs() -> Vec<std::path::PathBuf> {
    std::iter::once(own_dir())
        .chain(linkunbound_core::store_dir())
        .collect()
}

#[cfg(test)]
pub use scratch::{data_dir, former_dirs, own_dir};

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

    pub fn former_dirs() -> Vec<PathBuf> {
        vec![own_dir(), ROOT.with(|root| root.path().join("store"))]
    }
}
