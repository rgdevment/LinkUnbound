use crate::{Launching, System};
use std::io;
use std::os::windows::process::CommandExt;
use std::process::{Child, Command};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

impl Launching for System {
    fn spawn(&self, exe: &str, args: &[String], _token: Option<&str>) -> io::Result<()> {
        let child = Command::new(exe).args(args).spawn()?;
        self.forget(child);
        Ok(())
    }

    fn forget(&self, child: Child) {
        drop(child);
    }

    fn windowless(&self, command: &mut Command) {
        command.creation_flags(CREATE_NO_WINDOW);
    }
}
