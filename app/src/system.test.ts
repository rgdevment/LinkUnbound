import { beforeEach, describe, expect, it, vi } from "vitest";

const { invoke, system } = vi.hoisted(() => ({
  invoke: vi.fn(),
  system: { now: null as unknown },
}));
vi.mock("@tauri-apps/api/core", () => ({ invoke: (...a: unknown[]) => invoke(...a) }));
vi.mock("@tauri-apps/api/event", () => ({ listen: () => Promise.resolve(() => {}) }));
vi.mock("./platform/current", () => ({ current: () => system.now }));

import { linux } from "./platform/linux";
import { macos } from "./platform/macos";
import { windows } from "./platform/windows";
import { type Association, chooseUs, receivesEverything, type SystemState } from "./system";

const entry = (scheme: string, held: boolean, optional = false): Association => ({
  scheme,
  held,
  owner: null,
  optional,
});

describe("receivesEverything", () => {
  it("is true when every counted association is held and the optional ones are not", () => {
    expect(
      receivesEverything([
        entry("http", true),
        entry("https", true),
        entry(".html", true),
        entry(".pdf", false, true),
        entry(".svg", false, true),
      ]),
    ).toBe(true);
  });

  it("is false when one counted association is not held", () => {
    expect(
      receivesEverything([entry("http", true), entry("https", false), entry(".pdf", true, true)]),
    ).toBe(false);
  });

  it("is false for an empty list", () => {
    expect(receivesEverything([])).toBe(false);
  });

  it("is false when there are only optional associations", () => {
    expect(receivesEverything([entry(".pdf", true, true), entry(".webp", false, true)])).toBe(
      false,
    );
  });
});

const state = (registered: boolean): SystemState => ({
  registered,
  is_default: false,
  associations: [],
  starts_with_system: false,
  startup_is_ours: false,
  health: "fine",
  registered_path: null,
  edge_installed: false,
});

const calls = () => invoke.mock.calls.map(([name, args]) => [name, args]);

describe("chooseUs", () => {
  beforeEach(() => {
    invoke.mockReset();
  });

  it("on Linux writes the choice even when already registered and opens no panel", async () => {
    system.now = linux;
    const written = state(true);
    invoke.mockResolvedValue(written);
    await expect(chooseUs(state(true))).resolves.toBe(written);
    expect(calls()).toEqual([["system_set_registered", { enabled: true }]]);
  });

  it("on Linux opens the panel and rethrows the original error when the desktop ignores the write", async () => {
    system.now = linux;
    const refused = "defaultNoAnswer";
    invoke.mockImplementation((name: string) =>
      name === "system_set_registered" ? Promise.reject(refused) : Promise.resolve(undefined),
    );
    await expect(chooseUs(state(true))).rejects.toBe(refused);
    expect(calls()).toEqual([
      ["system_set_registered", { enabled: true }],
      ["system_open_default_apps", undefined],
    ]);
  });

  it("on Linux still rethrows the original error when the panel fails too", async () => {
    system.now = linux;
    const refused = "defaultNoAnswer";
    invoke.mockImplementation((name: string) =>
      Promise.reject(name === "system_set_registered" ? refused : new Error("no panel")),
    );
    await expect(chooseUs(null)).rejects.toBe(refused);
    expect(calls().map(([name]) => name)).toEqual([
      "system_set_registered",
      "system_open_default_apps",
    ]);
  });

  it.each(["notBundled", "ownPathUnknown"])(
    "on Linux opens no panel when the write is refused with %s",
    async (refused) => {
      system.now = linux;
      invoke.mockImplementation(() => Promise.reject(refused));
      await expect(chooseUs(null)).rejects.toBe(refused);
      expect(calls().map(([name]) => name)).toEqual(["system_set_registered"]);
    },
  );

  it("on Windows only opens the panel when already registered", async () => {
    system.now = windows;
    invoke.mockResolvedValue(undefined);
    const known = state(true);
    await expect(chooseUs(known)).resolves.toBe(known);
    expect(calls()).toEqual([["system_open_default_apps", undefined]]);
  });

  it("on Windows registers first and then opens the panel when not registered", async () => {
    system.now = windows;
    const listed = state(true);
    invoke.mockImplementation((name: string) =>
      Promise.resolve(name === "system_set_registered" ? listed : undefined),
    );
    await expect(chooseUs(state(false))).resolves.toBe(listed);
    expect(calls()).toEqual([
      ["system_set_registered", { enabled: true }],
      ["system_open_default_apps", undefined],
    ]);
  });

  it("on macOS asks in its own prompt and opens no panel", async () => {
    system.now = macos;
    const asked = state(true);
    invoke.mockResolvedValue(asked);
    await expect(chooseUs(state(true))).resolves.toBe(asked);
    expect(calls()).toEqual([["system_set_registered", { enabled: true }]]);
  });
});
