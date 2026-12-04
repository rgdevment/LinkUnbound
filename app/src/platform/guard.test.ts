import { describe, expect, it } from "vitest";

// Every source of the app, as text. Tests and src/tests are left out, and so is this file.
const pages = import.meta.glob(["../**/*.ts", "../**/*.tsx", "!../**/*.test.*", "!../tests/**"], {
  query: "?raw",
  import: "default",
  eager: true,
}) as Record<string, string>;

// This folder's own files come as "./x.ts", the rest as "../x.ts".
const files = Object.entries(pages).map(([path, text]) => {
  const rel = path.startsWith("./") ? `platform/${path.slice(2)}` : path.slice(3);
  return { rel, inPlatform: rel.startsWith("platform/"), text };
});

const NAMED = [
  /\bplatform(\(\))?\.name\s*[!=]==/,
  /\b(current|system)(\(\))?\.name\s*[!=]==/,
  /[!=]==\s*"(macos|windows|linux)"/,
  /"(macos|windows|linux)"\s*[!=]==/,
];

describe("nothing outside platform/ asks which system it is", () => {
  it("finds the sources", () => {
    expect(files.length).toBeGreaterThan(5);
  });

  it("reads navigator.platform only in platform/current.ts", () => {
    const readers = files.filter((f) => /navigator\??\.platform/.test(f.text));
    expect(readers.map((f) => f.rel)).toEqual(["platform/current.ts"]);
  });

  it.each(NAMED.map((re) => [String(re), re] as const))("has no %s", (_label, re) => {
    const offenders = files.filter((f) => !f.inPlatform && re.test(f.text)).map((f) => f.rel);
    expect(offenders).toEqual([]);
  });
});
