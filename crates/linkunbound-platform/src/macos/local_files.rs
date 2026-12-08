use crate::{BarePaths, LocalFiles, MAC_WEB_FILE_EXTENSIONS, System, unix};
use std::path::{Path, PathBuf};

impl LocalFiles for System {
    const WEB_FILE_EXTENSIONS: &'static [&'static str] = MAC_WEB_FILE_EXTENSIONS;
    const BARE_PATHS: BarePaths = BarePaths::Never;

    fn on_this_machine(&self, path: &Path) -> bool {
        unix::on_this_machine(path)
    }

    fn settled(&self, path: &Path) -> Option<PathBuf> {
        unix::settled(path)
    }
}

#[cfg(test)]
mod tests {
    use crate::fake::{self, MacLike};
    use crate::{BarePaths, LocalFiles, MAC_WEB_FILE_EXTENSIONS, System};

    #[test]
    fn the_lists_are_those_the_bundle_declares() {
        assert_eq!(
            <System as LocalFiles>::WEB_FILE_EXTENSIONS,
            MAC_WEB_FILE_EXTENSIONS
        );
        assert_eq!(<System as LocalFiles>::BARE_PATHS, BarePaths::Never);
        assert_eq!(
            <System as LocalFiles>::WEB_FILE_EXTENSIONS,
            <fake::System<MacLike> as LocalFiles>::WEB_FILE_EXTENSIONS
        );
        assert_eq!(
            <System as LocalFiles>::BARE_PATHS,
            <fake::System<MacLike> as LocalFiles>::BARE_PATHS
        );
    }
}
