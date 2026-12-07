import { current } from "./current";

/// What the settings window does differently on each system. Every system answers every
/// field; nothing outside this folder asks which system it is.
export interface Platform {
  readonly name: "windows" | "macos" | "linux";
  /// The `app/<group>.<variant>.json` texts that replace the common ones; Windows reads them as written.
  readonly localeVariant: "macos" | "linux" | null;
  /// Windows lets the person pick the default browser only in its Settings; macOS asks in its own prompt.
  readonly choosing: "in-system-settings" | "by-its-own-prompt";
  /// Whether a copy run from the build tree can register: Launch Services registers bundles only.
  readonly buildTreeRegisters: boolean;
  /// Whether to look for what an earlier install left behind: tabear 1.x and the Homebrew cask.
  readonly findsLeftovers: boolean;
  /// Whether the page may blur what lies behind it: WebKitGTK draws `backdrop-filter` slowly.
  readonly blursBehind: boolean;
  /// Whether tabear looks for its own releases; a Linux package is updated by the package manager.
  readonly offersUpdates: boolean;
}

/// The system this window runs on, read each time so a test can change it.
export function platform(): Platform {
  return current();
}
