import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { current } from "./current";
import { type Platform, platform, wear, wearDesktop } from "./index";
import { linux, linuxOnKde } from "./linux";
import { macos } from "./macos";
import { windows } from "./windows";

const asked = vi.fn();
let answer: () => Promise<unknown> = () => Promise.resolve("gnome");
vi.mock("@tauri-apps/api/core", () => ({
  invoke: (...a: unknown[]) => {
    asked(...a);
    return answer();
  },
}));

const modules = import.meta.glob<Record<string, unknown>>(["./*.ts", "!./*.test.ts"], {
  eager: true,
});
const systems = Object.entries(modules)
  .filter(([path]) => !/\/(index|current)\.ts$|\.test\.ts$/.test(path))
  .flatMap(([path, mod]) =>
    Object.values(mod).map((value) => ({
      file: path.replace(/^\.\/|\.ts$/g, ""),
      value: value as Platform,
    })),
  );

const KEYS = [
  "blursBehind",
  "buildTreeRegisters",
  "choosing",
  "command",
  "corners",
  "findsLeftovers",
  "font",
  "localeVariant",
  "name",
  "offersUpdates",
];

describe("every system file", () => {
  it("covers windows, macos and linux", () => {
    expect([...new Set(systems.map((s) => s.file))].sort()).toEqual(["linux", "macos", "windows"]);
  });

  it.each(systems)("$file answers every field with an allowed value", ({ file, value }) => {
    expect(Object.keys(value).sort()).toEqual(KEYS);
    expect(value.name).toBe(file);
    expect(["windows", "macos", "linux"]).toContain(value.name);
    expect(["macos", "linux", null]).toContain(value.localeVariant);
    expect(["in-system-settings", "by-its-own-prompt", "by-the-app"]).toContain(value.choosing);
    expect(typeof value.buildTreeRegisters).toBe("boolean");
    expect(typeof value.findsLeftovers).toBe("boolean");
    expect(typeof value.blursBehind).toBe("boolean");
    expect(typeof value.offersUpdates).toBe("boolean");
    const held = value.name === "macos" ? "metaKey" : "ctrlKey";
    expect(value.command).toEqual({ held, said: held === "metaKey" ? "⌘" : "Ctrl" });
  });

  it.each(systems)("$file draws with positive whole-pixel corners and a font list", ({ value }) => {
    expect(Object.keys(value.corners).sort()).toEqual(["button", "card", "ctl", "key", "win"]);
    for (const px of Object.values(value.corners)) {
      expect(Number.isInteger(px) && px > 0).toBe(true);
    }
    expect(value.font.trim().endsWith("sans-serif")).toBe(true);
  });
});

it("linux is windows apart from its name, its words, how it is chosen, the blur, the corners and the font", () => {
  expect(linux).toEqual({
    ...windows,
    name: "linux",
    choosing: "by-the-app",
    localeVariant: "linux",
    blursBehind: false,
    corners: { win: 15, card: 12, ctl: 9, key: 6, button: 9 },
    font: linux.font,
  });
  expect(linux.font).toContain("Adwaita Sans");
});

it("linux on KDE is linux apart from the corners and the font, which are KDE's", () => {
  expect(linuxOnKde).toEqual({
    ...linux,
    corners: { win: 6, card: 5, ctl: 4, key: 3, button: 4 },
    font: linuxOnKde.font,
  });
  expect(linuxOnKde.font.startsWith('"Noto Sans"')).toBe(true);
});

it.each([linux, linuxOnKde])("the corners of $name nest from window down to key", ({ corners }) => {
  expect(corners.win).toBeGreaterThanOrEqual(corners.card);
  expect(corners.card).toBeGreaterThanOrEqual(corners.ctl);
  expect(corners.ctl).toBeGreaterThanOrEqual(corners.key);
});

it("every system takes its releases from TaBear's own feed", () => {
  const without = systems.filter((s) => !s.value.offersUpdates).map((s) => s.file);
  expect(without).toEqual([]);
});

it("only linux does without the blur behind the page", () => {
  const without = systems.filter((s) => !s.value.blursBehind).map((s) => s.file);
  expect([...new Set(without)]).toEqual(["linux"]);
});

describe("the system the window runs on", () => {
  const original = Object.getOwnPropertyDescriptor(navigator, "platform");
  const set = (value: string | undefined) =>
    Object.defineProperty(navigator, "platform", { value, configurable: true });

  afterEach(() => {
    if (original) Object.defineProperty(navigator, "platform", original);
    else Reflect.deleteProperty(navigator, "platform");
  });

  it.each([
    ["MacIntel", "macos"],
    ["Linux x86_64", "linux"],
    ["Win32", "windows"],
    ["", "windows"],
    [undefined, "windows"],
  ])("%j is %s", (said, name) => {
    set(said);
    expect(current().name).toBe(name);
    expect(platform().name).toBe(name);
  });
});

describe("wear", () => {
  const props = ["--r-win", "--r-card", "--r-ctl", "--r-key", "--r-btn"];

  it.each([windows, macos, linux])(
    "puts the corners and the font of $name on the root",
    (system) => {
      const root = document.createElement("div");
      wear(root, system);
      const { win, card, ctl, key, button } = system.corners;
      expect(props.map((p) => root.style.getPropertyValue(p))).toEqual(
        [win, card, ctl, key, button].map((px) => `${px}px`),
      );
      expect(root.style.getPropertyValue("--font")).toBe(system.font);
    },
  );

  it("turns no-blur on for linux and off for windows", () => {
    const root = document.createElement("div");
    wear(root, linux);
    expect(root.classList.contains("no-blur")).toBe(true);
    wear(root, windows);
    expect(root.classList.contains("no-blur")).toBe(false);
    wear(root, macos);
    expect(root.classList.contains("no-blur")).toBe(false);
  });

  it("reads the system of the window when none is given", () => {
    const root = document.createElement("div");
    wear(root);
    expect(root.style.getPropertyValue("--font")).toBe(platform().font);
  });
});

describe("wearDesktop", () => {
  const worn = (root: HTMLElement) => ({
    win: root.style.getPropertyValue("--r-win"),
    font: root.style.getPropertyValue("--font"),
  });
  const gnome = { win: `${linux.corners.win}px`, font: linux.font };
  const kde = { win: `${linuxOnKde.corners.win}px`, font: linuxOnKde.font };

  beforeEach(() => asked.mockReset());

  it("keeps GNOME's corners and letters when Rust says gnome", async () => {
    answer = () => Promise.resolve("gnome");
    const root = document.createElement("div");
    wear(root, linux);
    await wearDesktop(root, linux);
    expect(asked).toHaveBeenCalledWith("appearance_desktop");
    expect(worn(root)).toEqual(gnome);
  });

  it("puts on KDE's corners and letters when Rust says kde", async () => {
    answer = () => Promise.resolve("kde");
    const root = document.createElement("div");
    wear(root, linux);
    await wearDesktop(root, linux);
    expect(worn(root)).toEqual(kde);
    expect(root.classList.contains("no-blur")).toBe(true);
  });

  it("stays on GNOME when Rust cannot answer", async () => {
    answer = () => Promise.reject(new Error("no such command"));
    const root = document.createElement("div");
    wear(root, linux);
    await wearDesktop(root, linux);
    expect(worn(root)).toEqual(gnome);
  });

  it.each([windows, macos])("does not ask Rust on $name", async (system) => {
    const root = document.createElement("div");
    wear(root, system);
    const before = worn(root);
    await wearDesktop(root, system);
    expect(asked).not.toHaveBeenCalled();
    expect(worn(root)).toEqual(before);
  });
});
