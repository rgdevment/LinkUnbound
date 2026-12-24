use crate::platform::{AppLifecycle, Current};
use crate::{shell, store};
use tauri::plugin::TauriPlugin;
use tauri::{App, AppHandle, RunEvent, Runtime};

impl AppLifecycle for Current {
    fn before_the_window(&self) {
        linkunbound_mac::keep_what_is_typed();
    }

    fn one_copy<R: Runtime>(
        &self,
        told: impl Fn(&AppHandle<R>, Vec<String>) + Send + Sync + 'static,
    ) -> TauriPlugin<R> {
        super::one_copy::plugin(told)
    }

    fn started<R: Runtime>(&self, app: &AppHandle<R>, errand: bool) {
        relay_links((!errand).then(|| app.clone()));
    }

    fn built<R: Runtime>(&self, app: &mut App<R>, errand: bool) {
        if errand {
            app.set_activation_policy(tauri::ActivationPolicy::Prohibited);
        }
    }

    /// A link Launch Services handed over before `relay_links` was listening arrives through tao.
    fn ran<R: Runtime>(&self, _app: &AppHandle<R>, event: &RunEvent) {
        let RunEvent::Opened { urls } = event else {
            return;
        };
        for url in urls {
            match url.scheme() {
                "file" => {
                    if let Ok(path) = url.to_file_path()
                        && let Some(url) = linkunbound_core::local_web_file(&path)
                    {
                        hand_to_the_resident(url);
                    }
                }
                _ => hand_to_the_resident(url.to_string()),
            }
        }
    }
}

fn relay_links<R: Runtime>(window: Option<AppHandle<R>>) {
    use linkunbound_mac::Event;
    let listening = linkunbound_mac::listen(move |event| match event {
        Event::Link(url) => hand_to_the_resident(url),
        Event::Document(path) => {
            if let Some(url) = linkunbound_core::local_web_file(&path) {
                hand_to_the_resident(url);
            }
        }
        Event::Reopened => {
            if let Some(app) = &window {
                shell::open_settings(app, store().prefs().theme, None, None);
            }
        }
        Event::Launched { .. } => {}
    });
    std::mem::forget(listening);
}

fn hand_to_the_resident(url: String) {
    if linkunbound_shell::single::hand_over(&url) {
        return;
    }
    let Ok(here) = std::env::current_exe() else {
        return;
    };
    let _ = linkunbound_core::spawn_and_forget(
        std::process::Command::new(linkunbound_core::link_handler(&here)).arg(url),
    );
}

#[cfg(test)]
mod tests {
    use crate::platform::fake::{self, MacLike};
    use crate::platform::{AppLifecycle, Current};

    fn answers<C: AppLifecycle>() {}

    #[test]
    fn macos_relays_links_on_the_same_surface_as_its_double() {
        answers::<Current>();
        answers::<fake::System<MacLike>>();
    }

    #[test]
    fn what_is_typed_is_kept_before_the_window_is_made() {
        let source = include_str!("app_lifecycle.rs");
        let shipped = source.split("#[cfg(test)]").next().expect("the code");
        let body = shipped
            .split("fn before_the_window")
            .nth(1)
            .expect("the hook");
        let body = body.split("\n    }").next().expect("its end");
        assert!(body.contains("linkunbound_mac::keep_what_is_typed();"));
    }
}
