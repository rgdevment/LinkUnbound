import type { Platform } from "./index";
import { windows } from "./windows";

/// Linux gets what Windows does today, but its own words and no blur.
export const linux: Platform = {
  ...windows,
  name: "linux",
  localeVariant: "linux",
  blursBehind: false,
};
