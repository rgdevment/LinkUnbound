use std::ffi::OsStr;
use std::os::windows::fs::MetadataExt;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use linkunbound_core::home::{self, Flavor, Settled};

const HIDDEN: u32 = 0x2;
const NO_WINDOW: u32 = 0x0800_0000;
const SYSTEM_ACCOUNT: &str = "*S-1-5-18:(OI)(CI)F";

pub fn bring_the_data_home() {
    let Some(new) = linkunbound_core::shared_home() else {
        return;
    };
    let packaged = crate::startup::packaged();
    let old = linkunbound_core::own_dir();
    let store = (!packaged).then(linkunbound_core::store_dir).flatten();
    let sources = home::sources_of(&old, store.as_deref(), packaged);
    let say = |what: &str| linkunbound_core::note(&linkunbound_core::data_dir(), "home", what);
    let settled = home::settle(
        &new,
        &sources,
        Flavor::of(packaged),
        std::time::SystemTime::now(),
        &say,
    );
    match settled {
        Settled::Failed(why) => say(&format!(
            "the data stays where it was this time, it did not move to {}: {why}",
            new.display()
        )),
        Settled::Moved => say(&format!("the data moved to {}", new.display())),
        Settled::Fresh | Settled::AlreadyThere => {}
    }
    if new.is_dir() {
        let fences: Vec<PathBuf> = std::iter::once(old).chain(store).collect();
        home::fence_all(&new, &fences, &say);
    }
}

pub fn tuck_the_home() {
    let Some(new) = linkunbound_core::shared_home().filter(|new| new.is_dir()) else {
        return;
    };
    if let Err(why) = tucked(&new) {
        linkunbound_core::note(
            &new,
            "home",
            &format!("the folder could not be hidden and kept to this account yet: {why}"),
        );
    }
}

fn tucked(home: &Path) -> std::io::Result<()> {
    let marked = home.join(home::TUCKED);
    if !marked.exists() {
        let sid = crate::native::current_user_sid()
            .ok_or_else(|| std::io::Error::other("this account's SID could not be read"))?;
        let mine = format!("*{sid}:(OI)(CI)F");
        ran(
            "icacls.exe",
            &[
                home.as_os_str(),
                "/grant:r".as_ref(),
                mine.as_ref(),
                SYSTEM_ACCOUNT.as_ref(),
            ],
        )?;
        ran("icacls.exe", &[home.as_os_str(), "/inheritance:r".as_ref()])?;
        std::fs::write(&marked, b"")?;
    }
    if std::fs::metadata(home)?.file_attributes() & HIDDEN != 0 {
        return Ok(());
    }
    ran("attrib.exe", &["+h".as_ref(), home.as_os_str()])
}

fn ran(tool: &str, args: &[&OsStr]) -> std::io::Result<()> {
    let system = std::env::var_os("SystemRoot")
        .map(|root| PathBuf::from(root).join("System32"))
        .filter(|at| at.is_dir())
        .ok_or_else(|| std::io::Error::other("System32 was not found"))?;
    let done = Command::new(system.join(tool))
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(NO_WINDOW)
        .status()?;
    if done.success() {
        Ok(())
    } else {
        Err(std::io::Error::other(format!("{tool} ended with {done}")))
    }
}
