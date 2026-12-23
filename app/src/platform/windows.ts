import type { Platform } from "./index";

export const windows: Platform = {
  name: "windows",
  localeVariant: null,
  choosing: "in-system-settings",
  buildTreeRegisters: true,
  findsLeftovers: false,
  blursBehind: true,
  offersUpdates: true,
  command: { held: "ctrlKey", said: "Ctrl" },
  corners: { win: 8, card: 8, ctl: 5, key: 4, button: 5 },
  font: '"Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif',
};
