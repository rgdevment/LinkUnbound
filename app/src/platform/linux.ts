import type { Platform } from "./index";
import { windows } from "./windows";

/// Linux gets what Windows does today, field by field, but the blur.
export const linux: Platform = { ...windows, name: "linux", blursBehind: false };
