import type { Platform } from "./index";

export const macos: Platform = {
  name: "macos",
  localeVariant: "macos",
  choosing: "by-its-own-prompt",
  buildTreeRegisters: false,
  findsLeftovers: true,
  blursBehind: true,
  offersUpdates: true,
};
