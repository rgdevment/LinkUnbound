import { invoke } from "@tauri-apps/api/core";
import { current } from "./current";
import { linux, linuxOnKde } from "./linux";

/// What the settings window does differently on each system. Every system answers every
/// field; nothing outside this folder asks which system it is.
export interface Platform {
  readonly name: "windows" | "macos" | "linux";
  /// The `app/<group>.<variant>.json` texts that replace the common ones; Windows reads them as written.
  readonly localeVariant: "macos" | "linux" | null;
  /// Windows lets the person pick the default browser only in its Settings; macOS asks in its own
  /// prompt; Linux lets tabear write the choice itself, since many desktops have no panel for it.
  readonly choosing: "in-system-settings" | "by-its-own-prompt" | "by-the-app";
  /// Whether a copy run from the build tree can register: Launch Services registers bundles only.
  readonly buildTreeRegisters: boolean;
  /// Whether to look for what an earlier install left behind: tabear 1.x and the Homebrew cask.
  readonly findsLeftovers: boolean;
  /// Whether the page may blur what lies behind it: WebKitGTK draws `backdrop-filter` slowly.
  readonly blursBehind: boolean;
  /// Whether tabear looks for its own releases rather than leaving them to a package manager.
  readonly offersUpdates: boolean;
  /// The key that goes with a letter in a shortcut, as a keyboard event names it and as it is written.
  readonly command: { readonly held: "ctrlKey" | "metaKey"; readonly said: string };
  /// The corners of the window, a card, a control, a key and a button, in pixels: the redesign's
  /// `r-win`, `r-card`, `r-ctl` and `r-key`, and macOS draws its buttons as capsules.
  readonly corners: Corners;
  /// The system's own letters, as a CSS family list ending in a generic family.
  readonly font: string;
}

export interface Corners {
  readonly win: number;
  readonly card: number;
  readonly ctl: number;
  readonly key: number;
  readonly button: number;
}

/// The system this window runs on, read each time so a test can change it.
export function platform(): Platform {
  return current();
}

/// Puts the system's corners, letters and blur on the root, where index.css reads them.
export function wear(root: HTMLElement, system: Platform = platform()) {
  root.classList.toggle("no-blur", !system.blursBehind);
  const { win, card, ctl, key, button } = system.corners;
  for (const [name, px] of [
    ["--r-win", win],
    ["--r-card", card],
    ["--r-ctl", ctl],
    ["--r-key", key],
    ["--r-btn", button],
  ] as const) {
    root.style.setProperty(name, `${px}px`);
  }
  root.style.setProperty("--font", system.font);
}

/// Linux wears the corners and letters of its desktop, which only Rust can read. Until it
/// answers, or if it cannot, the page keeps GNOME's; no other system asks.
export async function wearDesktop(root: HTMLElement, system: Platform = platform()) {
  if (system !== linux) return;
  const desktop = await invoke<"gnome" | "kde">("appearance_desktop").catch(() => "gnome");
  if (desktop === "kde") wear(root, linuxOnKde);
}
