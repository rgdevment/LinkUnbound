use std::io;
use std::process::{Child, Command};

pub trait Launching {
    /// Fails when `exe` names nothing: nobody waits for what is handed over to fail later.
    fn spawn(&self, exe: &str, args: &[String]) -> io::Result<()>;

    fn forget(&self, child: Child);

    fn windowless(&self, command: &mut Command);
}
