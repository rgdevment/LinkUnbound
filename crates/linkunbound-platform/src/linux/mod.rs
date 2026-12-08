//! Linux on std alone, with the temporary data folder: this crate sits below `linkunbound_linux`.

mod folders;
mod launching;
mod local_files;

use crate::{Facts, System};

impl Facts for System {
    const EXE_SUFFIX: &'static str = "";
    const FALLBACK_FONT: &'static str = "";
    const LOCKS_OPEN_FILES: bool = false;
}

#[cfg(test)]
mod tests {
    use crate::fake::{self, OtherLike};
    use crate::{Facts, System};

    #[test]
    fn the_facts_are_those_linux_gets_today_and_those_of_its_double() {
        assert_eq!(<System as Facts>::EXE_SUFFIX, "");
        assert_eq!(<System as Facts>::FALLBACK_FONT, "");
        const { assert!(!<System as Facts>::LOCKS_OPEN_FILES) };
        assert_eq!(
            <System as Facts>::EXE_SUFFIX,
            <fake::System<OtherLike> as Facts>::EXE_SUFFIX
        );
        assert_eq!(
            <System as Facts>::FALLBACK_FONT,
            <fake::System<OtherLike> as Facts>::FALLBACK_FONT
        );
        assert_eq!(
            <System as Facts>::LOCKS_OPEN_FILES,
            <fake::System<OtherLike> as Facts>::LOCKS_OPEN_FILES
        );
    }
}
