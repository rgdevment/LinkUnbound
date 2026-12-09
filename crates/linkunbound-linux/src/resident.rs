use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use linkunbound_core::HUSHED;

const REPLACED: &str = " (deleted)";
const LONG_ENOUGH_TO_QUIT: Duration = Duration::from_secs(3);
const ACTIVATION_TOKENS: [&str; 2] = ["XDG_ACTIVATION_TOKEN", "DESKTOP_STARTUP_ID"];

#[must_use]
pub fn runs_replaced(exe: &Path, resident: &Path) -> bool {
    let mut replaced = OsString::from(resident.as_os_str());
    replaced.push(REPLACED);
    exe.as_os_str() == replaced
}

/// After an upgrade the kernel names the running file by the path it was replaced at.
#[must_use]
pub fn as_installed(exe: PathBuf) -> PathBuf {
    match exe.to_str().and_then(|said| said.strip_suffix(REPLACED)) {
        Some(installed) => PathBuf::from(installed),
        None => exe,
    }
}

#[must_use]
pub fn stale_in(proc: &Path, resident: &Path) -> Vec<u32> {
    let Ok(entries) = std::fs::read_dir(proc) else {
        return Vec::new();
    };
    let own = std::process::id();
    entries
        .flatten()
        .filter_map(|entry| {
            let pid: u32 = entry.file_name().to_str()?.parse().ok()?;
            let exe = std::fs::read_link(entry.path().join("exe")).ok()?;
            (pid != own && runs_replaced(&exe, resident)).then_some(pid)
        })
        .collect()
}

fn signal(pid: u32, which: &str) {
    let _ = Command::new("kill")
        .arg(format!("-{which}"))
        .arg(pid.to_string())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

/// A stale resident gives way to the new binary, started in this session alone; another waits for its next login.
#[must_use]
pub fn renew(resident: &Path) -> bool {
    let proc = Path::new("/proc");
    let stale = stale_in(proc, resident);
    if stale.is_empty() || !resident.is_file() {
        return false;
    }
    for pid in stale {
        signal(pid, "TERM");
    }
    let patience = Instant::now() + LONG_ENOUGH_TO_QUIT;
    while !stale_in(proc, resident).is_empty() && Instant::now() < patience {
        std::thread::sleep(Duration::from_millis(50));
    }
    // A copy still holding the socket would take the new one's place and send it away.
    for pid in stale_in(proc, resident) {
        signal(pid, "KILL");
    }
    let mut starting = Command::new(resident);
    starting.arg(HUSHED);
    for token in ACTIVATION_TOKENS {
        starting.env_remove(token);
    }
    linkunbound_core::spawn_and_forget(&mut starting).is_ok()
}

#[cfg(test)]
mod tests {
    use super::{as_installed, runs_replaced, stale_in};
    use std::path::{Path, PathBuf};

    const RESIDENT: &str = "/usr/bin/linkunbound-shell";

    #[test]
    fn only_a_resident_whose_file_was_replaced_is_stale() {
        let resident = Path::new(RESIDENT);
        assert!(runs_replaced(
            Path::new("/usr/bin/linkunbound-shell (deleted)"),
            resident
        ));
        for exe in [
            RESIDENT,
            "/usr/bin/linkunbound-settings (deleted)",
            "/home/ana/LinkUnbound/target/release/linkunbound-shell (deleted)",
            "/usr/bin/linkunbound-shell-old (deleted)",
            "/usr/bin/linkunbound-shell (deleted) (deleted)",
        ] {
            assert!(!runs_replaced(Path::new(exe), resident), "{exe}");
        }
    }

    #[test]
    fn a_replaced_executable_is_read_at_the_path_it_was_installed_at() {
        assert_eq!(
            as_installed(PathBuf::from("/usr/bin/linkunbound-settings (deleted)")),
            PathBuf::from("/usr/bin/linkunbound-settings")
        );
        assert_eq!(
            as_installed(PathBuf::from("/usr/bin/linkunbound-settings")),
            PathBuf::from("/usr/bin/linkunbound-settings")
        );
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "linkunbound-resident-{name}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn process(proc: &Path, pid: &str, exe: &str) {
        let at = proc.join(pid);
        std::fs::create_dir_all(&at).unwrap();
        std::os::unix::fs::symlink(exe, at.join("exe")).unwrap();
    }

    #[test]
    fn only_the_processes_running_the_replaced_resident_are_found() {
        let proc = scratch("proc");
        let replaced = "/usr/bin/linkunbound-shell (deleted)";
        process(&proc, "100", replaced);
        process(&proc, "200", replaced);
        process(&proc, "300", RESIDENT);
        process(&proc, "400", "/usr/bin/linkunbound-settings (deleted)");
        process(&proc, "self", replaced);
        std::fs::create_dir_all(proc.join("500")).unwrap();
        process(&proc, &std::process::id().to_string(), replaced);

        let mut found = stale_in(&proc, Path::new(RESIDENT));
        found.sort_unstable();
        let _ = std::fs::remove_dir_all(&proc);
        assert_eq!(found, vec![100, 200]);
    }

    #[test]
    fn a_proc_that_cannot_be_read_finds_nobody() {
        assert!(stale_in(Path::new("/nowhere/at/all"), Path::new(RESIDENT)).is_empty());
    }
}
