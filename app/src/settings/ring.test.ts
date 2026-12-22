import { describe, expect, it } from "vitest";

const ring = Object.values(
  import.meta.glob<string>("./focus.css", { query: "?raw", import: "default", eager: true }),
)[0];
const css = Object.values(
  import.meta.glob<string>("../index.css", { query: "?raw", import: "default", eager: true }),
)[0];

function luminance(hex: string) {
  const [r, g, b] = [1, 3, 5]
    .map((i) => Number.parseInt(hex.slice(i, i + 2), 16) / 255)
    .map((c) => (c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4));
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

function ratio(a: string, b: string) {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return (hi + 0.05) / (lo + 0.05);
}

const colour = (block: string, name: string) =>
  [...css.matchAll(new RegExp(`^${block}\\s*\\{([^}]*)\\}`, "gm"))]
    .map(([, body]) => body.match(new RegExp(`--${name}:\\s*(#[0-9a-f]{6});`))?.[1])
    .filter(Boolean)
    .at(-1) ?? "";

describe("the focus ring", () => {
  it("is one outline of 2 px, never a shadow, which forced colours erase", () => {
    expect(ring).toMatch(/^:focus-visible \{\s*outline: 2px solid var\(--brand\);/m);
    expect(ring).not.toMatch(/box-shadow|outline: (none|0)/);
    expect(ring).toMatch(
      /forced-colors: active\) \{\s*:focus-visible \{\s*outline-color: Highlight/,
    );
  });

  // High contrast keeps the brand and the grounds of each theme, so these are its numbers too.
  it.each([
    ["light", ":root"],
    ["dark", "\\.dark"],
  ])("stands out 3:1 from the %s grounds, with high contrast too", (_, block) => {
    for (const ground of ["panel", "card"]) {
      expect(ratio(colour(block, "brand"), colour(block, ground))).toBeGreaterThanOrEqual(3);
      expect(colour(":root(?:\\.dark)?\\.contrast", ground)).toBe("");
    }
    expect(colour(":root(?:\\.dark)?\\.contrast", "brand")).toBe("");
  });
});
