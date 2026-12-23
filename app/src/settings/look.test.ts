import { describe, expect, it } from "vitest";
import { CARD, ICON, ROW, ZOOM } from "./look";

const only = (files: Record<string, string>) => Object.values(files)[0] ?? "";
const measure = only(
  import.meta.glob<string>("../../../crates/linkunbound-shell/src/measure.rs", {
    query: "?raw",
    import: "default",
    eager: true,
  }),
);
const prefs = only(
  import.meta.glob<string>("../../../crates/linkunbound-core/src/prefs.rs", {
    query: "?raw",
    import: "default",
    eager: true,
  }),
);
const tokens = only(
  import.meta.glob<string>("../../../crates/linkunbound-shell/ui/tokens.slint", {
    query: "?raw",
    import: "default",
    eager: true,
  }),
);
const css = only(
  import.meta.glob<string>("../index.css", { query: "?raw", import: "default", eager: true }),
);

const bodyOf = (source: string, head: string) =>
  source.slice(source.indexOf(head)).split(/^\s*}\s*}/m)[0];

describe("the preview's measures", () => {
  it("are the picker's rows, icons and cards", () => {
    const stands = [
      ...bodyOf(measure, "pub const fn stands").matchAll(
        /Density::(\w+) => \(([\d.]+), ([\d.]+), ([\d.]+)\)/g,
      ),
    ];
    expect(stands).toHaveLength(3);
    const rust = (at: number) =>
      Object.fromEntries(stands.map((found) => [found[1].toLowerCase(), Number(found[at])]));
    expect(ROW).toEqual(rust(2));
    expect(ICON).toEqual(rust(3));
    expect(CARD).toEqual(rust(4));
  });

  it("are the picker's zooms", () => {
    const zooms = [...bodyOf(prefs, "pub const fn zoom").matchAll(/Self::(\w+) => ([\d.]+)/g)];
    expect(zooms).toHaveLength(3);
    expect(ZOOM).toEqual(
      Object.fromEntries(zooms.map((found) => [found[1].toLowerCase(), Number(found[2])])),
    );
  });

  it("write in the picker's letter sizes", () => {
    const slint = Object.fromEntries(
      [...tokens.matchAll(/text-(\w+): ([\d.]+)px \* zoom;/g)].map((found) => [
        found[1],
        Number(found[2]),
      ]),
    );
    const sheet = [...css.matchAll(/--look-(\w+): calc\(([\d.]+)px \* var\(--zoom\)\);/g)];
    expect(sheet.map((found) => found[1]).sort()).toEqual(["body", "label", "name", "small"]);
    for (const [, name, pixels] of sheet)
      expect([name, Number(pixels)]).toEqual([name, slint[name]]);
  });
});
