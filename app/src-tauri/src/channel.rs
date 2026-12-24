use crate::platform::{Current, Updates};
use crate::{feed, update};
use tauri::AppHandle;

pub async fn vouched_offer(
    app: &AppHandle,
    want: &str,
    still_asking: impl Fn(),
) -> Result<Option<tauri_plugin_updater::Update>, String> {
    let own = crate::store().prefs().update_source;
    let kept = linkunbound_core::update::vouched(&crate::folders::own_dir());
    let sources = feed::sources(own.as_deref(), &kept.feeds, feed::signed());
    let began = std::time::Instant::now();
    let mut heard = Vec::new();
    let mut refused = None;
    for (base, channel) in feed::channels(&update::feeds_for(want), &sources) {
        if feed::out_of_time(began, &base) {
            continue;
        }
        still_asking();
        let (asking, wanting) = (base.clone(), want.to_owned());
        let said = tauri::async_runtime::spawn_blocking(move || {
            feed::vouched_channel(&asking, channel, &wanting)
        })
        .await
        .map_err(|why| crate::update_failed(&why))?;
        let feed::Channel::Offers(signed) = said else {
            heard.push(said);
            continue;
        };
        let taken = match format!("{base}{channel}").parse::<url::Url>() {
            Ok(endpoint) => taken_from(app, want, &endpoint).await,
            Err(_) => Err("updateFailed".to_owned()),
        };
        match taken {
            Ok(Some(one)) if one.raw_json == signed => return Ok(Some(one)),
            Err(why) => refused = Some(why),
            Ok(_) => {}
        }
        heard.push(feed::Channel::Unsigned);
    }
    feed::gone_or_failed(&heard)
        .map(|()| None)
        .map_err(|why| refused.unwrap_or_else(|| why.to_owned()))
}

async fn taken_from(
    app: &AppHandle,
    want: &str,
    endpoint: &url::Url,
) -> Result<Option<tauri_plugin_updater::Update>, String> {
    let update = offered(app, want, None, endpoint).await?;
    let Some(signed) = update
        .as_ref()
        .map(|one| one.signature.clone())
        .filter(|signature| linkunbound_core::update::signed_by(signature, update::SPARE_KEY))
    else {
        return Ok(update);
    };
    // The feed is read twice; a second answer with another signature is not the one checked.
    let again = offered(app, want, Some(update::SPARE_KEY), endpoint).await?;
    if again.as_ref().is_some_and(|one| one.signature != signed) {
        return Err("updateFailed".to_owned());
    }
    Ok(again)
}

async fn offered(
    app: &AppHandle,
    want: &str,
    key: Option<&str>,
    endpoint: &url::Url,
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
        .endpoints(vec![endpoint.clone()])
        .map_err(|why| crate::update_failed(&why))?
        // Pinned to the version the person was shown, so a feed that moves cannot swap it.
        .version_comparator(move |_, release| release.version.to_string() == asked)
        .timeout(std::time::Duration::from_secs(30))
        // The download keeps this client's setting, and not the timeout above.
        .configure_client(|client| update::gives_up_on_silence(client, update::STALLED))
        .build()
        .map_err(|why| crate::update_failed(&why))?
        .check()
        .await
        .map_err(|why| crate::update_failed(&why))
}
