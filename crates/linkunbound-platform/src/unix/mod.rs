use std::path::{Path, PathBuf};
use std::process::Child;

pub fn forget(mut child: Child) {
    std::thread::spawn(move || {
        let _ = child.wait();
    });
}

/// Spelled, not by component: `//` is the root by component, so every absolute path starts with it.
pub fn on_this_machine(path: &Path) -> bool {
    path.is_absolute() && !path.to_string_lossy().starts_with("//")
}

pub fn settled(path: &Path) -> Option<PathBuf> {
    std::fs::canonicalize(path).ok()
}

#[cfg(test)]
mod tests {
    use super::{on_this_machine, settled};
    use crate::{Current, Launching};
    use std::path::Path;
    use std::process::Command;
    use std::time::{Duration, Instant};

    #[test]
    fn a_path_of_this_machine_is_told_from_one_on_another() {
        assert!(on_this_machine(Path::new("/tmp/page.html")));
        assert!(on_this_machine(Path::new("/Users/ana/Desktop/page.html")));
        assert!(!on_this_machine(Path::new("//host/share/page.html")));
        assert!(!on_this_machine(Path::new("page.html")));
    }

    #[test]
    fn a_path_is_settled_only_when_it_names_something_and_then_as_the_system_spells_it() {
        assert_eq!(settled(Path::new("/linkunbound-no-such-file")), None);
        assert_eq!(
            settled(&std::env::temp_dir()),
            std::fs::canonicalize(std::env::temp_dir()).ok()
        );
    }

    #[test]
    fn a_child_that_has_exited_is_not_left_as_a_zombie() {
        fn zombies_of(me: &str) -> usize {
            let listed = Command::new("ps")
                .args(["-e", "-o", "ppid=,stat="])
                .output()
                .expect("ps runs");
            String::from_utf8_lossy(&listed.stdout)
                .lines()
                .filter(|line| {
                    let mut parts = line.split_whitespace();
                    parts.next() == Some(me) && parts.next().is_some_and(|s| s.contains('Z'))
                })
                .count()
        }

        fn settles(patience: Duration, done: impl Fn() -> bool) -> bool {
            let started = Instant::now();
            while started.elapsed() < patience {
                if done() {
                    return true;
                }
                std::thread::sleep(Duration::from_millis(25));
            }
            done()
        }

        let mark = std::env::temp_dir().join(format!("linkunbound-forgot-{}", std::process::id()));
        let _ = std::fs::remove_file(&mark);
        Current.forget(
            Command::new("/usr/bin/touch")
                .arg(&mark)
                .spawn()
                .expect("touch runs"),
        );
        for _ in 0..3 {
            Current
                .spawn("/usr/bin/true", &[], None)
                .expect("true runs");
        }
        assert!(
            settles(Duration::from_secs(10), || mark.is_file()),
            "the child never ran"
        );
        let _ = std::fs::remove_file(&mark);

        let me = std::process::id().to_string();
        assert!(
            settles(Duration::from_secs(10), || zombies_of(&me) == 0),
            "{} children left as zombies",
            zombies_of(&me)
        );
    }
}
