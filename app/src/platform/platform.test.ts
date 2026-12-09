import { afterEach, describe, expect, it } from "vitest";
import { current } from "./current";
import { type Platform, platform, wear } from "./index";
import { linux } from "./linux";
import { macos } from "./macos";
import { windows } from "./windows";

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
  "corners",
  "findsLeftovers",
  "font",
  "localeVariant",
  "name",
  "offersUpdates",
];

describe("every system file", () => {
  it("covers windows, macos and linux", () => {
    expect(systems.map((s) => s.file).sort()).toEqual(["linux", "macos", "windows"]);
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

it("every system takes its releases from tabear's own feed", () => {
  const without = systems.filter((s) => !s.value.offersUpdates).map((s) => s.file);
  expect(without).toEqual([]);
});

it("only linux does without the blur behind the page", () => {
  const without = systems.filter((s) => !s.value.blursBehind).map((s) => s.file);
  expect(without).toEqual(["linux"]);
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
