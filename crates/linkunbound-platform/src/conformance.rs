//! What every system folder and the double answer alike, so neither drifts from the contract.

use crate::{Facts, Folders, Launching, LocalFiles};
use std::path::Path;
use std::process::Command;

pub fn facts<S: Facts>() {
    let suffix = S::EXE_SUFFIX;
    assert!(
        suffix.is_empty() || (suffix.len() > 1 && suffix.starts_with('.')),
        "{suffix:?} is no file suffix"
    );
    assert!(!suffix.contains(['/', '\\']), "{suffix:?} names a folder");
    assert_eq!(S::FALLBACK_FONT, S::FALLBACK_FONT.trim());
}

pub fn folders(system: &impl Folders) {
    if let Some(base) = system.data_base() {
        assert!(base.is_absolute(), "{}", base.display());
        assert!(!base.ends_with("LinkUnbound"), "{}", base.display());
    }
}

pub fn local_files<S: LocalFiles>(system: &S, existing_local_file: &Path) {
    let listed = S::WEB_FILE_EXTENSIONS;
    for (at, extension) in listed.iter().enumerate() {
        assert!(!extension.is_empty(), "an empty extension");
        assert!(!extension.starts_with('.'), "{extension}");
        assert_eq!(*extension, extension.to_ascii_lowercase());
        assert!(!listed[..at].contains(extension), "{extension} twice");
    }

    let local = existing_local_file;
    assert!(local.is_file(), "{}", local.display());
    assert!(system.on_this_machine(local), "{}", local.display());
    let unseen = local.with_file_name("linkunbound-conformance-unseen.html");
    assert!(!unseen.exists());
    assert!(system.on_this_machine(&unseen), "{}", unseen.display());
    for elsewhere in [
        r"\\host\share\page.html",
        "//host/share/page.html",
        "page.html",
    ] {
        assert!(!system.on_this_machine(Path::new(elsewhere)), "{elsewhere}");
    }
    assert!(system.settled(local).is_some_and(|real| real.is_file()));
}

pub fn launching(system: &impl Launching, exits_on_its_own: &str, args: &[String]) {
    let nowhere = std::env::temp_dir()
        .join("linkunbound-conformance-nowhere")
        .join("browser");
    assert!(!nowhere.exists());
    assert!(system.spawn(&nowhere.to_string_lossy(), &[], None).is_err());

    let runnable = exits_on_its_own;
    assert!(system.spawn(runnable, args, None).is_ok(), "{runnable}");
    assert!(
        system.spawn(runnable, args, Some("a-token")).is_ok(),
        "a token never stops the launch"
    );
    let mut command = Command::new(runnable);
    command.args(args);
    system.windowless(&mut command);
    assert_eq!(command.get_program(), runnable);
    assert!(command.get_args().eq(args.iter().map(std::ffi::OsStr::new)));
    let child = command.spawn();
    assert!(child.is_ok(), "{runnable}");
    if let Ok(child) = child {
        system.forget(child);
    }
}

#[cfg(test)]
mod tests {
    use crate::fake::{self, MacLike, OtherLike, Profile, WindowsLike};
    use crate::{Current, Folders};
    use std::path::PathBuf;

    fn scratch(name: &str) -> PathBuf {
        let file = std::env::temp_dir().join(format!(
            "linkunbound-platform-{}-{name}",
            std::process::id()
        ));
        std::fs::write(&file, "<p>hi</p>").expect("a scratch file");
        file
    }

    fn this_test_binary_listing_nothing() -> (String, Vec<String>) {
        let me = std::env::current_exe().expect("the test binary");
        let args = ["--list", "--exact", "no-such-test"].map(str::to_owned);
        (me.to_string_lossy().into_owned(), args.to_vec())
    }

    #[test]
    fn this_system_keeps_its_facts() {
        super::facts::<Current>();
    }

    #[test]
    fn this_system_names_its_data_folder() {
        super::folders(&Current);
    }

    #[test]
    fn this_system_tells_its_own_files() {
        let local = scratch("own.html");
        super::local_files(&Current, &local);
        let _ = std::fs::remove_file(local);
    }

    #[test]
    fn this_system_launches_and_lets_go() {
        let (exe, args) = this_test_binary_listing_nothing();
        super::launching(&Current, &exe, &args);
    }

    fn the_double_keeps_every_contract<P: Profile>(name: &str) {
        super::facts::<fake::System<P>>();
        let silent = fake::System::<P>::new();
        super::folders(&silent);
        assert_eq!(silent.data_base(), None);
        let named = fake::System::<P>::new().with_data_base(std::env::temp_dir());
        super::folders(&named);
        assert_eq!(named.data_base(), Some(std::env::temp_dir()));

        let local = scratch(name);
        let root = local.parent().expect("a folder").to_path_buf();
        super::local_files(&fake::System::<P>::new().with_local_root(root), &local);
        let _ = std::fs::remove_file(local);

        let (exe, args) = this_test_binary_listing_nothing();
        let double = fake::System::<P>::new().with_installed(exe.clone());
        assert_eq!((double.made_windowless(), double.forgotten()), (0, 0));
        super::launching(&double, &exe, &args);
        let asked = double.spawned();
        assert_eq!(asked.len(), 3);
        assert_eq!(asked[1], (exe.clone(), args.clone()));
        assert_eq!(asked[2], (exe, args));
        assert_eq!(
            double.tokens(),
            [None, None, Some("a-token".to_owned())],
            "the double keeps the token it was handed"
        );
        assert_eq!(double.made_windowless(), 1);
        assert_eq!(double.forgotten(), 1);
    }

    #[test]
    fn the_double_keeps_every_contract_as_windows() {
        the_double_keeps_every_contract::<WindowsLike>("windows.html");
    }

    #[test]
    fn the_double_keeps_every_contract_as_macos() {
        the_double_keeps_every_contract::<MacLike>("macos.html");
    }

    #[test]
    fn the_double_keeps_every_contract_as_the_rest() {
        the_double_keeps_every_contract::<OtherLike>("other.html");
    }
}
