import type { Platform } from "./index";
import { windows } from "./windows";

/// Linux gets what Windows does today, but its own words, no blur, and it sets itself as the
/// default rather than sending the person to a panel most desktops lack.
/// It opens with GNOME's corners and letters, the ones any desktop but KDE gets; `wearDesktop`
/// asks Rust which desktop it is and puts on `linuxOnKde` where it is KDE.
export const linux: Platform = {
  ...windows,
  name: "linux",
  choosing: "by-the-app",
  localeVariant: "linux",
  blursBehind: false,
  corners: { win: 15, card: 12, ctl: 9, key: 6, button: 9 },
  font: '"Adwaita Sans", Cantarell, "Noto Sans", system-ui, sans-serif',
};

/// KDE squares its corners as Breeze does, the picker's `Shape::KDE`, and writes in Noto Sans.
export const linuxOnKde: Platform = {
  ...linux,
  corners: { win: 6, card: 5, ctl: 4, key: 3, button: 4 },
  font: '"Noto Sans", system-ui, sans-serif',
};
