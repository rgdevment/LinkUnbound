use crate::platform::{Arrival, Current, Event};

impl Arrival for Current {
    type Listening = linkunbound_mac::Listening;

    const DECIDES_LATER_ON_A_PLAIN_LAUNCH: bool = true;

    fn listen(&self, on: impl Fn(Event) + 'static) -> Option<Self::Listening> {
        linkunbound_mac::listen(move |event| on(from_launch_services(event)))
    }

    fn is_bundled(&self) -> bool {
        linkunbound_mac::is_bundled()
    }

    fn leave_for_settings(&self) -> Option<String> {
        None
    }

    /// winit activates the app as its loop starts, taking the keyboard from whatever the person typed into.
    fn before_the_first_window(&self) -> Result<(), slint::PlatformError> {
        use slint::winit_030::winit::event_loop::EventLoop;
        use slint::winit_030::winit::platform::macos::EventLoopBuilderExtMacOS;
        let mut builder = EventLoop::<slint::winit_030::SlintEvent>::with_user_event();
        builder.with_activate_ignoring_other_apps(false);
        slint::BackendSelector::new()
            .with_winit_event_loop_builder(builder)
            .select()
    }

    fn comes_back_after_updates(&self) {}

    fn image_base(&self) -> Option<usize> {
        linkunbound_mac::image_base()
    }
}

fn from_launch_services(event: linkunbound_mac::Event) -> Event {
    match event {
        linkunbound_mac::Event::Link(url) => Event::Link(url),
        linkunbound_mac::Event::Document(path) => Event::Document(path),
        linkunbound_mac::Event::Launched { as_login_item } => Event::Launched { as_login_item },
        linkunbound_mac::Event::Reopened => Event::Reopened,
    }
}

#[cfg(test)]
mod tests {
    use super::from_launch_services;
    use crate::platform::fake::{self, MacLike};
    use crate::platform::{Arrival, Current, Event, conformance};
    use std::path::PathBuf;

    #[test]
    fn a_plain_launch_waits_for_launch_services_like_its_double() {
        std::thread::spawn(|| conformance::arrival(&Current, &fake::System::<MacLike>::new()))
            .join()
            .expect("off the main thread nothing listens");
        const { assert!(<Current as Arrival>::DECIDES_LATER_ON_A_PLAIN_LAUNCH) };
        Current.comes_back_after_updates();
    }

    #[test]
    fn each_event_of_launch_services_keeps_what_it_carries() {
        use linkunbound_mac::Event as Sent;
        let page = PathBuf::from("/tmp/page.html");
        for (sent, kept) in [
            (
                Sent::Link("https://a.test/".into()),
                Event::Link("https://a.test/".into()),
            ),
            (Sent::Document(page.clone()), Event::Document(page)),
            (
                Sent::Launched {
                    as_login_item: true,
                },
                Event::Launched {
                    as_login_item: true,
                },
            ),
            (
                Sent::Launched {
                    as_login_item: false,
                },
                Event::Launched {
                    as_login_item: false,
                },
            ),
            (Sent::Reopened, Event::Reopened),
        ] {
            assert_eq!(from_launch_services(sent), kept);
        }
    }
}
