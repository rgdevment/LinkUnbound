import { describe, expect, it } from "vitest";

const css = Object.values(
  import.meta.glob<string>("./index.css", { query: "?raw", import: "default", eager: true }),
)[0];

function palette(block: RegExp): Record<string, string> {
  const blocks = [...css.matchAll(block)];
  const vars: Record<string, string> = {};
  for (const [, body] of blocks) {
    for (const [, name, value] of body.matchAll(/--([\w-]+):\s*(#[0-9a-fA-F]{6})\s*;/g)) {
      vars[name] = value;
    }
  }
  return vars;
}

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

function blend(top: string, alpha: number, ground: string) {
  const channel = (hex: string, i: number) => Number.parseInt(hex.slice(i, i + 2), 16);
  return `#${[1, 3, 5]
    .map((i) => Math.round(channel(top, i) * alpha + channel(ground, i) * (1 - alpha)))
    .map((c) => c.toString(16).padStart(2, "0"))
    .join("")}`;
}

const rootBlock = /^:root\s*\{([^}]*)\}/gm;
const darkBlock = /^\.dark\s*\{([^}]*)\}/gm;
const themes = { light: palette(rootBlock), dark: palette(darkBlock) };

describe.each(Object.entries(themes))("%s theme contrast", (name, colours) => {
  it.each(["muted", "ink-2", "caution"])("%s text reads on the panel and the card", (text) => {
    for (const ground of ["panel", "card"]) {
      expect(ratio(colours[text], colours[ground]), `${text} on ${ground}`).toBeGreaterThanOrEqual(
        4.5,
      );
    }
  });

  it("keeps secondary and tinted text readable on the tinted grounds it sits on", () => {
    const overlay = name === "light" ? "#000000" : "#ffffff";
    const chip = blend(overlay, name === "light" ? 0.045 : 0.06, colours.panel);
    const grounds: [string, string, string][] = [
      ["muted on a chip", colours.muted, chip],
      ["ink-2 on a chip", colours["ink-2"], chip],
      ["caution in its box", colours.caution, blend(colours.caution, 0.07, colours.panel)],
      [
        "accent on its pill",
        colours.accent,
        blend(colours.accent, name === "light" ? 0.13 : 0.17, colours.panel),
      ],
    ];
    for (const [what, text, ground] of grounds) {
      expect(ratio(text, ground), what).toBeGreaterThanOrEqual(4.5);
    }
  });

  it("keeps the main ink readable on the panel and the card", () => {
    for (const ground of ["panel", "card"]) {
      expect(ratio(colours.ink, colours[ground])).toBeGreaterThanOrEqual(4.5);
    }
  });

  it.each(["accent", "danger", "caution"])("on-accent text reads over %s", (ground) => {
    expect(
      ratio(colours["on-accent"], colours[ground]),
      `on-accent on ${ground}`,
    ).toBeGreaterThanOrEqual(4.5);
  });
});

// The redesign's tokens. Soft grounds and the track are translucent, so they are read from
// the CSS as `rgb(r g b / a)` and blended over the surface they sit on.
function translucent(block: RegExp): Record<string, [number, number, number, number]> {
  const vars: Record<string, [number, number, number, number]> = {};
  for (const [, body] of css.matchAll(block)) {
    for (const [, name, r, g, b, a] of body.matchAll(
      /--([\w-]+):\s*rgb\(\s*(\d+)\s+(\d+)\s+(\d+)\s*\/\s*([\d.]+)\s*\)\s*;/g,
    )) {
      vars[name] = [Number(r), Number(g), Number(b), Number(a)];
    }
  }
  return vars;
}

function over(token: [number, number, number, number], ground: string) {
  const [r, g, b, a] = token;
  const top = `#${[r, g, b].map((c) => c.toString(16).padStart(2, "0")).join("")}`;
  return blend(top, a, ground);
}

type Tone = Record<string, string> & { soft: Record<string, [number, number, number, number]> };
const tones: Record<"light" | "dark", Tone> = {
  light: Object.assign({}, themes.light, { soft: translucent(rootBlock) }) as unknown as Tone,
  dark: Object.assign({}, themes.dark, { soft: translucent(darkBlock) }) as unknown as Tone,
};

describe.each(Object.entries(tones))("%s redesign tokens", (name, colours) => {
  const { soft } = colours;

  it.each(["mut", "faint", "ink2"])("%s reads on the panel and the card", (text) => {
    for (const ground of ["panel", "card"]) {
      expect(ratio(colours[text], colours[ground]), `${text} on ${ground}`).toBeGreaterThanOrEqual(
        4.5,
      );
    }
  });

  it("reads brand-ink over the brand fill", () => {
    expect(ratio(colours["brand-ink"], colours.brand)).toBeGreaterThanOrEqual(4.5);
  });

  it("reads brand as text on the panel and the card", () => {
    for (const ground of ["panel", "card"]) {
      expect(ratio(colours.brand, colours[ground]), `brand on ${ground}`).toBeGreaterThanOrEqual(
        4.5,
      );
    }
  });

  it("keeps every tag pair readable on a card", () => {
    const pairs: [string, string, string][] = [
      ["ink2 on fill-h", colours.ink2, over(soft["fill-h"], colours.card)],
      ["good on good-soft", colours.good, over(soft["good-soft"], colours.card)],
      ["caution on caution-soft", colours.caution, over(soft["caution-soft"], colours.card)],
    ];
    for (const [what, text, ground] of pairs) {
      expect(ratio(text, ground), `${what} (${name})`).toBeGreaterThanOrEqual(4.5);
    }
  });

  it.each(["brand-soft", "caution-soft"])("reads what a rule's row says on %s", (tint) => {
    for (const surface of ["panel", "card"]) {
      const row = over(soft[tint], colours[surface]);
      const pairs: [string, string, string][] = [
        ["ink2 on the plain tag", colours.ink2, over(soft["fill-h"], row)],
        ["mut", colours.mut, row],
        ["caution", colours.caution, row],
      ];
      for (const [what, text, ground] of pairs) {
        expect(ratio(text, ground), `${what} over ${surface}`).toBeGreaterThanOrEqual(4.5);
      }
    }
  });

  it("reads a ghost button under the pointer in ink, where brand falls short in light", () => {
    for (const surface of ["panel", "card"]) {
      const ground = over(soft["fill-h"], colours[surface]);
      expect(ratio(colours.ink, ground), surface).toBeGreaterThanOrEqual(4.5);
      if (name === "light") expect(ratio(colours.brand, ground), surface).toBeLessThan(4.5);
    }
  });

  it("keeps the text of a chosen-off choice readable on the track over a card", () => {
    expect(ratio(colours.mut, over(soft.track, colours.card))).toBeGreaterThanOrEqual(4.5);
  });
});

it("leaves brand on brand-soft below 4.5 in light, which is why no part uses it as text", () => {
  const { light } = tones;
  expect(ratio(light.brand, over(light.soft["brand-soft"], light.card))).toBeLessThan(4.5);
});
