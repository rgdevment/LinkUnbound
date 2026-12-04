import type { Platform } from "./index";
import { windows } from "./windows";

/// Linux gets what Windows does today, field by field.
export const linux: Platform = { ...windows, name: "linux" };
