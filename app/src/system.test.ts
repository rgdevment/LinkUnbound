import { describe, expect, it, vi } from "vitest";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/event", () => ({ listen: () => Promise.resolve(() => {}) }));

import { type Association, receivesEverything } from "./system";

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
