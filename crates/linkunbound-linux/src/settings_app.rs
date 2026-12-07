use std::sync::mpsc::channel;
use std::time::Duration;

use crate::portal::{self, APP_ID};

const INTERFACE: &str = "org.SingleInstance.DBus";
const METHOD: &str = "ExecuteCallback";
const ANSWER_WAIT: Duration = Duration::from_secs(2);

/// Only a running settings owns its single-instance name, so this never starts one.
#[must_use]
pub fn close_settings() -> bool {
    let (answer, answered) = channel();
    let asked = portal::run(move || async move {
        let _ = answer.send(tell(&[linkunbound_core::SETTINGS, linkunbound_core::QUIT]).await);
    });
    asked && answered.recv_timeout(ANSWER_WAIT).unwrap_or(false)
}

async fn tell(args: &[&str]) -> bool {
    let calling = async {
        let bus = zbus::Connection::session().await.ok()?;
        let argv: Vec<String> = args.iter().map(|&one| one.to_owned()).collect();
        bus.call_method(
            Some(bus_name().as_str()),
            object_path().as_str(),
            Some(INTERFACE),
            METHOD,
            &(argv, ""),
        )
        .await
        .ok()
    };
    tokio::time::timeout(ANSWER_WAIT, calling)
        .await
        .ok()
        .flatten()
        .is_some()
}

fn bus_name() -> String {
    format!("{APP_ID}.SingleInstance")
}

fn object_path() -> String {
    format!("/{}", bus_name().replace('.', "/").replace('-', "_"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_and_path_are_the_ones_the_single_instance_serves() {
        assert_eq!(bus_name(), "dev.rgdevment.linkunbound.SingleInstance");
        assert_eq!(object_path(), "/dev/rgdevment/linkunbound/SingleInstance");
    }

    #[test]
    fn with_no_settings_running_nobody_hears_and_nothing_hangs() {
        let started = std::time::Instant::now();
        assert!(!close_settings());
        assert!(started.elapsed() < ANSWER_WAIT * 2);
    }
}
