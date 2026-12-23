import { describe, expect, it } from "vitest";

const css = Object.values(
  import.meta.glob<string>("../index.css", { query: "?raw", import: "default", eager: true }),
)[0];

const sources = import.meta.glob<string>(["../**/*.tsx", "!../**/*.test.tsx"], {
  query: "?raw",
  import: "default",
  eager: true,
});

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
    const drawn = [...css.matchAll(/([^{}]*:focus-visible[^{}]*)\{([^{}]*)\}/g)];
    const rings = drawn.filter(([, , body]) => /outline: (?!none)/.test(body));
    expect(rings).toHaveLength(1);
    expect(rings[0][1]).toMatch(/^:focus-visible,$/m);
    expect(rings[0][2]).toMatch(/outline: 2px solid var\(--brand\);/);
    expect(drawn.map(([, , body]) => body).join()).not.toMatch(/shadow/);
    expect(css).toMatch(
      /forced-colors: active\) \{\s*:focus-visible,[^{]*\{\s*outline-color: Highlight/,
    );
  });

  it("comes whole into view with what it goes around", () => {
    const [, body] = css.match(/\n:focus-visible,[^{]*\{([^{}]*)\}/) ?? [];
    const px = (name: string) => Number(body?.match(new RegExp(`${name}: (\\d+)px`))?.[1]);
    expect(px("scroll-margin")).toBeGreaterThanOrEqual(px("outline") + px("outline-offset"));
  });

  it("is drawn by the sheet alone: no piece draws or takes away its own", () => {
    const own = Object.entries(sources).filter(([, text]) => /outline-|outline:/.test(text));
    expect(own.map(([file]) => file)).toEqual([]);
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
