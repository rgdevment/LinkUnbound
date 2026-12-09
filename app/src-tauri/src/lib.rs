mod about;
mod appearance;
mod apps;
mod bundle;
mod editing;
mod folders;
mod fonts;
#[cfg(test)]
mod ipc_contract;
mod news;
pub mod platform;
mod rules;
mod shell;
mod shop;
mod shortcut;
mod star;
mod system;
mod update;
mod welcome;

use editing::{
    BrowserView, Edit, added, edited, free_id, hidden_in, profile_hidden_in, profiles_ordered_in,
    readable, views, without,
};
use linkunbound_core::{Browser, Language, Preferences, Store, Strings, merge};
use platform::{AppLifecycle, Current, Shop, Updates};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

fn icons_dir() -> std::path::PathBuf {
    folders::data_dir().join("icons")
}

fn icon_data(source: &str, id: &str) -> Option<String> {
    icon_data_in(&icons_dir(), source, id)
}

/// Apart from the browsers' pictures, which the resident sweeps of anything not a browser.
fn app_icons_dir() -> std::path::PathBuf {
    icons_dir().join("apps")
}

fn app_icon_data(program: &str, key: &str) -> Option<String> {
    icon_data_in(&app_icons_dir(), program, key)
}

/// The resident's own picture of the program, at the scale the settings window draws it.
fn icon_data_in(dir: &std::path::Path, source: &str, id: &str) -> Option<String> {
    use base64::Engine;
    use linkunbound_shell::platform::Icons;
    let side = linkunbound_shell::ICON_SIDE * <Current as Icons>::SETTINGS_SCALE;
    let path = Current.icon(source, id, dir, side)?;
    let bytes = std::fs::read(path).ok()?;
    Some(format!(
        "data:image/png;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(bytes)
    ))
}

/// Where the 1.x line kept its files, so an upgrade finds them in place.
fn store() -> Store {
    Store::at(folders::data_dir())
}

/// Detection plus what the user saved, which is the only place the two meet.
fn catalogue() -> Vec<Browser> {
    let saved = store().browsers().map(|c| c.browsers).unwrap_or_default();
    merge(system::browsers(), &saved)
}

#[tauri::command]
fn browsers_list() -> Vec<BrowserView> {
    views(&catalogue())
}

/// Saves the merged catalogue, which is what turns a detected browser into a
/// saved one the moment the user first touches it.
fn keep(browsers: Vec<Browser>) -> Result<Vec<BrowserView>, String> {
    keep_in(&store(), browsers)?;
    Ok(browsers_list())
}

/// Refuses to write when the file cannot be read: going ahead erased every
/// custom browser the moment a switch was touched.
fn keep_in(store: &Store, browsers: Vec<Browser>) -> Result<(), String> {
    let mut config = store.browsers().map_err(|e| e.to_string())?;
    config.browsers = browsers;
    store.save_browsers(&config).map_err(|e| e.to_string())
}

#[tauri::command]
fn browsers_set_hidden(id: String, hidden: bool) -> Result<Vec<BrowserView>, String> {
    keep(hidden_in(catalogue(), &id, hidden)?)
}

#[tauri::command]
fn browsers_set_profile_hidden(
    id: String,
    profile: String,
    hidden: bool,
) -> Result<Vec<BrowserView>, String> {
    keep(profile_hidden_in(catalogue(), &id, &profile, hidden)?)
}

#[tauri::command]
fn browsers_reorder_profiles(
    id: String,
    profiles: Vec<String>,
) -> Result<Vec<BrowserView>, String> {
    keep(profiles_ordered_in(catalogue(), &id, &profiles)?)
}

#[tauri::command]
fn browsers_remove(id: String) -> Result<Vec<BrowserView>, String> {
    keep(without(catalogue(), &id)?)
}

#[tauri::command]
fn browsers_add(edit: Edit) -> Result<Vec<BrowserView>, String> {
    keep(added(catalogue(), edit, readable)?)
}

/// A detected browser can be renamed and given arguments or an icon, the way
/// 1.x allowed, but not moved: the path is what detection found, and a rescan
/// would overwrite anything typed over it.
#[tauri::command]
fn browsers_update(id: String, edit: Edit) -> Result<Vec<BrowserView>, String> {
    keep(edited(catalogue(), &id, edit, readable)?)
}

/// What the bar shows. The plugin reports the size of each chunk rather than the total so far,
/// and a whole it does not know yet is nought rather than everything. Capped, because a server
/// that declares one size and sends another would otherwise put a number like 40000 on screen.
fn far_along(carried: u64, whole: Option<u64>) -> u64 {
    whole.map_or(0, |all| (carried * 100 / all.max(1)).min(100))
}

#[tauri::command]
fn browsers_duplicate(id: String) -> Result<Vec<BrowserView>, String> {
    let words = Language::chosen(&store().prefs().locale).strings();
    keep(duplicated_in(catalogue(), &id, &words)?)
}

/// The copy goes next to what it was copied from: at the end of a long list it reads as a new
/// browser somebody else added rather than as the copy just asked for.
fn duplicated_in(mut all: Vec<Browser>, id: &str, words: &Strings) -> Result<Vec<Browser>, String> {
    let Some(source) = all.iter().find(|b| b.id == id) else {
        return Err("browserGone".to_owned());
    };
    let copy = source.duplicated(free_id(&all), &words.browser_copy_suffix(&source.name));
    let at = all
        .iter()
        .position(|b| b.id == id)
        .map_or(all.len(), |i| i + 1);
    all.insert(at, copy);
    Ok(all)
}

/// The order here is the order of the picker, so moving one is how the user
/// decides which destination sits under the first key.
#[tauri::command]
fn browsers_reorder(ids: Vec<String>) -> Result<Vec<BrowserView>, String> {
    keep(ordered(catalogue(), &ids))
}

/// Anything the caller did not name keeps its place at the end: a browser
/// detected since the screen was drawn must not fall off the list.
fn ordered(mut all: Vec<Browser>, ids: &[String]) -> Vec<Browser> {
    let mut moved: Vec<Browser> = Vec::with_capacity(all.len());
    for id in ids {
        if let Some(at) = all.iter().position(|b| &b.id == id) {
            moved.push(all.remove(at));
        }
    }
    moved.append(&mut all);
    moved
}

#[derive(Serialize)]
struct Rescanned {
    browsers: Vec<BrowserView>,
    added: usize,
    removed: usize,
}

/// Asks the system again and shows what was hidden. Names, arguments, icons and order the person
/// gave a detected browser stay: detection only owns its path and profiles. Counted against what
/// was saved: «done» alone reads the same whether a browser appeared or nothing changed.
#[tauri::command]
fn maintenance_rescan() -> Result<Rescanned, String> {
    let saved = store().browsers().map_err(|e| e.to_string())?.browsers;
    let found = rescanned(system::browsers(), &saved);
    // What was just detected and saved is the list; reading the catalogue again would detect twice.
    keep_in(&store(), found.browsers.clone())?;
    Ok(Rescanned {
        browsers: views(&found.browsers),
        added: found.added,
        removed: found.removed,
    })
}

struct Found {
    browsers: Vec<Browser>,
    added: usize,
    removed: usize,
}

fn rescanned(detected: Vec<Browser>, saved: &[Browser]) -> Found {
    let known = |id: &str| saved.iter().any(|b| b.id == id);
    let removed = saved
        .iter()
        .filter(|b| !b.custom && !detected.iter().any(|d| d.id == b.id))
        .count();
    let mut browsers = merge(detected.clone(), saved);
    // With no detected browser saved, the list on screen was detection itself: nothing is new.
    // Counted on what the list shows: a browser already added by hand is folded in, not new.
    let added = if saved.iter().any(|b| !b.custom) {
        browsers.iter().filter(|b| !known(&b.id)).count()
    } else {
        0
    };
    for browser in browsers.iter_mut().filter(|b| !b.custom) {
        browser.hidden = false;
        browser.hidden_profiles.clear();
        // Detection owns whether a known browser opens privately, and the form hides the field
        // once it has a value: a wrong one could otherwise only be cleared by resetting everything.
        if let Some(known) = detected
            .iter()
            .find(|d| d.id == browser.id)
            .and_then(|d| d.private_flag.clone())
        {
            browser.private_flag = Some(known);
        }
    }
    Found {
        browsers,
        added,
        removed,
    }
}

#[tauri::command]
fn maintenance_reset() -> Result<(), String> {
    let store = store();
    store
        .save_rules(&linkunbound_core::RuleSet::default())
        .map_err(|e| e.to_string())?;
    store
        .save_browsers(&Default::default())
        .map_err(|e| e.to_string())?;
    store.forget_apps_seen();
    Ok(())
}

#[derive(Serialize)]
struct Settings {
    prefs: Preferences,
    shortcut_held: Option<String>,
    shortcut_waits: Option<linkunbound_core::ShortcutWaits>,
    /// Resolved here so `Locale::System` cannot mean two things at once.
    language: &'static str,
    installs_here: bool,
}

fn claim(prefs: &Preferences) -> Settings {
    Settings {
        language: spoken(prefs),
        prefs: prefs.clone(),
        shortcut_held: store().shortcut_held(),
        shortcut_waits: store().shortcut_waits(),
        installs_here: Current::OFFERS_RELEASES
            && Current::UNATTENDED
            && update::self_installs(update::route().route)
            && update::replaces_itself(),
    }
}

#[tauri::command]
fn prefs_get() -> Settings {
    claim(&store().prefs())
}

fn spoken(prefs: &Preferences) -> &'static str {
    Language::chosen(&prefs.locale).code()
}

#[tauri::command]
fn prefs_set(app: AppHandle, prefs: Preferences) -> Result<Settings, String> {
    let mut settled = prefs;
    let mut changed_shortcut = false;
    store()
        .edit_prefs(|kept| {
            changed_shortcut = settled.shortcut.is_some() && settled.shortcut != kept.shortcut;
            // A window opened before the resident moved the file on would otherwise move it back.
            settled.schema_version = kept.schema_version;
            settled.here_since = kept.here_since;
            settled.asked_for_a_star = kept.asked_for_a_star;
            settled.news_seen.clone_from(&kept.news_seen);
            settled.welcomed = kept.welcomed;
            settled.updates_automatically = kept.updates_automatically;
            settled.updates_asked_in.clone_from(&kept.updates_asked_in);
            *kept = settled.clone();
            true
        })
        .map_err(|e| e.to_string())?;
    if changed_shortcut {
        store().ask_for_the_shortcut();
    }
    shell::repaint(&app, settled.theme);
    Ok(claim(&settled))
}

/// Its own call, so a window holding older preferences cannot undo the picker's answer.
#[tauri::command]
fn updates_automatically_set(on: bool) -> Result<Settings, String> {
    store()
        .edit_prefs(|kept| {
            kept.updates_automatically = Some(on);
            true
        })
        .map_err(|e| e.to_string())?;
    Ok(claim(&store().prefs()))
}

/// A page opened the ordinary way goes to the default browser — which, on the one screen that
/// offers this, is a LinkUnbound whose resident is missing. So it goes to the first browser the
/// catalogue has instead, the way a rule would send it.
#[tauri::command(async)]
fn system_open_elsewhere(url: String) -> Result<(), String> {
    // A page of ours, and nothing a browser would read as a switch or a file.
    if !url.starts_with("https://") {
        return Err("ruleValueNotUrl".to_owned());
    }
    let browsers = catalogue();
    let to = linkunbound_core::where_ours_opens(&browsers, store().rules().ok().as_ref(), &url)
        .ok_or_else(|| "browsersNone".to_owned())?;
    linkunbound_core::launch(
        &browsers,
        &to.browser_id,
        to.profile_id.as_deref(),
        to.private,
        &url,
        None,
    )
    .map_err(|e| e.to_string())
}

const HERE: &str = env!("CARGO_PKG_VERSION");

#[tauri::command]
async fn update_ready(
    app: AppHandle,
    pressed: Option<bool>,
) -> Result<Option<update::Ready>, String> {
    let dir = folders::own_dir();
    if !Current::OFFERS_RELEASES {
        update::withdraw(&dir);
        return Ok(None);
    }
    let kept = update::route();
    let mut looked = update::looked(&dir);
    let now = update::now();
    let asked = pressed.unwrap_or(false);

    // A release is out for everyone else while certification still has it from the Store.
    if kept.route == update::Route::Store {
        let was = shop::Memory::of(&looked);
        let window = Current
            .owner(&app)
            .filter(|_| asked || update::shop_due(looked.checked_at, now));
        let Some(window) = window else {
            return Ok(shop::last_said(HERE, &was));
        };
        let verdict = tauri::async_runtime::spawn_blocking(move || shop::look(window, asked, was))
            .await
            .map_err(|why| update_failed(&why))?;
        let told = verdict.settled_into(&mut looked, asked);
        looked.checked_at = Some(now);
        update::keep(&dir, &looked);
        return told.map_err(str::to_owned);
    }

    if !asked && !update::due(looked.checked_at, now) {
        return Ok(update::remembered(
            HERE,
            looked.found_version.as_deref(),
            kept,
            looked.candidates,
        ));
    }

    let manifest = tauri::async_runtime::spawn_blocking(update::fetch)
        .await
        .map_err(|why| update_failed(&why))?;

    // A look that never answered says nothing about whether an update is owed, so what was found
    // before stays where it is.
    let Some(manifest) = manifest else {
        return update::unreached(
            asked,
            HERE,
            looked.found_version.as_deref(),
            kept,
            looked.candidates,
        );
    };

    let seen = update::newer(HERE, &manifest, kept, looked.candidates);
    // The fetch took a while, and the switch may have been flipped in between: what this look
    // owns is what it found, not the choice somebody made while it was out.
    looked.candidates = update::looked(&dir).candidates;
    looked.checked_at = Some(now);
    looked.found_version = seen.as_ref().map(|one| one.version.clone());
    looked.found_route = seen.as_ref().map(|one| one.route.name().to_owned());
    looked.found_installs = seen.as_ref().map(|one| one.installs);
    update::keep(&dir, &looked);
    Ok(seen)
}

/// The store never carries candidates, so a copy kept there is not offered the choice.
#[tauri::command]
fn update_candidates(wants: bool) -> Result<(), String> {
    let dir = folders::own_dir();
    let mut looked = update::looked(&dir);
    looked.candidates = Some(wants);
    // What the old track found is not an offer on the new one.
    looked.checked_at = None;
    looked.found_version = None;
    looked.found_route = None;
    looked.found_installs = None;
    update::keep(&dir, &looked);
    Ok(())
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Underway {
    stage: &'static str,
    far: u64,
}

#[tauri::command]
async fn update_install(app: AppHandle, busy: tauri::State<'_, Updating>) -> Result<(), String> {
    let _held = busy
        .inner()
        .0
        .claim()
        .ok_or_else(|| "updateBusy".to_owned())?;
    install(app, true).await
}

/// The whole of an install, shared by the button in About and the resident's `--update`. What
/// happens along the way is written down for the resident, which watches the file rather than
/// the window: the picker may be the only thing on screen. `from_the_window` decides what comes
/// back afterwards on a platform whose installer leaves this process standing: the window
/// restarts as itself, an errand brings the resident back and goes away.
async fn install(app: AppHandle, from_the_window: bool) -> Result<(), String> {
    let dir = folders::own_dir();
    let started = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let outcome = install_from(app, &dir, from_the_window, &started).await;
    // Only an install this process began is this process's to declare dead: a refusal before
    // that — busy, gone, not here — is about somebody else's, still under way.
    if outcome.is_err() && started.load(std::sync::atomic::Ordering::Acquire) {
        let mut said = update::progress(&dir).unwrap_or_default();
        said.stage = "failed".to_owned();
        update::tell(&dir, &said);
    }
    outcome
}

async fn install_from(
    app: AppHandle,
    dir: &std::path::Path,
    from_the_window: bool,
    started: &std::sync::atomic::AtomicBool,
) -> Result<(), String> {
    if !Current::OFFERS_RELEASES {
        return Err("updateNotHere".to_owned());
    }
    let kept = update::route();
    if kept.route == update::Route::Store {
        return take_from_the_shop(app).await;
    }
    if !update::self_installs(kept.route) || !update::replaces_itself() {
        return Err("updateNotHere".to_owned());
    }

    let looked = update::looked(dir);
    let Some(want) = update::remembered(
        HERE,
        looked.found_version.as_deref(),
        kept,
        looked.candidates,
    )
    .map(|one| one.version) else {
        return Err(moved_on(dir, kept, looked.candidates).await);
    };
    // The claim in `update_install` is this process's; the file is every process's, and a second
    // install over a live one would run two installers. The `starting` the resident wrote is the
    // errand's own and not somebody else's: the window has to respect it, the errand not.
    let taken = update::progress(dir).is_some_and(|one| {
        one.version == want
            && (from_the_window || one.stage != "starting")
            && update::under_way_for(dir, &want)
    });
    if taken {
        return Err("updateBusy".to_owned());
    }

    let progress = |stage: &str, far: u64| {
        update::tell(
            dir,
            &update::Progress {
                version: want.clone(),
                stage: stage.to_owned(),
                far,
            },
        );
    };
    progress("starting", 0);
    started.store(true, std::sync::atomic::Ordering::Release);

    let mut update = offered(&app, &want, None).await?;
    if let Some(signed) = update
        .as_ref()
        .map(|one| one.signature.clone())
        .filter(|signature| linkunbound_core::update::signed_by(signature, update::SPARE_KEY))
    {
        // The feed is read twice; a second answer with another signature is not the one checked.
        update = offered(&app, &want, Some(update::SPARE_KEY)).await?;
        if update.as_ref().is_some_and(|one| one.signature != signed) {
            return Err("updateFailed".to_owned());
        }
    }

    let Some(mut update) = update else {
        return Err(moved_on(dir, kept, looked.candidates).await);
    };

    // The feed names the address the installer comes from, so it is checked against where our
    // releases actually live before a single byte is asked for.
    if !update::ours(update.download_url.as_str(), &want) {
        return Err("updateElsewhere".to_owned());
    }
    // The plugin builds the download with no deadline of its own, and a server that dribbles
    // bytes forever would otherwise be waited on forever.
    update.timeout = Some(std::time::Duration::from_secs(600));

    let telling = app.clone();
    let done = app.clone();
    let getting = progress;
    let installing = progress;
    let mut carried: u64 = 0;
    let mut said = 0;
    let mut told = std::time::Instant::now();
    if !from_the_window {
        // The hook brings the resident back; relaunching this binary would only run the errand
        // again, on the new version, to be told there is nothing left to take.
        update = update.restart_after_install(false);
    }
    let bytes = update
        .download(
            move |chunk, whole| {
                // The callback hands over the length of one chunk, not how much has arrived.
                carried += chunk as u64;
                let far = far_along(carried, whole);
                let moved = far != said;
                if moved {
                    said = far;
                    let _ = telling.emit(
                        "updating",
                        Underway {
                            stage: "getting",
                            far,
                        },
                    );
                }
                // Told once a second whether or not the number moved: a download with no declared
                // size sits at zero for its whole life, and silence is what reads as death.
                if moved || told.elapsed() >= std::time::Duration::from_secs(1) {
                    told = std::time::Instant::now();
                    getting("getting", far);
                }
            },
            // The last thing anyone sees on Windows: the installer takes the process with it and
            // nothing after the install ever runs. On Linux it covers the wait for the password.
            move || {
                let _ = done.emit(
                    "updating",
                    Underway {
                        stage: "installing",
                        far: 100,
                    },
                );
                installing("installing", 100);
            },
        )
        .await
        .map_err(|why| update_failed(&why))?;
    tauri::async_runtime::spawn_blocking(move || Current.install_verified(&update, &bytes))
        .await
        .map_err(|why| update_failed(&why))??;

    // Only a platform whose installer leaves this process standing reaches here. Windows does
    // not: the plugin hands over to the installer and ends the process itself.
    Current.installed(&app, from_the_window)
}

async fn offered(
    app: &AppHandle,
    want: &str,
    key: Option<&str>,
) -> Result<Option<tauri_plugin_updater::Update>, String> {
    use tauri_plugin_updater::UpdaterExt;

    let asked = want.to_owned();
    let mut building = app.updater_builder();
    if let Some(platform) = update::platform(Current.translated()) {
        building = building.target(platform);
    }
    if let Some(key) = key {
        building = building.pubkey(key);
    }
    building
        .endpoints(
            update::feeds_for(want)
                .into_iter()
                .map(str::parse)
                .collect::<Result<Vec<_>, _>>()
                .map_err(|_| "updateFailed".to_owned())?,
        )
        .map_err(|why| update_failed(&why))?
        // Pinned to the version the person was shown, so a feed that moves cannot swap it.
        .version_comparator(move |_, release| release.version.to_string() == asked)
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|why| update_failed(&why))?
        .check()
        .await
        .map_err(|why| update_failed(&why))
}

async fn moved_on(dir: &std::path::Path, kept: update::Kept, wants: Option<bool>) -> String {
    let manifest = tauri::async_runtime::spawn_blocking(update::fetch)
        .await
        .ok()
        .flatten();
    let seen = manifest.and_then(|manifest| update::newer(HERE, &manifest, kept, wants));
    let mut looked = update::looked(dir);
    looked.checked_at = Some(update::now());
    looked.found_version = seen.as_ref().map(|one| one.version.clone());
    looked.found_route = seen.as_ref().map(|one| one.route.name().to_owned());
    looked.found_installs = seen.as_ref().map(|one| one.installs);
    update::keep(dir, &looked);
    update::settle(dir);
    match seen {
        Some(one) => format!("updateMoved:{}", one.version),
        None => "updateGone".to_owned(),
    }
}

/// Windows ends the process to put the new package in place, so the progress left behind is the
/// last thing anyone sees.
async fn take_from_the_shop(app: AppHandle) -> Result<(), String> {
    let window = Current
        .owner(&app)
        .ok_or_else(|| "updateNotHere".to_owned())?;
    let telling = app.clone();
    let taken = tauri::async_runtime::spawn_blocking(move || {
        let mut said: (&'static str, u64) = ("", 0);
        shop::take(window, move |stage, far| {
            if said != (stage, far) {
                said = (stage, far);
                let _ = telling.emit("updating", Underway { stage, far });
            }
        })
    })
    .await
    .map_err(|why| update_failed(&why))?;

    match taken {
        Ok(()) => Ok(()),
        Err(shop::Trouble::Gone) => Err("updateGone".to_owned()),
        Err(shop::Trouble::Stopped) => Err("updateStopped".to_owned()),
        Err(shop::Trouble::Failed(why)) => Err(update_failed(&why)),
    }
}

/// What Settings reads as `updateFailed`, in its own language; the technical detail rides behind
/// the colon for a log and never reaches the sentence.
fn update_failed(why: &dyn std::fmt::Display) -> String {
    format!("updateFailed:{why}")
}

/// A second press while the first is still downloading would run two installs over each other.
#[derive(Default)]
struct Updating(OneAtATime);

#[derive(Default)]
struct OneAtATime(std::sync::atomic::AtomicBool);

impl OneAtATime {
    fn is_held(&self) -> bool {
        self.0.load(std::sync::atomic::Ordering::Acquire)
    }

    fn claim(&self) -> Option<Releasing<'_>> {
        use std::sync::atomic::Ordering;
        self.0
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_ok()
            .then(|| Releasing(&self.0))
    }
}

struct Releasing<'a>(&'a std::sync::atomic::AtomicBool);

impl Drop for Releasing<'_> {
    fn drop(&mut self) {
        self.0.store(false, std::sync::atomic::Ordering::Release);
    }
}

/// Work the resident sends this binary to do with no window: it has the updater and the network
/// code, and the resident has neither.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Errand {
    /// Ask the feed, within the usual interval, and write down what it said.
    Look,
    /// Take the update already written down.
    Update,
}

/// The resident quit and tells settings to go with it; only `--quit` itself says so.
fn quits(args: &[String]) -> bool {
    args.iter().any(|one| one == linkunbound_core::QUIT)
}

/// An update being installed finishes on its own and relaunches: leaving now would cut it short.
fn quit_with_the_resident<R: tauri::Runtime>(app: &tauri::AppHandle<R>) {
    if !app.state::<Updating>().0.is_held() {
        app.exit(0);
    }
}

fn errand_in(args: &[String]) -> Option<Errand> {
    args.iter().find_map(|one| match one.as_str() {
        "--look" => Some(Errand::Look),
        "--update" => Some(Errand::Update),
        _ => None,
    })
}

/// The installer no longer closes the other build's window, which would take these and answer 0.
fn asked_by_the_installer(args: &[String]) -> bool {
    args.iter()
        .any(|a| a == "--register" || a == "--unregister")
}

fn run_errand(app: AppHandle, errand: Errand) {
    // A link that arrives while the errand runs is Launch Services' to give to any process of
    // the bundle; this one passes it on and answers to nothing else.
    Current.started(&app, true);
    tauri::async_runtime::spawn(async move {
        match errand {
            // A copy the Store keeps is asked about by the window, which has the Store's ear;
            // asked here, with no window, the manifest would answer for a package it did not sell.
            Errand::Look if update::route().route == update::Route::Store => {}
            Errand::Look => {
                let _ = update_ready(app.clone(), None).await;
            }
            Errand::Update => {
                let _ = install(app.clone(), false).await;
            }
        }
        app.exit(0);
    });
}

pub fn run() {
    linkunbound_core::journal::keep(folders::data_dir, linkunbound_core::journal::Role::Settings);
    linkunbound_core::capture::catch_panics(|| {
        linkunbound_shell::platform::Arrival::image_base(&linkunbound_shell::platform::Current)
    });
    linkunbound_core::capture::listen_to_libraries();
    Current.before_the_window();
    let args: Vec<String> = std::env::args_os()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    let errand = errand_in(&args);

    // Before anything is claimed, so a copy that hands over to the renamed bundle leaves no
    // single-instance lock behind. An errand is mid-task and leaves the bundle where it is.
    if errand.is_none() && platform::Legacy::settle(&platform::Current) {
        return;
    }

    let builder = tauri::Builder::default()
        .manage(Updating::default())
        .invoke_handler(tauri::generate_handler![
            rules::rules_list,
            rules::rules_add,
            rules::rules_apps,
            rules::rules_edit,
            rules::rules_remove,
            rules::rules_retarget,
            rules::rules_probe,
            rules::apps_seen,
            browsers_list,
            apps::apps_list,
            apps::apps_set_chosen,
            browsers_set_hidden,
            browsers_set_profile_hidden,
            browsers_reorder_profiles,
            browsers_remove,
            browsers_add,
            browsers_update,
            browsers_duplicate,
            browsers_reorder,
            maintenance_rescan,
            maintenance_reset,
            about::report_text,
            about::report_copy,
            about::report_save,
            prefs_get,
            prefs_set,
            shortcut::prefs_shortcut_confirm,
            updates_automatically_set,
            fonts::fonts_list,
            appearance::appearance_get,
            appearance::appearance_set,
            appearance::appearance_reset,
            shell::picker_preview,
            system::system_state,
            system::system_is_default,
            system::system_legacy,
            system::system_retire_legacy,
            system::system_reveal_legacy,
            system::system_set_registered,
            system::system_set_startup,
            system::system_open_default_apps,
            system::system_repair,
            system::system_register_anyway,
            system_open_elsewhere,
            bundle::bundle_reinstall,
            about::about,
            about::notices,
            news::news,
            news::news_seen,
            shell::settings_painted,
            update_ready,
            update_install,
            update_candidates,
            star::star_due,
            star::star_done,
            welcome::welcome_show,
            welcome::welcome_close,
            welcome::welcome_try,
            welcome::welcome_tried
        ])
        .manage(welcome::Trying::default())
        .on_window_event(welcome::on_closed)
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build());

    let builder = if errand.is_some() || asked_by_the_installer(&args) {
        builder
    } else {
        builder.plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            if quits(&args) {
                quit_with_the_resident(app);
                return;
            }
            shell::open_settings(
                app,
                store().prefs().theme,
                shell::page_in(&args),
                linkunbound_core::activation_token_in(&args),
            );
        }))
    };

    let mut built = builder
        .setup(move |app| {
            if let Some(errand) = errand {
                run_errand(app.handle().clone(), errand);
                return Ok(());
            }

            // Nothing was open for the resident to close: this copy started only to be told so.
            if quits(&args) {
                app.handle().exit(0);
                return Ok(());
            }

            // The uninstaller hands the registration back before taking the binary away, so this
            // runs instead of the reconcile, never after it.
            if args.iter().any(|a| a == "--unregister") {
                let _ = platform::Registration::set_registered(&platform::Current, false);
                app.handle().exit(0);
                return Ok(());
            }

            if args.iter().any(|a| a == "--register") {
                let done = platform::Registration::register_for_the_installer(&platform::Current);
                app.handle().exit(i32::from(!done));
                return Ok(());
            }

            platform::Registration::reconcile(&platform::Current);
            let welcoming = welcome::due();
            news::raise(app.handle(), welcoming);
            Current.started(app.handle(), false);
            let theme = store().prefs().theme;
            // Starting anew, GTK reads the leave off the environment the resident set.
            shell::open_settings(app.handle(), theme, shell::page_in(&args), None);
            if welcoming {
                shell::open_welcome(app.handle(), theme);
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("tauri failed to start");
    // On a Mac a process becomes the active application as it starts, window or no window: an
    // errand would take the keyboard from whatever was in front and hide the picker that sent
    // it. Prohibited is decided before that happens, which is why the app is built first.
    Current.built(&mut built, errand.is_some());
    built.run(|app, event| match &event {
        // Closing the window mid-download took the download with it and left the resident
        // reading a progress that stopped arriving.
        tauri::RunEvent::ExitRequested {
            api, code: None, ..
        } if app.state::<Updating>().0.is_held() => {
            api.prevent_exit();
        }
        _ => Current.ran(app, &event),
    });
}

#[cfg(test)]
mod tests {
    use super::{
        Edit, Errand, Store, added, asked_by_the_installer, duplicated_in, edited, errand_in,
        far_along, free_id, hidden_in, keep_in, ordered, quits, readable, rescanned, spoken,
        without,
    };
    use crate::editing::seen;
    use linkunbound_core::{Language, Locale, Preferences, Profile};

    /// The resident's errands are told apart from a launch that wants the window, and from each
    /// other; a stray word in the arguments is not one.
    #[test]
    fn an_errand_is_read_off_the_arguments_and_nothing_else_is() {
        let args = |list: &[&str]| list.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
        assert_eq!(
            errand_in(&args(&["settings.exe", "--look"])),
            Some(Errand::Look)
        );
        assert_eq!(
            errand_in(&args(&["settings.exe", "--update"])),
            Some(Errand::Update)
        );
        assert_eq!(errand_in(&args(&["settings.exe"])), None);
        assert_eq!(errand_in(&args(&["settings.exe", "--register"])), None);
        assert_eq!(
            errand_in(&args(&["settings.exe", "update"])),
            None,
            "not a flag"
        );
    }

    /// Only the resident's own word closes settings; a page or an errand never does.
    #[test]
    fn quitting_is_read_off_the_arguments_and_nothing_else_quits() {
        let args = |list: &[&str]| list.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
        assert!(quits(&args(&[
            "linkunbound-settings",
            linkunbound_core::QUIT
        ])));
        assert!(!quits(&args(&["linkunbound-settings"])));
        assert!(!quits(&args(&["linkunbound-settings", "--browsers"])));
        assert!(!quits(&args(&["linkunbound-settings", "quit"])));
    }

    /// The installer's flags are read anywhere in the arguments, whole, and nothing else passes for them.
    #[test]
    fn the_installer_is_known_by_its_two_flags_alone() {
        let args = |list: &[&str]| list.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
        assert!(asked_by_the_installer(&args(&[
            "settings.exe",
            "--register"
        ])));
        assert!(asked_by_the_installer(&args(&[
            "settings.exe",
            "--unregister"
        ])));
        assert!(asked_by_the_installer(&args(&[
            "--register",
            "settings.exe"
        ])));
        assert!(asked_by_the_installer(&args(&[
            "settings.exe",
            "--hushed",
            "--unregister"
        ])));
        assert!(!asked_by_the_installer(&args(&[])));
        assert!(!asked_by_the_installer(&args(&["settings.exe"])));
        assert!(!asked_by_the_installer(&args(&["settings.exe", "--look"])));
        assert!(!asked_by_the_installer(&args(&[
            "settings.exe",
            "https://example.com/register"
        ])));
        assert!(!asked_by_the_installer(&args(&[
            "settings.exe",
            "--registered"
        ])));
        assert!(!asked_by_the_installer(&args(&[
            "settings.exe",
            "--register=1"
        ])));
        assert!(!asked_by_the_installer(&args(&[
            "settings.exe",
            "register"
        ])));
    }

    /// A copy that lands at the end of a long list reads as a browser somebody else added, and
    /// the person who just pressed «duplicate» goes looking for it.
    #[test]
    fn a_copy_lands_next_to_what_it_was_copied_from() {
        let all = vec![detected("a"), detected("b"), detected("c")];
        let english = Language::of_code("en").expect("en is embedded").strings();

        let done = duplicated_in(all.clone(), "b", &english).expect("b is there");
        assert_eq!(
            done.iter().map(|b| b.id.as_str()).collect::<Vec<_>>(),
            vec!["a", "b", "custom-1", "c"]
        );
        assert_eq!(done[2].name, "Google Chrome (copy)");

        let done = duplicated_in(all.clone(), "c", &english).expect("c is there");
        assert_eq!(done.last().expect("a copy").id, "custom-1");
        assert_eq!(done.len(), 4);

        assert_eq!(
            duplicated_in(all, "nothing-like-it", &english).unwrap_err(),
            "browserGone"
        );
    }

    /// The bar reads out of this, and an installer whose size the server never declared is the
    /// ordinary case rather than a fault.
    #[test]
    fn the_bar_reads_what_has_arrived_against_what_was_promised() {
        assert_eq!(far_along(0, Some(1_000)), 0);
        assert_eq!(far_along(500, Some(1_000)), 50);
        assert_eq!(far_along(1_000, Some(1_000)), 100);
        assert_eq!(
            far_along(400, None),
            0,
            "a size nobody declared is nought, not everything"
        );
        assert_eq!(
            far_along(400, Some(0)),
            100,
            "a size declared as zero neither divides by it nor overflows the bar"
        );
        assert_eq!(
            far_along(1_500, Some(1_000)),
            100,
            "more than was promised is still a full bar"
        );
    }
    /// The form hands over whatever was typed, and an empty box arrives as an empty string rather
    /// than as nothing. Kept as it comes, the browser claims a private window it cannot open and
    /// an icon that is not there.
    #[test]
    fn a_box_left_empty_is_nothing_rather_than_an_empty_value() {
        let all = added(
            Vec::new(),
            Edit {
                name: "Roto".to_owned(),
                exe: r"C:\Apps\roto.exe".to_owned(),
                args: String::new(),
                private_flag: Some(String::new()),
                icon_path: Some(String::new()),
                keys: [(String::new(), " ".to_owned())].into(),
            },
            |_| true,
        )
        .expect("the path is there");

        assert_eq!(all[0].private_flag, None);
        assert_eq!(all[0].icon_path, None);
        assert!(
            all[0].keys.is_empty(),
            "an empty key box leaves the row to the defaults"
        );
        assert!(all[0].custom, "one somebody added is theirs to edit");
        assert!(!all[0].hidden);
    }

    /// A browser whose path names nothing is a row that fails only when somebody clicks it, by
    /// which time they are looking at a link that went nowhere.
    #[test]
    fn a_path_with_no_program_at_it_is_refused_before_it_is_saved() {
        let said = added(
            Vec::new(),
            Edit {
                name: "Roto".to_owned(),
                exe: r"C:\nope.exe".to_owned(),
                args: String::new(),
                private_flag: None,
                icon_path: None,
                keys: Default::default(),
            },
            |_| false,
        );

        assert_eq!(said.unwrap_err(), "browserNoProgram");
    }

    /// What is typed is a command line, so the quoted parts stay together.
    #[test]
    fn the_arguments_are_read_as_a_command_line() {
        let all = added(
            Vec::new(),
            Edit {
                name: "Chrome".to_owned(),
                exe: r"C:\Apps\chrome.exe".to_owned(),
                args: r#"--new-window --user-data-dir="C:\My Data""#.to_owned(),
                private_flag: Some("--incognito".to_owned()),
                icon_path: None,
                keys: Default::default(),
            },
            |_| true,
        )
        .expect("the path is there");

        assert_eq!(
            all[0].extra_args,
            vec![
                "--new-window".to_owned(),
                r"--user-data-dir=C:\My Data".to_owned()
            ]
        );
        assert_eq!(all[0].private_flag.as_deref(), Some("--incognito"));
    }

    /// A directory is not a program, and the form accepts one as readily as a path.
    #[test]
    fn only_a_file_counts_as_a_program_to_run() {
        let dir = std::env::temp_dir().join("lu-readable");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a place to write");
        let file = dir.join("browser.exe");
        std::fs::write(&file, b"not really a program").expect("written");

        assert!(readable(&file.to_string_lossy()));
        assert!(
            !readable(&dir.to_string_lossy()),
            "a directory is not a program"
        );
        assert!(!readable(&dir.join("gone.exe").to_string_lossy()));

        let bundle = dir.join("Browser.app");
        std::fs::create_dir_all(bundle.join("Contents")).expect("a bundle");
        assert!(
            !readable(&bundle.to_string_lossy()),
            "a folder called .app with nothing inside is not an application"
        );
        std::fs::write(bundle.join("Contents").join("Info.plist"), b"<plist/>").expect("a plist");
        assert_eq!(
            readable(&bundle.to_string_lossy()),
            cfg!(target_os = "macos"),
            "a bundle is a program on a Mac and a folder anywhere else"
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    pub(crate) fn detected(id: &str) -> linkunbound_core::Browser {
        linkunbound_core::Browser {
            id: id.to_owned(),
            name: "Google Chrome".to_owned(),
            exe: "chrome.exe".to_owned(),
            profiles: vec![Profile {
                id: "Default".to_owned(),
                name: "Personal".to_owned(),
                args: Vec::new(),
            }],
            extra_args: Vec::new(),
            private_flag: Some("--incognito".to_owned()),
            icon_path: None,
            custom: false,
            hidden: false,
            keys: Default::default(),
            hidden_profiles: Default::default(),
            profile_order: Default::default(),
        }
    }

    #[test]
    fn a_detected_browser_is_not_reported_as_one_the_user_added() {
        let view = seen(&detected("chrome"), Default::default());
        assert!(!view.custom);
        assert_eq!(view.profiles, 1);
        assert_eq!(
            view.profile_names,
            vec![("Default".to_owned(), "Personal".to_owned())],
            "named, so a rule can be pointed at one profile"
        );
        assert!(view.private, "it declares a private switch");

        let mine = seen(&custom("custom-1"), Default::default());
        assert!(mine.custom);
        assert!(!mine.private);
    }

    /// `Locale::System` must mean the same in both windows, so it is decided
    /// here rather than in each webview.
    #[test]
    fn the_language_handed_to_the_screen_obeys_the_explicit_choice() {
        let spanish = Preferences {
            locale: Locale::Code("es".to_owned()),
            ..Preferences::default()
        };
        let english = Preferences {
            locale: Locale::Code("en".to_owned()),
            ..Preferences::default()
        };
        assert_eq!(spoken(&spanish), "es");
        assert_eq!(spoken(&english), "en");
    }

    fn scratch(name: &str) -> std::path::PathBuf {
        let dir =
            std::env::temp_dir().join(format!("linkunbound-cmd-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("should create");
        dir
    }

    /// `SCHEMA_VERSION` exists so a newer file is recognised rather than parsed.
    /// Writing over it anyway erases the fields this version cannot read.
    #[test]
    fn a_file_this_version_cannot_read_is_not_written_over() {
        let dir = scratch("unreadable");
        let store = Store::at(&dir);
        std::fs::write(
            dir.join("browsers.json"),
            r#"{"schema_version": 99, "browsers": []}"#,
        )
        .expect("should write");

        let before = std::fs::read(dir.join("browsers.json")).expect("should read");
        assert!(keep_in(&store, vec![custom("custom-1")]).is_err());
        assert_eq!(
            std::fs::read(dir.join("browsers.json")).expect("should read"),
            before,
            "the file must be left exactly as it was"
        );
    }

    /// Forgetting every detected entry would take the name, arguments, icon and
    /// place the person had given each one. Only what was hidden comes back.
    #[test]
    fn a_rescan_shows_what_was_hidden_and_keeps_everything_else_the_person_set() {
        let mut chrome = detected("chrome");
        chrome.name = "Work".to_owned();
        chrome.extra_args = vec!["--new-window".to_owned()];
        chrome.hidden = true;
        let saved = vec![
            detected("firefox"),
            chrome,
            custom("custom-1"),
            detected("gone"),
        ];

        let found = rescanned(
            vec![detected("chrome"), detected("firefox"), detected("brave")],
            &saved,
        );

        let ids: Vec<&str> = found.browsers.iter().map(|b| b.id.as_str()).collect();
        assert_eq!(
            ids,
            ["firefox", "chrome", "custom-1", "brave"],
            "order is kept"
        );
        let chrome = &found.browsers[1];
        assert_eq!(chrome.name, "Work");
        assert_eq!(chrome.extra_args, ["--new-window"]);
        assert!(!chrome.hidden);
        assert_eq!((found.added, found.removed), (1, 1));

        let first = rescanned(vec![detected("chrome"), detected("firefox")], &[]);
        assert_eq!(
            (first.added, first.removed),
            (0, 0),
            "nothing saved, nothing new"
        );
        let (mut mine, mut store) = (custom("custom-1"), detected("store"));
        (mine.exe, store.exe) = ("C:/Apps/s.exe".to_owned(), r"C:\Apps\s.exe".to_owned());
        let folded = rescanned(vec![detected("chrome"), store], &[detected("chrome"), mine]);
        assert_eq!(
            (folded.browsers.len(), folded.added),
            (2, 0),
            "added by hand"
        );

        let only_mine = rescanned(vec![detected("chrome")], &[custom("custom-1")]);
        assert_eq!(
            only_mine.added, 0,
            "only my own browsers saved, nothing detected"
        );

        let mut typed = detected("chrome");
        typed.private_flag = Some("--private".to_owned());
        let fixed = rescanned(vec![detected("chrome")], &[typed]);
        assert_eq!(
            fixed.browsers[0].private_flag.as_deref(),
            Some("--incognito")
        );

        let mut unknown = detected("comet");
        unknown.private_flag = None;
        let mut mine = detected("comet");
        mine.private_flag = Some("--incognito".to_owned());
        let kept = rescanned(vec![unknown], &[mine]);
        assert_eq!(
            kept.browsers[0].private_flag.as_deref(),
            Some("--incognito"),
            "what detection does not know stays as the person typed it"
        );
    }

    #[test]
    fn a_rescan_keeps_the_order_of_the_profiles_the_person_set() {
        let profile = |id: &str| Profile {
            id: id.to_owned(),
            name: id.to_owned(),
            args: Vec::new(),
        };
        let mut chrome = detected("chrome");
        chrome.profiles = vec![profile("Alpha"), profile("Beta")];
        let mut saved = chrome.clone();
        saved.profile_order = vec!["Beta".to_owned(), "Alpha".to_owned()];

        let found = rescanned(vec![chrome], &[saved]);

        assert_eq!(found.browsers[0].profile_order, ["Beta", "Alpha"]);
        let ids: Vec<&str> = found.browsers[0]
            .profiles
            .iter()
            .map(|p| p.id.as_str())
            .collect();
        assert_eq!(ids, ["Beta", "Alpha"]);
    }

    fn edit_of(name: &str, exe: &str) -> Edit {
        Edit {
            name: name.to_owned(),
            exe: exe.to_owned(),
            args: "--new-window".to_owned(),
            private_flag: Some(String::new()),
            icon_path: None,
            keys: Default::default(),
        }
    }

    /// Detection owns the path of what it found: a rescan would put it back, so
    /// letting it be typed over promises an edit that does not survive.
    #[test]
    fn only_a_browser_the_user_added_may_move_its_path() {
        let all = vec![detected("chrome"), custom("custom-1")];

        let touched = edited(
            all.clone(),
            "chrome",
            edit_of("Trabajo", "moved.exe"),
            |_| true,
        )
        .expect("a detected browser may still be renamed");
        assert_eq!(touched[0].name, "Trabajo");
        assert_eq!(touched[0].exe, "chrome.exe", "but not moved");
        assert_eq!(
            touched[0].private_flag.as_deref(),
            Some("--incognito"),
            "nor its private flag: detection knows how it opens privately, and the form does \
             not offer the field"
        );

        let odd = vec![linkunbound_core::Browser {
            exe: "C:/Orion/orion.exe".to_owned(),
            private_flag: None,
            ..detected("orion")
        }];
        let told = edited(odd, "orion", edit_of("Orion", "moved.exe"), |_| true)
            .expect("a detected browser of a family detection does not know");
        assert_eq!(
            told[0].private_flag, None,
            "the empty switch is honoured, since the flag was the person's to say"
        );

        let mine = edited(all, "custom-1", edit_of("Mío", "other.exe"), |_| true)
            .expect("one the user added may move");
        assert_eq!(mine[1].exe, "other.exe");
        assert_eq!(
            mine[1].private_flag, None,
            "an empty switch on a browser the user added clears it rather than saving a blank"
        );
    }

    #[test]
    fn an_edit_pointing_nowhere_is_refused_before_it_is_saved() {
        let all = vec![custom("custom-1")];
        assert!(
            edited(
                all.clone(),
                "custom-1",
                edit_of("Mío", "ghost.exe"),
                |_| false
            )
            .is_err()
        );
        assert!(edited(all, "gone", edit_of("Mío", "x.exe"), |_| true).is_err());
    }

    /// Removing a detected browser would last until the next scan, so the screen
    /// offers hiding instead and the command refuses.
    #[test]
    fn a_detected_browser_cannot_be_removed_only_hidden() {
        let all = vec![detected("chrome"), custom("custom-1")];

        assert!(without(all.clone(), "chrome").is_err());

        let hidden = hidden_in(all.clone(), "chrome", true).expect("hiding is allowed");
        assert!(hidden[0].hidden);
        let shown = hidden_in(hidden, "chrome", false).expect("and so is showing it again");
        assert!(!shown[0].hidden, "the switch has to work both ways");

        let gone = without(all, "custom-1").expect("one the user added may go");
        assert_eq!(gone.len(), 1);
        assert_eq!(gone[0].id, "chrome");
    }

    #[test]
    fn hiding_something_that_is_not_there_says_so() {
        assert!(hidden_in(vec![detected("chrome")], "brave", true).is_err());
    }

    /// The order decides which browser sits under the first key of the picker.
    /// Anything the screen did not know about keeps its place at the end.
    #[test]
    fn reordering_keeps_what_the_caller_never_named() {
        let all = vec![detected("chrome"), custom("custom-1"), detected("firefox")];
        let asked = vec!["custom-1".to_owned(), "chrome".to_owned()];

        let moved = ordered(all, &asked);
        let ids: Vec<&str> = moved.iter().map(|b| b.id.as_str()).collect();
        assert_eq!(
            ids,
            ["custom-1", "chrome", "firefox"],
            "the unnamed one survives at the end rather than falling off"
        );
    }

    fn custom(id: &str) -> linkunbound_core::Browser {
        linkunbound_core::Browser {
            id: id.to_owned(),
            name: id.to_owned(),
            exe: "x.exe".to_owned(),
            profiles: Vec::new(),
            extra_args: Vec::new(),
            private_flag: None,
            icon_path: None,
            custom: true,
            hidden: false,
            keys: Default::default(),
            hidden_profiles: Default::default(),
            profile_order: Default::default(),
        }
    }

    /// Reusing a number a live entry holds would make an edit rename the other.
    #[test]
    fn a_new_entry_never_takes_an_id_another_one_already_holds() {
        let mut all = vec![custom("custom-1"), custom("custom-3")];
        assert_eq!(free_id(&all), "custom-2");
        all.push(custom("custom-2"));
        assert_eq!(free_id(&all), "custom-4");
    }

    #[test]
    fn the_first_added_browser_starts_the_numbering() {
        assert_eq!(free_id(&[]), "custom-1");
    }
}
