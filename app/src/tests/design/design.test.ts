// @vitest-environment node
import { describe, expect, it } from "vitest";
import { checkParts, checkSheet, checkView, told } from "./check";
import { APART } from "./standard";

const css = Object.values(
  import.meta.glob<string>("../../index.css", { query: "?raw", import: "default", eager: true }),
)[0];
const sources = import.meta.glob<string>(["../../**/*.tsx", "!../../**/*.test.tsx"], {
  query: "?raw",
  import: "default",
  eager: true,
});
const files = Object.entries(sources).map(([path, text]) => ({
  file: path.replace("../../", ""),
  text,
  css,
}));
const parts = "settings/parts.tsx";
const screens = files.filter(({ file }) => file !== parts && !(file in APART));

describe("the design standard", () => {
  it("is what the common components draw", () => {
    const common = files.filter(({ file }) => file === parts);
    expect(common).toHaveLength(1);
    expect(told(common.flatMap(checkParts))).toEqual([]);
  });

  it("is kept by the sheet", () => {
    expect(told(checkSheet(css))).toEqual([]);
  });

  it("covers every screen", () => {
    expect(screens.length).toBeGreaterThan(20);
    expect(Object.keys(APART).filter((it) => !files.some(({ file }) => file === it))).toEqual([]);
  });

  it.each(screens.map((one) => [one.file, one] as const))("is kept by %s", (_, one) => {
    expect(told(checkView(one))).toEqual([]);
  });
});
