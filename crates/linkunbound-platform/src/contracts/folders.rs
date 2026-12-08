use std::path::PathBuf;

pub trait Folders {
    /// Without `LinkUnbound` and without the temporary folder: both stay with whoever asks.
    fn data_base(&self) -> Option<PathBuf>;

    /// Where a folder every build shares goes, where `data_base` is a build's own; `None` elsewhere.
    fn shared_base(&self) -> Option<PathBuf> {
        None
    }
}
