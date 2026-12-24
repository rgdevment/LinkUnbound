use std::io;
use std::process::{Child, Command};

pub trait Launching {
    /// Fails when `exe` names nothing: nobody waits for what is handed over to fail later.
    /// `token` lets the browser take the front where the compositor asks for one; only Linux
    /// reads it.
    fn spawn(&self, exe: &str, args: &[String], token: Option<&str>) -> io::Result<()>;

    /// Whether this browser can be handed a link and nothing else: no profile, no switch.
    fn takes_only_links(&self, _exe: &str) -> bool {
        false
    }

    fn forget(&self, child: Child);

    fn windowless(&self, command: &mut Command);
}
