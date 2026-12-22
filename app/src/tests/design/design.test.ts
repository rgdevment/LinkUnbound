// @vitest-environment node
import { describe, expect, it } from "vitest";
import { checkParts, checkView, told } from "./check";

/// The screens held to the standard: a new one is one more line.
const VIEWS = ["Defaults.tsx", "Appearance.tsx"];

const css = Object.values(
  import.meta.glob<string>("../../index.css", { query: "?raw", import: "default", eager: true }),
)[0];
const sources = import.meta.glob<string>("../../settings/*.tsx", {
  query: "?raw",
  import: "default",
  eager: true,
});
const source = (file: string) => ({ file, css, text: sources[`../../settings/${file}`] });

describe("the design standard", () => {
  it("is what the common components draw", () => {
    expect(told(checkParts(source("parts.tsx")))).toEqual([]);
  });

  it.each(VIEWS)("is kept by %s", (view) => {
    expect(told(checkView(source(view)))).toEqual([]);
  });
});
