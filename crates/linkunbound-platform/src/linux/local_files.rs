use crate::{LocalFiles, System, unix};
use std::path::{Path, PathBuf};

impl LocalFiles for System {
    const WEB_FILE_EXTENSIONS: &'static [&'static str] = &[];
    const BARE_DRIVE_PATHS: bool = false;

    fn on_this_machine(&self, path: &Path) -> bool {
        unix::on_this_machine(path)
    }

    fn settled(&self, path: &Path) -> Option<PathBuf> {
        unix::settled(path)
    }
}

#[cfg(test)]
mod tests {
    use crate::fake::{self, OtherLike};
    use crate::{LocalFiles, System};

    #[test]
    fn no_document_opens_like_the_double() {
        assert!(<System as LocalFiles>::WEB_FILE_EXTENSIONS.is_empty());
        const { assert!(!<System as LocalFiles>::BARE_DRIVE_PATHS) };
        assert_eq!(
            <System as LocalFiles>::WEB_FILE_EXTENSIONS,
            <fake::System<OtherLike> as LocalFiles>::WEB_FILE_EXTENSIONS
        );
        assert_eq!(
            <System as LocalFiles>::BARE_DRIVE_PATHS,
            <fake::System<OtherLike> as LocalFiles>::BARE_DRIVE_PATHS
        );
    }
}
