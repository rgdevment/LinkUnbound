import { afterEach, describe, expect, it } from "vitest";
import { current } from "./current";
import { type Platform, platform } from "./index";
import { linux } from "./linux";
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
  "findsLeftovers",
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
    expect(["in-system-settings", "by-its-own-prompt"]).toContain(value.choosing);
    expect(typeof value.buildTreeRegisters).toBe("boolean");
    expect(typeof value.findsLeftovers).toBe("boolean");
    expect(typeof value.blursBehind).toBe("boolean");
    expect(typeof value.offersUpdates).toBe("boolean");
  });
});

it("linux is windows apart from its name, its words, the blur and the updates", () => {
  expect(linux).toEqual({
    ...windows,
    name: "linux",
    localeVariant: "linux",
    blursBehind: false,
    offersUpdates: false,
  });
});

it("only linux leaves its updates to somebody else", () => {
  const without = systems.filter((s) => !s.value.offersUpdates).map((s) => s.file);
  expect(without).toEqual(["linux"]);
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
