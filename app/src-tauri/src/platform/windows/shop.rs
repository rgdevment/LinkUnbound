use crate::platform::{Current, Shop};
use crate::shop::{Shelf, Trouble, never_came_back, step};
use tauri::{AppHandle, Manager};
use windows::ApplicationModel::{Package, PackageSignatureKind, PackageVersion};
use windows::Management::Deployment::PackageManager;
use windows::Services::Store::{
    StoreContext, StorePackageUpdateState, StorePackageUpdateStatus, StoreQueueItemExtendedState,
    StoreQueueItemState,
};
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::CoIncrementMTAUsage;
use windows::Win32::UI::Shell::IInitializeWithWindow;
use windows::core::{HSTRING, Interface, Ref};
use windows_future::AsyncOperationProgressHandler;

const PATIENCE: std::time::Duration = std::time::Duration::from_secs(10);
const AGAIN: std::time::Duration = std::time::Duration::from_secs(6);
const UNTIL: std::time::Duration = std::time::Duration::from_secs(75);
const AT_LENGTH: std::time::Duration = std::time::Duration::from_secs(30 * 60);

/// The Store has been known to never answer, which would leave the window waiting for good.
fn apart<T: Send + 'static>(
    how_long: std::time::Duration,
    work: impl FnOnce() -> T + Send + 'static,
) -> Option<T> {
    let (tell, hear) = std::sync::mpsc::sync_channel(1);
    std::thread::spawn(move || {
        let _ = tell.send(work());
    });
    hear.recv_timeout(how_long).ok()
}

fn sold_here() -> bool {
    Package::Current()
        .and_then(|one| one.SignatureKind())
        .is_ok_and(|kind| kind == PackageSignatureKind::Store)
}

fn settled() -> Option<Shelf> {
    if !sold_here() {
        return Some(Shelf::NotSold);
    }
    beside_us().map(Shelf::Landed)
}

fn asked(window: isize, waits: bool) -> Shelf {
    match offers(window) {
        Some(true) => Shelf::Waiting,
        Some(false) if waits => waited_out(window),
        Some(false) => in_its_queue(window),
        None => Shelf::Silent,
    }
}

fn offers(window: isize) -> Option<bool> {
    apart(PATIENCE, move || waiting(window)).and_then(Result::ok)
}

/// Asking wakes the Store's own errand and it answers with the state from before, so a press
/// waits on what that errand leaves behind, watching what costs no rationed look.
fn waited_out(window: isize) -> Shelf {
    let since = std::time::Instant::now();
    while since.elapsed() < UNTIL {
        std::thread::sleep(AGAIN);
        if let Some(version) = beside_us() {
            return Shelf::Landed(version);
        }
        if let Some(Ok(Some(found))) = apart(PATIENCE, move || queued(window)) {
            return found;
        }
    }
    match offers(window) {
        Some(true) => Shelf::Waiting,
        Some(false) => in_its_queue(window),
        None => Shelf::Silent,
    }
}

fn in_its_queue(window: isize) -> Shelf {
    match apart(PATIENCE, move || queued(window)) {
        Some(Ok(Some(found))) => found,
        Some(Ok(None)) => Shelf::Current,
        Some(Err(_)) | None => Shelf::Silent,
    }
}

fn queued(window: isize) -> windows::core::Result<Option<Shelf>> {
    let ours = Package::Current()?.Id()?.FamilyName()?;
    let items = shop(window)?.GetAssociatedStoreQueueItemsAsync()?.join()?;
    for one in 0..items.Size()? {
        let item = items.GetAt(one)?;
        if item.PackageFamilyName().unwrap_or_default() != ours {
            continue;
        }
        let status = item.GetCurrentStatus()?;
        let state = status.PackageInstallState()?;
        if matches!(
            state,
            StoreQueueItemState::Active | StoreQueueItemState::Paused
        ) {
            let reason = status.PackageInstallExtendedState().unwrap_or_default();
            return Ok(Some(of_the_queue(state, reason)));
        }
    }
    Ok(None)
}

fn of_the_queue(state: StoreQueueItemState, reason: StoreQueueItemExtendedState) -> Shelf {
    let waits_for_us = matches!(
        reason,
        StoreQueueItemExtendedState::PausedPackagesInUse
            | StoreQueueItemExtendedState::PausedReadyToInstall
    );
    if state == StoreQueueItemState::Paused && !waits_for_us {
        Shelf::Paused
    } else {
        Shelf::Queued
    }
}

fn beside_us() -> Option<String> {
    let ours = Package::Current().ok()?;
    let family = ours.Id().ok()?.FamilyName().ok()?;
    let mine: semver::Version = numbered(&ours.Id().ok()?.Version().ok()?).parse().ok()?;
    let this_user = HSTRING::new();
    PackageManager::new()
        .ok()?
        .FindPackagesByUserSecurityIdPackageFamilyName(&this_user, &family)
        .ok()?
        .into_iter()
        .filter_map(|one| numbered(&one.Id().ok()?.Version().ok()?).parse().ok())
        .filter(|said: &semver::Version| *said > mine)
        .max()
        .map(|newest| newest.to_string())
}

/// The package an offer names is the one installed here, so its number says nothing of what comes.
fn waiting(window: isize) -> windows::core::Result<bool> {
    let updates = shop(window)?
        .GetAppAndOptionalStorePackageUpdatesAsync()?
        .join()?;
    let ours = Package::Current()?.Id()?.FamilyName()?;
    for one in 0..updates.Size()? {
        if updates.GetAt(one)?.Package()?.Id()?.FamilyName()? == ours {
            return Ok(true);
        }
    }
    Ok(false)
}

fn take(
    window: isize,
    told: impl FnMut(&'static str, u64) + Send + 'static,
) -> Result<(), Trouble> {
    apart(AT_LENGTH, move || taken(window, told)).unwrap_or_else(|| {
        Err(Trouble::Failed(never_came_back(
            &linkunbound_core::Language::chosen(&crate::store().prefs().locale).strings(),
            AT_LENGTH,
        )))
    })
}

fn taken(
    window: isize,
    told: impl FnMut(&'static str, u64) + Send + 'static,
) -> Result<(), Trouble> {
    let shop = shop(window).map_err(sour)?;
    let updates = shop
        .GetAppAndOptionalStorePackageUpdatesAsync()
        .and_then(|asking| asking.join())
        .map_err(sour)?;
    if updates.Size().map_err(sour)? == 0 {
        return Err(Trouble::Gone);
    }

    let asking = shop
        .RequestDownloadAndInstallStorePackageUpdatesAsync(&updates)
        .map_err(sour)?;
    let told = std::sync::Mutex::new(told);
    asking
        .SetProgress(&AsyncOperationProgressHandler::new(
            move |_, far: Ref<'_, StorePackageUpdateStatus>| {
                let (stage, how) = step(far.ok()?.PackageDownloadProgress);
                if let Ok(mut told) = told.lock() {
                    told(stage, how);
                }
                Ok(())
            },
        ))
        .map_err(sour)?;

    // Windows takes the process with it to put the new package in place, so on the ordinary
    // path nothing below this line is ever reached.
    let done = asking.join().map_err(sour)?;
    match done.OverallState().map_err(sour)? {
        StorePackageUpdateState::Completed => Ok(()),
        StorePackageUpdateState::Canceled => Err(Trouble::Stopped),
        other => Err(Trouble::Failed(format!("{other:?}"))),
    }
}

fn shop(window: isize) -> windows::core::Result<StoreContext> {
    apartment();
    let shop = StoreContext::GetDefault()?;
    owned(&shop, window)?;
    Ok(shop)
}

/// The Store raises dialogs of its own and refuses with ERROR_INVALID_WINDOW_HANDLE unless it
/// is told which window owns them.
#[allow(unsafe_code)]
fn owned(shop: &StoreContext, window: isize) -> windows::core::Result<()> {
    let owner: IInitializeWithWindow = shop.cast()?;
    unsafe { owner.Initialize(HWND(window as *mut core::ffi::c_void)) }
}

/// A worker thread of the async runtime belongs to no apartment, and the activation fails there
/// before it begins.
#[allow(unsafe_code)]
fn apartment() {
    static ONCE: std::sync::OnceLock<()> = std::sync::OnceLock::new();
    ONCE.get_or_init(|| unsafe {
        let _ = CoIncrementMTAUsage();
    });
}

/// A package version has four parts and a release has three: the fourth is the store's own
/// rebuild count and would read as a version nobody ever published.
fn numbered(version: &PackageVersion) -> String {
    format!("{}.{}.{}", version.Major, version.Minor, version.Build)
}

fn sour(why: windows::core::Error) -> Trouble {
    Trouble::Failed(why.message())
}

impl Shop for Current {
    fn settled(&self) -> Option<Shelf> {
        settled()
    }

    fn sold_here(&self) -> bool {
        sold_here()
    }

    fn owner(&self, app: &AppHandle) -> Option<isize> {
        app.get_webview_window("settings")
            .or_else(|| app.webview_windows().into_values().next())
            .and_then(|window| window.hwnd().ok())
            .map(|window| window.0 as isize)
    }

    fn asked(&self, window: isize, waits: bool) -> Shelf {
        asked(window, waits)
    }

    fn take(
        &self,
        window: isize,
        told: impl FnMut(&'static str, u64) + Send + 'static,
    ) -> Result<(), Trouble> {
        take(window, told)
    }
}

#[cfg(test)]
mod tests {
    use super::of_the_queue;
    use crate::platform::{Current, Shop};
    use crate::shop::Shelf;
    use windows::Services::Store::{
        StoreQueueItemExtendedState as Reason, StoreQueueItemState as State,
    };

    #[test]
    fn only_what_quitting_linkunbound_will_not_clear_counts_as_paused() {
        for reason in [
            Reason::Paused,
            Reason::PausedLowBattery,
            Reason::PausedWiFiRequired,
        ] {
            assert_eq!(of_the_queue(State::Paused, reason), Shelf::Paused);
        }
        for reason in [Reason::PausedPackagesInUse, Reason::PausedReadyToInstall] {
            assert_eq!(of_the_queue(State::Paused, reason), Shelf::Queued);
        }
        assert_eq!(
            of_the_queue(State::Active, Reason::ActiveDownloading),
            Shelf::Queued
        );
    }

    /// A test machine runs unpackaged, so the Store is never asked and says it did not sell this copy.
    #[test]
    fn a_copy_run_outside_a_package_is_not_the_stores_and_the_store_is_left_alone() {
        assert!(!Current.sold_here());
        assert_eq!(Current.settled(), Some(Shelf::NotSold));
    }
}
