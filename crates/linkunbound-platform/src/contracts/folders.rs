use std::path::PathBuf;

pub trait Folders {
    /// Without `LinkUnbound` and without the temporary folder: both stay with whoever asks.
    fn data_base(&self) -> Option<PathBuf>;
}
