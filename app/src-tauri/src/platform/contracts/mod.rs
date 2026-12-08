mod app_lifecycle;
mod app_names;
mod autostart;
mod diagnostics;
mod legacy;
mod registration;
mod shop;
mod updates;
mod window_chrome;

pub use app_lifecycle::AppLifecycle;
pub use app_names::AppNames;
pub use autostart::Autostart;
pub use diagnostics::Diagnostics;
pub use legacy::Legacy;
pub use registration::Registration;
pub use shop::Shop;
pub use updates::Updates;
pub use window_chrome::WindowChrome;
