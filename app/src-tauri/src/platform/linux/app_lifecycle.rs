use crate::platform::{AppLifecycle, Current};
use tauri::{AppHandle, Runtime};

impl AppLifecycle for Current {
    fn before_the_window(&self) {
        super::webkit::prepare();
    }

    fn started<R: Runtime>(&self, app: &AppHandle<R>, errand: bool) {
        if !errand {
            let _ = app.plugin(super::webkit::watching());
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::platform::fake::{self, OtherLike};
    use crate::platform::{AppLifecycle, Current};

    fn answers<C: AppLifecycle>() {}

    #[test]
    fn linux_prepares_webkit_on_the_same_surface_as_its_double() {
        answers::<Current>();
        answers::<fake::System<OtherLike>>();
    }
}
