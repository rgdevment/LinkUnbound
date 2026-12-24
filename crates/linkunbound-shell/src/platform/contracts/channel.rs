use interprocess::local_socket::{ListenerOptions, Name, Stream};
use std::io;
use std::time::Instant;

pub trait Channel {
    /// `()` on Windows, the lock on Unix; `room` gives none when the folder is not this account's.
    type Room;

    fn address(&self) -> String;

    fn named<'a>(&self, socket: &'a str) -> Option<Name<'a>>;

    fn room(&self, socket: &str) -> Option<Self::Room>;

    fn only_this_user<'a>(&self, options: ListenerOptions<'a>) -> Option<ListenerOptions<'a>>;

    fn opened(&self, socket: &str);

    /// Waits for what the other end writes until `until`; `Ok(0)` once it is gone.
    fn read_by(stream: &Stream, into: &mut [u8], until: Instant) -> io::Result<usize>;

    /// `line` is what `handed` spells: the link alone wherever nothing else travels with it.
    fn hand_over_at(&self, socket: &str, line: &str) -> bool;
}
