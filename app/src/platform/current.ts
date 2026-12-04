import type { Platform } from "./index";
import { linux } from "./linux";
import { macos } from "./macos";
import { windows } from "./windows";

/// The only place that reads `navigator`. Anything that is neither a Mac nor Linux is Windows.
export function current(): Platform {
  const said = globalThis.navigator?.platform ?? "";
  if (/mac/i.test(said)) return macos;
  if (/linux/i.test(said)) return linux;
  return windows;
}
