import type { Platform } from "./index";
import { windows } from "./windows";

/// Linux gets what Windows does today, but its own words, no blur and no updates of its own.
/// The window cannot tell GNOME from KDE, so it takes GNOME's corners; the letters fall to
/// KDE's Noto Sans where Adwaita Sans and Cantarell are missing.
export const linux: Platform = {
  ...windows,
  name: "linux",
  localeVariant: "linux",
  blursBehind: false,
  offersUpdates: false,
  corners: { win: 15, card: 12, ctl: 9, key: 6, button: 9 },
  font: '"Adwaita Sans", Cantarell, "Noto Sans", system-ui, sans-serif',
};
