use interprocess::local_socket::{ListenerOptions, Name};

pub trait Channel {
    /// `()` on Windows, the lock on Unix; `room` gives none when the folder is not this account's.
    type Room;

    fn address(&self) -> String;

    fn named<'a>(&self, socket: &'a str) -> Option<Name<'a>>;

    fn room(&self, socket: &str) -> Option<Self::Room>;

    fn only_this_user<'a>(&self, options: ListenerOptions<'a>) -> Option<ListenerOptions<'a>>;

    fn opened(&self, socket: &str);

    /// `line` is what `handed` spells: the link alone wherever nothing else travels with it.
    fn hand_over_at(&self, socket: &str, line: &str) -> bool;
}
