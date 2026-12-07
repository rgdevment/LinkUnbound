import type { Platform } from "./index";

export const windows: Platform = {
  name: "windows",
  localeVariant: null,
  choosing: "in-system-settings",
  buildTreeRegisters: true,
  findsLeftovers: false,
  blursBehind: true,
  offersUpdates: true,
};
