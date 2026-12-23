//! The double: answers what the test tells it and remembers what it was asked.

use super::{
    AppLifecycle, AppNames, Autostart, Diagnostics, Legacy, Registration, Shop, Updates,
    WindowChrome,
};
use crate::shop::{Shelf, Trouble};
use crate::system::{self, Health, SystemState};
use std::cell::RefCell;
use std::marker::PhantomData;
use std::path::{Path, PathBuf};
use tauri::{App, AppHandle, RunEvent, Runtime, WebviewWindow};

pub use linkunbound_platform::fake::{MacLike, OtherLike, WindowsLike};

const NOT_HERE: &str = "notOnThisPlatform";

pub trait Profile {
    const CHECKS_FOR_A_MOUNT: bool;
    const REGISTERS_ANYWAY: bool;
}

impl Profile for WindowsLike {
    const CHECKS_FOR_A_MOUNT: bool = false;
    const REGISTERS_ANYWAY: bool = true;
}

impl Profile for MacLike {
    const CHECKS_FOR_A_MOUNT: bool = true;
    const REGISTERS_ANYWAY: bool = false;
}

impl Profile for OtherLike {
    const CHECKS_FOR_A_MOUNT: bool = false;
    const REGISTERS_ANYWAY: bool = false;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Named {
    pub key: String,
    pub name: String,
    pub path: String,
}

#[derive(Debug)]
pub struct System<P = OtherLike> {
    supported: bool,
    installer_fails: bool,
    state: RefCell<SystemState>,
    settles: bool,
    legacy: RefCell<Option<system::Legacy>>,
    settled: Option<Shelf>,
    sold_here: bool,
    owner: Option<isize>,
    shelf: Option<Shelf>,
    translated: bool,
    named: Vec<Named>,
    bundles: Vec<PathBuf>,
    asked: RefCell<Vec<String>>,
    profile: PhantomData<P>,
}

impl<P> Default for System<P> {
    fn default() -> Self {
        Self {
            supported: false,
            installer_fails: false,
            state: RefCell::new(SystemState {
                registered: false,
                is_default: false,
                associations: Vec::new(),
                starts_with_system: false,
                startup_is_ours: true,
                health: Health::NotRegistered,
                registered_path: None,
                edge_installed: false,
            }),
            settles: false,
            legacy: RefCell::new(None),
            settled: None,
            sold_here: false,
            owner: None,
            shelf: None,
            translated: false,
            named: Vec::new(),
            bundles: Vec::new(),
            asked: RefCell::new(Vec::new()),
            profile: PhantomData,
        }
    }
}

impl<P> System<P> {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn supported(mut self) -> Self {
        self.supported = true;
        self
    }

    #[must_use]
    pub fn failing_the_installer(mut self) -> Self {
        self.installer_fails = true;
        self
    }

    #[must_use]
    pub fn in_state(self, state: SystemState) -> Self {
        self.state.replace(state);
        self
    }

    #[must_use]
    pub fn settling(mut self) -> Self {
        self.settles = true;
        self
    }

    #[must_use]
    pub fn left_behind(self, legacy: system::Legacy) -> Self {
        self.legacy.replace(Some(legacy));
        self
    }

    #[must_use]
    pub fn sold(mut self, settled: Option<Shelf>, asked: Shelf, owner: Option<isize>) -> Self {
        self.sold_here = true;
        self.settled = settled;
        self.shelf = Some(asked);
        self.owner = owner;
        self
    }

    #[must_use]
    pub fn run_translated(mut self) -> Self {
        self.translated = true;
        self
    }

    #[must_use]
    pub fn naming(mut self, key: &str, name: &str, path: &str) -> Self {
        self.named.push(Named {
            key: key.to_owned(),
            name: name.to_owned(),
            path: path.to_owned(),
        });
        self
    }

    #[must_use]
    pub fn with_bundle(mut self, path: impl Into<PathBuf>) -> Self {
        self.bundles.push(path.into());
        self
    }

    #[must_use]
    pub fn calls(&self) -> Vec<String> {
        self.asked.borrow().clone()
    }

    fn note(&self, what: impl Into<String>) {
        self.asked.borrow_mut().push(what.into());
    }

    fn changed(&self, change: impl FnOnce(&mut SystemState)) -> Result<SystemState, String> {
        if !self.supported {
            return Err(NOT_HERE.to_owned());
        }
        change(&mut self.state.borrow_mut());
        Ok(self.state.borrow().clone())
    }
}

impl<P: Profile> Registration for System<P> {
    fn reconcile(&self) {
        self.note("reconcile");
    }

    fn register_for_the_installer(&self) -> bool {
        self.note("register_for_the_installer");
        !self.installer_fails
    }

    fn is_default(&self) -> bool {
        self.state.borrow().is_default
    }

    fn state(&self) -> SystemState {
        self.state.borrow().clone()
    }

    fn set_registered(&self, enabled: bool) -> Result<SystemState, String> {
        self.changed(|state| state.registered = enabled)
    }

    fn register_anyway(&self) -> Result<SystemState, String> {
        if !P::REGISTERS_ANYWAY {
            return Err(NOT_HERE.to_owned());
        }
        self.changed(|state| state.registered = true)
    }

    fn open_default_apps(&self) -> Result<(), String> {
        self.note("open_default_apps");
        if self.supported {
            Ok(())
        } else {
            Err(NOT_HERE.to_owned())
        }
    }
}

impl<P> Autostart for System<P> {
    fn set_starts_with_system(&self, enabled: bool) -> Result<SystemState, String> {
        self.changed(|state| state.starts_with_system = enabled)
    }
}

impl<P> Legacy for System<P> {
    fn settle(&self) -> bool {
        self.settles
    }

    fn found(&self) -> Option<system::Legacy> {
        self.legacy.borrow().clone()
    }

    fn retire(&self) -> Result<(), String> {
        self.legacy
            .borrow_mut()
            .take()
            .map(|_| ())
            .ok_or_else(|| NOT_HERE.to_owned())
    }

    fn reveal(&self) {
        self.note("reveal");
    }
}

impl<P> Shop for System<P> {
    fn settled(&self) -> Option<Shelf> {
        self.settled.clone()
    }

    fn sold_here(&self) -> bool {
        self.sold_here
    }

    fn owner(&self, _app: &AppHandle) -> Option<isize> {
        self.owner
    }

    fn asked(&self, window: isize, waits: bool) -> Shelf {
        self.note(format!("asked {window} {waits}"));
        self.shelf.clone().unwrap_or(Shelf::Silent)
    }

    fn take(
        &self,
        window: isize,
        mut told: impl FnMut(&'static str, u64) + Send + 'static,
    ) -> Result<(), Trouble> {
        self.note(format!("take {window}"));
        if !self.sold_here {
            return Err(Trouble::Gone);
        }
        told("getting", 0);
        told("installing", 100);
        Ok(())
    }
}

impl<P: Profile> Updates for System<P> {
    const CHECKS_FOR_A_MOUNT: bool = P::CHECKS_FOR_A_MOUNT;

    fn translated(&self) -> bool {
        self.translated
    }

    fn installed<R: Runtime>(
        &self,
        _app: &AppHandle<R>,
        from_the_window: bool,
    ) -> Result<(), String> {
        self.note(format!("installed {from_the_window}"));
        Ok(())
    }
}

impl<P> Diagnostics for System<P> {
    fn desktop(&self) -> Option<PathBuf> {
        None
    }
}

impl<P> AppNames for System<P> {
    fn key_named(&self, said: &str) -> Option<String> {
        self.named
            .iter()
            .find(|one| one.name == said)
            .map(|one| one.key.clone())
    }

    fn name_of(&self, saved: &str) -> Option<String> {
        self.named
            .iter()
            .find(|one| one.key == saved)
            .map(|one| one.name.clone())
    }

    fn path_of(&self, key: &str) -> Option<String> {
        self.named
            .iter()
            .find(|one| one.key == key)
            .map(|one| one.path.clone())
    }

    fn is_bundle(&self, path: &Path) -> bool {
        self.bundles.iter().any(|one| one == path)
    }
}

impl<P> WindowChrome for System<P> {
    fn dress<R: Runtime>(&self, window: &WebviewWindow<R>, dark: Option<bool>) {
        self.note(format!("dress {} {dark:?}", window.label()));
    }

    fn color_behind_the_page<R: Runtime>(
        &self,
        window: &WebviewWindow<R>,
        color: Option<tauri::window::Color>,
    ) {
        self.note(format!(
            "color_behind_the_page {} {color:?}",
            window.label()
        ));
    }

    fn drop_the_title_icon<R: Runtime>(&self, window: &WebviewWindow<R>) {
        self.note(format!("drop_the_title_icon {}", window.label()));
    }

    fn bring_forward<R: Runtime>(&self, window: &WebviewWindow<R>, leave: Option<&str>) {
        self.note(format!("bring_forward {} {leave:?}", window.label()));
    }

    fn keep_over<R: Runtime>(&self, window: &WebviewWindow<R>, under: &WebviewWindow<R>) {
        self.note(format!("keep_over {} {}", window.label(), under.label()));
    }
}

impl<P> AppLifecycle for System<P> {
    fn before_the_window(&self) {
        self.note("before_the_window");
    }

    fn started<R: Runtime>(&self, _app: &AppHandle<R>, errand: bool) {
        self.note(format!("started {errand}"));
    }

    fn built<R: Runtime>(&self, _app: &mut App<R>, errand: bool) {
        self.note(format!("built {errand}"));
    }

    fn ran<R: Runtime>(&self, _app: &AppHandle<R>, _event: &RunEvent) {
        self.note("ran");
    }
}

/// What a system with no store answers, held against the double that was told nothing.
pub fn sells_nothing_like_its_untold_double<P>(system: &impl Shop) {
    let double = System::<P>::new();
    assert_eq!(system.settled(), None);
    assert_eq!(system.settled(), double.settled());
    assert!(!system.sold_here());
    assert_eq!(system.sold_here(), double.sold_here());
    assert_eq!(system.asked(1, true), Shelf::Silent);
    assert_eq!(system.asked(1, true), double.asked(1, true));
    assert_eq!(system.take(1, |_, _| {}), Err(Trouble::Gone));
    assert_eq!(system.take(1, |_, _| {}), double.take(1, |_, _| {}));
}

/// Whether a mount is looked for is the double's to say; being translated is the machine's, so
/// each system's own tests hold it against what the machine answers.
pub fn updates_like_its_double<P: Profile, U: Updates>() {
    assert_eq!(
        U::CHECKS_FOR_A_MOUNT,
        <System<P> as Updates>::CHECKS_FOR_A_MOUNT
    );
}

/// What a system that names apps by their file answers, held against the double told nothing.
pub fn names_nothing_like_its_untold_double<P>(system: &impl AppNames) {
    let double = System::<P>::new();
    assert_eq!(system.key_named("Mail"), None);
    assert_eq!(system.key_named("Mail"), double.key_named("Mail"));
    assert_eq!(system.name_of("mail"), None);
    assert_eq!(system.name_of("mail"), double.name_of("mail"));
    assert_eq!(system.path_of("mail"), None);
    assert_eq!(system.path_of("mail"), double.path_of("mail"));
    let bundle = Path::new("Mail.app");
    assert!(!system.is_bundle(bundle));
    assert_eq!(system.is_bundle(bundle), double.is_bundle(bundle));
}

#[cfg(test)]
mod tests {
    use super::{MacLike, OtherLike, System, WindowsLike};
    use crate::platform::{AppLifecycle, AppNames, Autostart, Legacy, Registration, Shop, Updates};
    use crate::shop::{Shelf, Trouble};
    use crate::system;
    use std::path::Path;
    use std::sync::{Arc, Mutex};

    #[test]
    fn only_macos_checks_for_a_mount() {
        const {
            assert!(<System<MacLike> as Updates>::CHECKS_FOR_A_MOUNT);
            assert!(!<System<WindowsLike> as Updates>::CHECKS_FOR_A_MOUNT);
            assert!(!<System<OtherLike> as Updates>::CHECKS_FOR_A_MOUNT);
        };
    }

    #[test]
    fn where_it_is_not_supported_it_says_so_as_today() {
        let system = System::<OtherLike>::new();
        assert_eq!(
            system.set_registered(true).err().as_deref(),
            Some("notOnThisPlatform")
        );
        assert_eq!(
            system.register_anyway().err().as_deref(),
            Some("notOnThisPlatform")
        );
        assert_eq!(
            system.set_starts_with_system(true).err().as_deref(),
            Some("notOnThisPlatform")
        );
        assert_eq!(
            system.open_default_apps().err().as_deref(),
            Some("notOnThisPlatform")
        );
        assert!(system.register_for_the_installer());
        assert!(!system.state().registered);
        assert!(system.state().startup_is_ours);
        assert!(!system.is_default());
    }

    #[test]
    fn only_windows_registers_anyway_and_the_installer_fails_only_when_told() {
        let mac = System::<MacLike>::new().supported();
        assert_eq!(
            mac.register_anyway().err().as_deref(),
            Some("notOnThisPlatform")
        );
        assert!(mac.set_registered(true).is_ok());
        let windows = System::<WindowsLike>::new().supported();
        assert!(
            windows
                .register_anyway()
                .is_ok_and(|state| state.registered)
        );
        assert!(windows.register_for_the_installer());
        assert!(
            !System::<WindowsLike>::new()
                .failing_the_installer()
                .register_for_the_installer()
        );
    }

    #[test]
    fn a_change_it_supports_is_kept_and_answered() {
        let system = System::<WindowsLike>::new().supported();
        assert!(
            system
                .set_registered(true)
                .is_ok_and(|state| state.registered)
        );
        assert!(
            system
                .set_starts_with_system(true)
                .is_ok_and(|state| state.registered && state.starts_with_system)
        );
        assert!(system.state().starts_with_system);
        system.reconcile();
        assert!(system.open_default_apps().is_ok());
        assert_eq!(system.calls(), ["reconcile", "open_default_apps"]);
    }

    #[test]
    fn what_was_left_behind_is_retired_once() {
        let none = System::<MacLike>::new();
        assert!(none.found().is_none());
        assert!(none.retire().is_err());

        let system = System::<MacLike>::new()
            .settling()
            .left_behind(system::Legacy {
                path: "/Applications/LinkUnbound.app".into(),
                version: Some("1.9.0".into()),
            });
        assert!(system.settle());
        assert_eq!(
            system.found().map(|legacy| legacy.path).as_deref(),
            Some("/Applications/LinkUnbound.app")
        );
        assert!(system.retire().is_ok());
        assert!(system.found().is_none());
        assert!(system.retire().is_err());
        system.reveal();
        assert_eq!(system.calls(), ["reveal"]);
    }

    #[test]
    fn a_shop_that_does_not_sell_here_is_silent_and_gone() {
        let system = System::<OtherLike>::new();
        assert_eq!(Shop::settled(&system), None);
        assert!(!system.sold_here());
        assert_eq!(Shop::asked(&system, 1, false), Shelf::Silent);
        assert_eq!(system.take(1, |_, _| {}), Err(Trouble::Gone));
    }

    #[test]
    fn a_shop_that_sells_here_tells_how_far_it_got() {
        let system =
            System::<WindowsLike>::new().sold(Some(Shelf::Queued), Shelf::Current, Some(3));
        assert_eq!(Shop::settled(&system), Some(Shelf::Queued));
        assert_eq!(Shop::asked(&system, 3, true), Shelf::Current);
        let steps = Arc::new(Mutex::new(Vec::new()));
        let kept = Arc::clone(&steps);
        assert_eq!(
            system.take(3, move |step, far| kept.lock().unwrap().push((step, far))),
            Ok(())
        );
        assert_eq!(
            *steps.lock().unwrap(),
            [("getting", 0), ("installing", 100)]
        );
        assert_eq!(system.calls(), ["asked 3 true", "take 3"]);
    }

    #[test]
    fn an_app_is_named_only_as_it_was_told() {
        let system = System::<MacLike>::new()
            .naming("com.apple.mail", "Mail", "/System/Applications/Mail.app")
            .with_bundle("/System/Applications/Mail.app")
            .run_translated();
        assert_eq!(system.key_named("Mail").as_deref(), Some("com.apple.mail"));
        assert_eq!(system.name_of("com.apple.mail").as_deref(), Some("Mail"));
        assert_eq!(
            system.path_of("com.apple.mail").as_deref(),
            Some("/System/Applications/Mail.app")
        );
        assert_eq!(system.key_named("Notes"), None);
        assert!(system.is_bundle(Path::new("/System/Applications/Mail.app")));
        assert!(!system.is_bundle(Path::new("/System/Applications/Notes.app")));
        assert!(Updates::translated(&system));
        system.before_the_window();
        assert_eq!(system.calls(), ["before_the_window"]);
    }
}
