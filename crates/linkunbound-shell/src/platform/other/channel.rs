use crate::platform::unix::channel::{self, Holding};
use crate::platform::{Channel, Current};
use interprocess::local_socket::{ListenerOptions, Name};

impl Channel for Current {
    type Room = Option<Holding>;

    fn address(&self) -> String {
        channel::address()
    }

    fn named<'a>(&self, socket: &'a str) -> Option<Name<'a>> {
        channel::named(socket)
    }

    fn room(&self, socket: &str) -> Option<Self::Room> {
        channel::room(socket)
    }

    fn only_this_user<'a>(&self, options: ListenerOptions<'a>) -> Option<ListenerOptions<'a>> {
        channel::only_this_user(options)
    }

    fn opened(&self, socket: &str) {
        channel::opened(socket);
    }

    fn hand_over_at(&self, socket: &str, url: &str) -> bool {
        channel::hand_over_at(socket, url)
    }
}
