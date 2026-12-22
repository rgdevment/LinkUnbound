import type { Platform } from "./index";

export const macos: Platform = {
  name: "macos",
  localeVariant: "macos",
  choosing: "by-its-own-prompt",
  buildTreeRegisters: false,
  findsLeftovers: true,
  blursBehind: true,
  offersUpdates: true,
  command: { held: "metaKey", said: "⌘" },
  // A capsule: the button is never taller than this.
  corners: { win: 22, card: 13, ctl: 9, key: 6, button: 999 },
  font: '-apple-system, BlinkMacSystemFont, "SF Pro Text", "Helvetica Neue", system-ui, sans-serif',
};
