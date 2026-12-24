//! Keeps settings to one copy, through the channel the resident already uses.

use std::io::{BufRead, BufReader, Read};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::time::Duration;

use linkunbound_shell::platform::Channel;
use tauri::plugin::{self, TauriPlugin};
use tauri::{AppHandle, Manager, Resource, Runtime};

use crate::folders;
use crate::platform::Current;

/// No longer than the resident's `shell.sock`: where that one fits, this one does.
const NAME: &str = "prefs.sock";
const LONGEST_SOCKET_PATH: usize = 103;

const ATTEMPTS: u32 = 5;
const LONGEST_MESSAGE: u64 = 256 * 1024;
const LONG_ENOUGH_TO_SPEAK: Duration = Duration::from_secs(1);

fn address() -> PathBuf {
    let kept = folders::data_dir().join(NAME);
    if kept.as_os_str().len() <= LONGEST_SOCKET_PATH {
        kept
    } else {
        Path::new(&Channel::address(&Current)).with_file_name(NAME)
    }
}

#[derive(Debug)]
enum Turn {
    First(UnixListener),
    Told,
    /// There is no channel to use: settings opens on its own.
    Alone,
}

fn take_turn(socket: &Path, args: &[String]) -> Turn {
    let at = socket.to_string_lossy();
    let line = serde_json::json!(args).to_string();
    for _ in 0..ATTEMPTS {
        if Channel::hand_over_at(&Current, &at, &line) {
            return Turn::Told;
        }
        let Some(_room) = Channel::room(&Current, &at) else {
            return Turn::Alone;
        };
        // Another copy started at the same time: the next attempt tells it.
        if let Ok(listener) = UnixListener::bind(socket) {
            Channel::opened(&Current, &at);
            return Turn::First(listener);
        }
    }
    Turn::Alone
}

fn listen(listener: UnixListener, told: impl Fn(Vec<String>) + Send + 'static) {
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            match stream {
                Ok(stream) => {
                    if let Some(args) = said_by(stream) {
                        told(args);
                    }
                }
                Err(_) => std::thread::sleep(Duration::from_millis(50)),
            }
        }
    });
}

fn said_by(stream: UnixStream) -> Option<Vec<String>> {
    // Refused once the sender has closed, which leaves nothing to wait for.
    let _ = stream.set_read_timeout(Some(LONG_ENOUGH_TO_SPEAK));
    let mut line = String::new();
    BufReader::new(stream.take(LONGEST_MESSAGE))
        .read_line(&mut line)
        .ok()?;
    serde_json::from_str(&line).ok()
}

/// Tauri drops its resources before it restarts, so the new copy never talks to the one leaving.
struct Held(PathBuf);

impl Resource for Held {}

impl Drop for Held {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

pub fn plugin<R: Runtime>(
    told: impl Fn(&AppHandle<R>, Vec<String>) + Send + 'static,
) -> TauriPlugin<R> {
    plugin::Builder::new("one-copy")
        .setup(move |app, _| {
            let socket = address();
            let args: Vec<String> = std::env::args_os()
                .map(|arg| arg.to_string_lossy().into_owned())
                .collect();
            match take_turn(&socket, &args) {
                Turn::Told => std::process::exit(0),
                Turn::Alone => {}
                Turn::First(listener) => {
                    app.resources_table().add(Held(socket));
                    let app = app.clone();
                    listen(listener, move |args| told(&app, args));
                }
            }
            Ok(())
        })
        .build()
}

#[cfg(test)]
#[path = "../../tests/one_copy.rs"]
mod tests;
