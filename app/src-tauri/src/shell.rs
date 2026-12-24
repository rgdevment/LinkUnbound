use std::sync::atomic::{AtomicBool, Ordering};

use crate::platform::{Current, WindowChrome};
use linkunbound_core::Theme;
use tauri::{AppHandle, Manager, Runtime};

pub const SETTINGS: &str = "settings";
pub const WELCOME: &str = "welcome";

#[must_use]
pub fn dressed_as(theme: Theme) -> Option<tauri::Theme> {
    match theme {
        Theme::System => None,
        Theme::Light => Some(tauri::Theme::Light),
        Theme::Dark => Some(tauri::Theme::Dark),
    }
}

#[must_use]
pub fn ground(theme: Theme) -> Option<tauri::window::Color> {
    match dressed_as(theme)? {
        tauri::Theme::Dark => Some(tauri::window::Color(25, 26, 31, 255)),
        _ => Some(tauri::window::Color(255, 255, 255, 255)),
    }
}

pub fn repaint<R: Runtime>(app: &AppHandle<R>, theme: Theme) {
    for window in [app.get_webview_window(SETTINGS), welcome(app)]
        .into_iter()
        .flatten()
    {
        let _ = window.set_theme(dressed_as(theme));
        let _ = window.set_background_color(ground(theme));
        Current.dress(&window, dressed_as(theme).map(|t| t == tauri::Theme::Dark));
        Current.color_behind_the_page(&window, ground(theme));
    }
}

/// A handle can outlive its window; asking that window is what tells.
fn exists<R: Runtime>(window: &tauri::WebviewWindow<R>) -> bool {
    window.is_visible().is_ok()
}

#[derive(Debug, PartialEq, Eq)]
enum Next {
    Show,
    /// Not before the update under way is done with this process.
    Stay,
    /// Only a new process can have settings again: the next one asked for starts clean.
    Leave,
}

fn next(exists: bool, updating: bool) -> Next {
    match (exists, updating) {
        (true, _) => Next::Show,
        (false, true) => Next::Stay,
        (false, false) => Next::Leave,
    }
}

/// `None` is a window Tauri could not build.
fn can_show<R: Runtime>(app: &AppHandle<R>, settings: Option<&tauri::WebviewWindow<R>>) -> bool {
    let updating = app.state::<crate::Updating>().0.is_held();
    let next = next(settings.is_some_and(exists), updating);
    if next == Next::Leave {
        linkunbound_core::note(
            &linkunbound_core::data_dir(),
            "window",
            "settings could not be created; closing so the next try starts clean",
        );
        app.exit(1);
    }
    next == Next::Show
}

#[must_use]
pub fn is_welcome(label: &str) -> bool {
    label
        .strip_prefix(WELCOME)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('-'))
}

fn welcome<R: Runtime>(app: &AppHandle<R>) -> Option<tauri::WebviewWindow<R>> {
    app.webview_windows()
        .into_values()
        .find(|window| is_welcome(window.label()) && exists(window))
}

/// A label can still be held by a welcome that is gone, so the one built after it needs another.
fn free_welcome(taken: impl Fn(&str) -> bool) -> String {
    let mut label = WELCOME.to_owned();
    let mut count = 1;
    while taken(&label) {
        count += 1;
        label = format!("{WELCOME}-{count}");
    }
    label
}

/// Set while the webview is being built. A second instance's knock, or the global shortcut,
/// arrives inside that build's own message pump — the WebView2 environment is created by
/// pumping messages until it answers — and building again from in there leaves both sides
/// waiting on each other. That is what a double click on the tray icon did: a blank window
/// that never answered, and a second process stuck knocking on it.
static BUILDING: AtomicBool = AtomicBool::new(false);

/// Lets go however the build ends: a panic that unwinds through it would otherwise leave the
/// flag up and no click could ever open the window again.
struct Building;

impl Drop for Building {
    fn drop(&mut self) {
        BUILDING.store(false, Ordering::Release);
    }
}

/// Built on demand: an idle webview costs tens of megabytes and this window is
/// opened rarely. The resident owns the tray, the picker and the notice.
/// The page the command line asks settings to open on, when it asks for one.
#[must_use]
pub fn page_in(args: &[String]) -> Option<&'static str> {
    args.iter()
        .any(|a| a == linkunbound_core::BROWSERS)
        .then_some("browsers")
}

/// `leave` is the token the input asking for it carried, handed on by the resident: an open
/// window covered by another needs it to come up over it.
pub fn open_settings<R: Runtime>(
    app: &AppHandle<R>,
    theme: Theme,
    page: Option<&str>,
    leave: Option<&str>,
) {
    if let Some(window) = app.get_webview_window(SETTINGS) {
        if !can_show(app, Some(&window)) {
            return;
        }
        if let Some(page) = page {
            let _ = window.eval(format!("location.hash = '{page}'"));
        }
        shown(&window);
        let _ = window.unminimize();
        let _ = window.set_focus();
        // A first run's welcome, still unanswered, stays over settings and takes the leave.
        let front = welcome(app)
            .filter(|welcome| welcome.is_visible().unwrap_or(false))
            .unwrap_or(window);
        Current.bring_forward(&front, leave);
        return;
    }
    if BUILDING.swap(true, Ordering::AcqRel) {
        return;
    }
    let _building = Building;
    build_settings(app, theme, page);
}

const LONG_ENOUGH_TO_PAINT: std::time::Duration = std::time::Duration::from_millis(1500);

fn build_settings<R: Runtime>(app: &AppHandle<R>, theme: Theme, page: Option<&str>) {
    let url = page.map_or_else(tauri::WebviewUrl::default, |page| {
        tauri::WebviewUrl::App(format!("index.html#{page}").into())
    });
    let builder = hidden(app, SETTINGS, url, theme)
        .inner_size(780.0, 560.0)
        .min_inner_size(640.0, 480.0)
        .resizable(true)
        // WebView2 keeps the page's own drag and drop for itself while files may be dropped.
        .disable_drag_drop_handler();
    let built = builder.build().ok();
    if !can_show(app, built.as_ref()) {
        return;
    }
    if let Some(window) = built {
        dressed(&window, theme);
        if let Some(welcome) = welcome(app) {
            Current.keep_over(&welcome, &window);
        }
    }
}

/// Over settings on a first run, and again whenever the person asks for it there.
pub fn open_welcome<R: Runtime>(app: &AppHandle<R>, theme: Theme) {
    if BUILDING.swap(true, Ordering::AcqRel) {
        return;
    }
    let _building = Building;
    // Settings failed and the process is on its way out: another webview would only hold it up.
    if !app
        .get_webview_window(SETTINGS)
        .is_some_and(|settings| exists(&settings))
    {
        return;
    }
    if let Some(window) = welcome(app) {
        // Still painting: it shows itself when done, never as a blank sheet.
        if !window.is_visible().unwrap_or(false) {
            return;
        }
        shown(&window);
        let _ = window.unminimize();
        let _ = window.set_focus();
        return;
    }
    let url = tauri::WebviewUrl::App("index.html#welcome".into());
    let label = free_welcome(|label| app.get_webview_window(label).is_some());
    let builder = hidden(app, &label, url, theme)
        .inner_size(600.0, 460.0)
        .resizable(false)
        .maximizable(false)
        .center();
    if let Ok(window) = builder.build() {
        dressed(&window, theme);
        if let Some(settings) = app.get_webview_window(SETTINGS) {
            Current.keep_over(&window, &settings);
        }
    }
}

/// The windows show the app's own pages, or the ones `tauri dev` serves, and nothing else.
fn is_our_page(url: &tauri::Url, dev: Option<&tauri::Url>) -> bool {
    let home = match url.scheme() {
        "tauri" => "localhost",
        "http" | "https" => "tauri.localhost",
        _ => return false,
    };
    (url.host_str() == Some(home) && url.port().is_none())
        || dev.is_some_and(|dev| dev.origin() == url.origin())
}

/// Shown only once the page has painted, so the window never flashes blank.
fn hidden<'a, R: Runtime, M: Manager<R>>(
    app: &'a M,
    label: &str,
    url: tauri::WebviewUrl,
    theme: Theme,
) -> tauri::WebviewWindowBuilder<'a, R, M> {
    let dev = app
        .config()
        .build
        .dev_url
        .clone()
        .filter(|_| tauri::is_dev());
    let builder = tauri::WebviewWindowBuilder::new(app, label, url)
        .title(linkunbound_core::APP_NAME)
        .visible(false)
        .theme(dressed_as(theme))
        .on_navigation(move |url| is_our_page(url, dev.as_ref()))
        .on_new_window(|_, _| tauri::webview::NewWindowResponse::Deny);
    match ground(theme) {
        Some(color) => builder.background_color(color),
        None => builder,
    }
}

fn dressed<R: Runtime>(window: &tauri::WebviewWindow<R>, theme: Theme) {
    Current.dress(window, dressed_as(theme).map(|t| t == tauri::Theme::Dark));
    Current.drop_the_title_icon(window);
    let late = window.clone();
    std::thread::spawn(move || {
        std::thread::sleep(LONG_ENOUGH_TO_PAINT);
        reveal(&late);
    });
}

/// Showing a window writes its styles anew, and on Windows the title's icon comes back with them.
fn shown<R: Runtime>(window: &tauri::WebviewWindow<R>) {
    let _ = window.show();
    Current.drop_the_title_icon(window);
}

#[tauri::command]
pub fn settings_painted(window: tauri::WebviewWindow) {
    reveal(&window);
}

pub fn reveal<R: Runtime>(window: &tauri::WebviewWindow<R>) {
    if window.is_visible().unwrap_or(true) {
        return;
    }
    shown(window);
    let _ = window.set_focus();
    // Settings may paint after the welcome, and must not cover it when it does.
    if window.label() == SETTINGS
        && let Some(welcome) = welcome(window.app_handle())
        && welcome.is_visible().unwrap_or(false)
    {
        let _ = welcome.set_focus();
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Next, SETTINGS, WELCOME, dressed_as, free_welcome, ground, is_our_page, is_welcome, next,
        page_in,
    };

    fn page(said: &str) -> tauri::Url {
        said.parse().expect(said)
    }

    #[test]
    fn the_windows_show_the_pages_of_the_app_and_no_other() {
        for ours in [
            "http://tauri.localhost/",
            "http://tauri.localhost/index.html#browsers",
            "https://tauri.localhost/",
            "tauri://localhost/index.html#welcome",
        ] {
            assert!(is_our_page(&page(ours), None), "{ours}");
        }
        for other in [
            "https://example.test/",
            "http://tauri.localhost.example.test/",
            "http://tauri.localhost@example.test/",
            "http://tauri.localhost:8080/",
            "http://localhost:1420/",
            "tauri://example.test/",
            "file:///C:/Users/ana/page.html",
            "data:text/html,x",
            "about:blank",
        ] {
            assert!(!is_our_page(&page(other), None), "{other}");
        }
    }

    #[test]
    fn a_development_run_shows_the_pages_its_server_has_and_no_other_port() {
        let dev = page("http://localhost:1420");
        assert!(is_our_page(
            &page("http://localhost:1420/#rules"),
            Some(&dev)
        ));
        assert!(!is_our_page(&page("http://localhost:1421/"), Some(&dev)));
        assert!(!is_our_page(&page("https://localhost:1420/"), Some(&dev)));
    }

    #[test]
    fn settings_that_never_came_ends_the_process_unless_an_update_is_using_it() {
        assert_eq!(next(true, false), Next::Show);
        assert_eq!(next(true, true), Next::Show);
        assert_eq!(next(false, true), Next::Stay);
        assert_eq!(next(false, false), Next::Leave);
    }

    /// The runtime cannot be made to fail here, so what is held is that nobody trusts `build`.
    #[test]
    fn settings_is_asked_whether_it_exists_before_it_is_shown_and_after_it_is_built() {
        let source = include_str!("shell.rs");
        let shipped = source.split("#[cfg(test)]").next().expect("the code");
        for (from, guard, before) in [
            (
                "pub fn open_settings",
                "if !can_show(app, Some(&window))",
                "shown(&window)",
            ),
            (
                "fn build_settings",
                "if !can_show(app, built.as_ref())",
                "dressed(&window",
            ),
        ] {
            let body = shipped.split(from).nth(1).expect(from);
            let asked = body.split(before).next().expect(before);
            assert!(asked.contains(guard), "{from}");
        }
    }

    /// No window can be had here, so what is held is that none is shown any other way.
    #[test]
    fn every_window_shown_loses_its_title_icon_again() {
        let source = include_str!("shell.rs");
        let shipped = source.split("#[cfg(test)]").next().expect("the code");
        assert_eq!(shipped.matches(".show()").count(), 1);
        let body = shipped.split("fn shown<").nth(1).expect("shown");
        let body = body.split("\n}").next().expect("its body");
        let (_, after) = body.split_once("window.show()").expect("it shows");
        assert!(after.contains("drop_the_title_icon(window)"));
    }

    #[test]
    fn a_welcome_that_failed_leaves_its_label_and_the_next_one_takes_another() {
        let label = |taken: &[&str]| free_welcome(|one| taken.contains(&one));
        assert_eq!(label(&[SETTINGS]), WELCOME);
        assert_eq!(label(&[SETTINGS, WELCOME]), "welcome-2");
        assert_eq!(label(&[WELCOME, "welcome-2"]), "welcome-3");
        assert!(is_welcome(WELCOME) && is_welcome("welcome-2"));
        assert!(!is_welcome(SETTINGS) && !is_welcome("welcomed"));

        let capabilities = include_str!("../capabilities/default.json");
        assert!(capabilities.contains("\"welcome-*\""));
    }

    /// Both windows are built by `hidden`, so what it sets holds for the two of them.
    #[test]
    fn every_window_is_built_with_its_pages_settled() {
        let source = include_str!("shell.rs");
        let shipped = source.split("#[cfg(test)]").next().expect("the code");
        assert_eq!(shipped.matches("WebviewWindowBuilder::new(").count(), 1);
        assert!(shipped.contains(".on_navigation(move |url| is_our_page("));
        assert!(shipped.contains("NewWindowResponse::Deny"));
    }

    /// Tauri answers a page from elsewhere only when a capability names it under `remote`.
    #[test]
    fn no_capability_reaches_past_the_pages_of_the_app() {
        let capabilities = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("capabilities");
        let mut read = 0;
        for file in std::fs::read_dir(capabilities).expect("the capabilities") {
            let text = std::fs::read_to_string(file.expect("a file").path()).expect("text");
            assert!(!text.contains("\"remote\""), "{text}");
            read += 1;
        }
        assert!(read > 0);
    }

    #[test]
    fn the_picker_can_send_settings_to_the_browsers() {
        let said = |args: &[&str]| args.iter().map(|&a| a.to_owned()).collect::<Vec<_>>();
        assert_eq!(
            page_in(&said(&["settings.exe", "--browsers"])),
            Some("browsers")
        );
        assert_eq!(page_in(&said(&["settings.exe"])), None);
    }
    use linkunbound_core::Theme;

    #[test]
    fn the_title_bar_is_told_the_theme_and_left_alone_for_the_system() {
        assert_eq!(dressed_as(Theme::Dark), Some(tauri::Theme::Dark));
        assert_eq!(dressed_as(Theme::Light), Some(tauri::Theme::Light));
        assert_eq!(dressed_as(Theme::System), None);
    }

    #[test]
    fn the_ground_is_the_color_of_the_theme_and_none_for_the_system() {
        use tauri::window::Color;
        assert_eq!(ground(Theme::Dark), Some(Color(25, 26, 31, 255)));
        assert_eq!(ground(Theme::Light), Some(Color(255, 255, 255, 255)));
        assert_eq!(ground(Theme::System), None);
    }

    #[test]
    fn a_repaint_colors_what_is_behind_the_page_too() {
        let source = include_str!("shell.rs");
        let shipped = source.split("#[cfg(test)]").next().expect("the code");
        let body = shipped.split("pub fn repaint").nth(1).expect("repaint");
        let body = body.split("\n}").next().expect("its end");
        assert!(body.contains("Current.color_behind_the_page(&window, ground(theme));"));
    }

    /// Declaring it would pre-create its webview at startup, which is the tens
    /// of megabytes `open_settings` exists to avoid.
    #[test]
    fn settings_is_not_declared_so_it_stays_built_on_demand() {
        let config = include_str!("../tauri.conf.json");
        assert!(!config.contains(&format!("\"label\": \"{SETTINGS}\"")));
    }

    /// The picker left for the resident; a window still declared here would be
    /// a second one nobody drives.
    /// Two tray clicks would otherwise start two processes, each reconciling the
    /// registry and each claiming the global shortcut.
    #[test]
    fn only_one_settings_process_may_exist() {
        let wiring = include_str!("lib.rs");
        assert!(wiring.contains("builder.plugin(Current.one_copy("));
    }

    #[test]
    fn no_window_is_declared_at_all_any_more() {
        let config = include_str!("../tauri.conf.json");
        assert!(!config.contains("\"label\":"));
    }
}

/// The picker over a sample link, so a look can be seen before it is kept. A resident already
/// running takes the word over its socket; with none, one is started with it.
#[tauri::command]
pub fn picker_preview() {
    if linkunbound_shell::single::hand_over(linkunbound_core::PREVIEW) {
        return;
    }
    let Ok(here) = std::env::current_exe() else {
        return;
    };
    let _ = linkunbound_core::spawn_and_forget(
        std::process::Command::new(linkunbound_core::link_handler(&here))
            .arg(linkunbound_core::PREVIEW),
    );
}
