//! What an install that did not go through leaves written for the resident.

use std::path::Path;

use crate::update;

/// Only an install this process began is this process's to declare dead: a refusal before that —
/// busy, gone, not here — is about somebody else's, still under way. An offer that moved was never
/// downloaded, so the next look is free to go for whatever is offered then.
pub fn told_if_it_failed(
    dir: &Path,
    tried: Option<&str>,
    outcome: Result<(), String>,
) -> Result<(), String> {
    if let (Some(version), Err(why)) = (tried, &outcome)
        && !offer_moved(why)
    {
        update::fail(dir, version);
    }
    outcome
}

fn offer_moved(why: &str) -> bool {
    why == "updateGone" || why.starts_with("updateMoved:")
}

#[cfg(test)]
mod tests {
    use super::told_if_it_failed;
    use crate::update;

    fn scratch(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("linkunbound-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("should create");
        dir
    }

    #[test]
    fn an_install_that_began_and_was_settled_before_its_error_is_written_down_as_failed() {
        let dir = scratch("install-failed");
        update::tell(&dir, &progress_of("9.0.0", "starting"));
        update::settle(&dir);

        let told = told_if_it_failed(&dir, Some("9.0.0"), Err("updateOffline".to_owned()));

        assert_eq!(told, Err("updateOffline".to_owned()));
        assert_eq!(update::progress(&dir), Some(progress_of("9.0.0", "failed")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_offer_that_moved_or_went_leaves_nothing_behind_to_hold_back_the_next_look() {
        let dir = scratch("install-moved");
        for why in ["updateMoved:9.0.1", "updateMoved:9.0.0", "updateGone"] {
            let told = told_if_it_failed(&dir, Some("9.0.0"), Err(why.to_owned()));

            assert_eq!(told, Err(why.to_owned()));
            assert_eq!(update::progress(&dir), None, "{why}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_refusal_or_an_install_that_went_well_leaves_the_progress_of_another_untouched() {
        let dir = scratch("install-untouched");
        update::tell(&dir, &progress_of("8.0.0", "getting"));

        let refused = told_if_it_failed(&dir, None, Err("updateBusy".to_owned()));
        let went_well = told_if_it_failed(&dir, Some("9.0.0"), Ok(()));

        assert_eq!(refused, Err("updateBusy".to_owned()));
        assert_eq!(went_well, Ok(()));
        assert_eq!(
            update::progress(&dir),
            Some(progress_of("8.0.0", "getting"))
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn progress_of(version: &str, stage: &str) -> update::Progress {
        update::Progress {
            version: version.to_owned(),
            stage: stage.to_owned(),
            far: 0,
        }
    }
}
