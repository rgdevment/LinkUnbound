use std::path::Path;

use objc2::rc::Retained;
use objc2_app_kit::NSWorkspace;
use objc2_foundation::{NSFileManager, NSString, NSURL};

fn url_of(path: &Path) -> Retained<NSURL> {
    NSURL::fileURLWithPath(&NSString::from_str(&path.display().to_string()))
}

/// To the Trash rather than gone, so a person can still get the old copy back.
pub fn trash(path: &Path) -> Result<(), String> {
    objc2::rc::autoreleasepool(|_| {
        NSFileManager::defaultManager()
            .trashItemAtURL_resultingItemURL_error(&url_of(path), None)
            .map_err(|error| error.localizedDescription().to_string())
    })
}

/// True while some process is running from this bundle, whichever name it was launched under.
#[must_use]
pub fn running_from(bundle: &Path) -> bool {
    objc2::rc::autoreleasepool(|_| {
        let wanted = bundle.display().to_string();
        NSWorkspace::sharedWorkspace()
            .runningApplications()
            .iter()
            .filter_map(|app| app.bundleURL()?.path())
            .any(|at| at.to_string().trim_end_matches('/') == wanted.trim_end_matches('/'))
    })
}

#[cfg(test)]
mod tests {
    use super::{running_from, trash};
    use std::path::Path;

    #[test]
    fn a_folder_nobody_runs_from_is_not_a_running_bundle() {
        assert!(!running_from(Path::new("/nowhere/Nothing.app")));
    }

    #[test]
    fn a_path_that_is_not_there_cannot_be_binned() {
        assert!(trash(Path::new("/nowhere/Nothing.app")).is_err());
    }
}
