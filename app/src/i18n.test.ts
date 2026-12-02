import { afterEach, describe, expect, it } from "vitest";
import { CATALOGUES, type Catalogues, fill, known, said, say, spoken } from "./i18n";

type Section = Record<string, string>;

const en = CATALOGUES.en?.settings as Section;

const HALF_TRANSLATED: Catalogues = {
  en: {
    meta: { name: "English" },
    settings: {
      navLinks: "Links",
      navRules: "Rules",
      rules_one: "{{count}} rule",
      rules_other: "{{count}} rules",
      defaultNo: "Windows says no",
    },
    macos: { defaultNo: "macOS says no" },
  },
  xx: {
    meta: { name: "Xx" },
    settings: {
      navLinks: "Liens",
      navRules: "",
      rules_other: "{{count}} règles",
      defaultNo: "Windows dit non",
    },
  },
};

function onMac(yes: boolean) {
  Object.defineProperty(navigator, "platform", {
    value: yes ? "MacIntel" : "",
    configurable: true,
  });
}

describe("catalogue", () => {
  afterEach(() => onMac(false));

  it("falls back to English key by key", () => {
    expect(said("xx", "navLinks", undefined, HALF_TRANSLATED)).toBe("Liens");
    expect(said("xx", "navRules", undefined, HALF_TRANSLATED)).toBe("Rules");
    expect(said("zz", "navLinks", undefined, HALF_TRANSLATED)).toBe("Links");
  });

  it("fills named variables in any order, and leaves a missing one blank", () => {
    expect(fill("{{total}} after {{held}}", { held: 2, total: 3 })).toBe("3 after 2");
    expect(fill("{{a}} and {{b}}", { a: "x" })).toBe("x and ");
    expect(fill("costs {{price}}", { price: "$1 $&" })).toBe("costs $1 $&");
    expect(say("es", "associations", { held: 2, total: 3 })).toBe("2 de 3 asociaciones");
    expect(say("en", "associations", { held: 2, total: 3 })).toBe("2 of 3 associations");
  });

  it("picks the plural form the language asks for", () => {
    expect(say("es", "rules", { count: 1 })).toBe("1 regla");
    expect(say("es", "rules", { count: 4 })).toBe("4 reglas");
    expect(say("en", "rules", { count: 1 })).toBe("1 rule");
    expect(say("es", "rules", { count: 1_000_000 })).toBe("1000000 reglas");
    expect(said("xx", "rules", 5, HALF_TRANSLATED)).toBe("{{count}} règles");
    expect(said("xx", "rules", 1, HALF_TRANSLATED)).toBe("{{count}} rule");
    expect(said("zz", "rules", 1, HALF_TRANSLATED)).toBe("{{count}} rule");
  });

  it("lets a count fill a sentence that has no plural forms", () => {
    expect(say("es", "appSeenDays", { count: 2 })).toBe("hace 2 días");
  });

  it("says what a Mac would, and otherwise what everyone does", () => {
    expect(said("es", "defaultNo")).toContain("Windows");
    onMac(true);
    expect(said("es", "defaultNo")).toContain("macOS");
    expect(said("en", "chooseGo")).toBe("Open System Settings");
    expect(said("es", "navLinks")).toBe("Enlaces");
  });

  it("prefers the English directions for a Mac to another language's for Windows", () => {
    onMac(true);
    expect(said("xx", "defaultNo", undefined, HALF_TRANSLATED)).toBe("macOS says no");
    onMac(false);
    expect(said("xx", "defaultNo", undefined, HALF_TRANSLATED)).toBe("Windows dit non");
  });

  it("knows only the reference's keys", () => {
    expect(known("navLinks")).toBe(true);
    expect(known("noSuchKey")).toBe(false);
    expect(known("rules_one")).toBe(false);
    expect(known("toString")).toBe(false);
  });

  it("only takes english when the backend actually said so", () => {
    expect(spoken("en")).toBe("en");
    expect(spoken("es")).toBe("es");
    expect(spoken(undefined)).toBe("es");
  });
});

describe("every call", () => {
  const sources = import.meta.glob<string>(["./**/*.tsx", "!./**/*.test.tsx"], {
    query: "?raw",
    import: "default",
    eager: true,
  });

  function variablesOf(key: string): string[] {
    const texts = key in en ? [en[key]] : [en[`${key}_one`] ?? "", en[`${key}_other`] ?? ""];
    const names = texts.flatMap((text) =>
      [...text.matchAll(/\{\{(\w+)\}\}/g)].map((hit) => hit[1]),
    );
    return [...new Set(names)].sort();
  }

  function topLevelNames(objectLiteral: string): string[] {
    const names: string[] = [];
    let depth = 0;
    let quote = "";
    for (let at = 0; at < objectLiteral.length; at++) {
      const ch = objectLiteral[at];
      if (quote) {
        if (ch === quote) quote = "";
        continue;
      }
      if (ch === '"' || ch === "'" || ch === "`") quote = ch;
      else if ("({[".includes(ch)) depth++;
      else if (")}]".includes(ch) && --depth === 0) break;
      if (depth === 1 && (ch === "{" || ch === ",")) {
        const name = /^\s*(\w+)\s*[:,}]/.exec(objectLiteral.slice(at + 1));
        if (name) names.push(name[1]);
      }
    }
    return names.sort();
  }

  it("passes exactly the variables its sentence names", () => {
    const wrong: string[] = [];
    let seen = 0;
    for (const [file, text] of Object.entries(sources)) {
      for (const hit of text.matchAll(
        /\bt\(\s*(?:[\w.!]+\s*\?\s*"(\w+)"\s*:\s*)?"(\w+)"\s*(,\s*)?/g,
      )) {
        const passed = hit[3] ? topLevelNames(text.slice((hit.index ?? 0) + hit[0].length)) : [];
        for (const key of [hit[1], hit[2]].filter((key) => key !== undefined)) {
          seen++;
          if (variablesOf(key).join() !== passed.join()) {
            wrong.push(`${file}: ${key} takes {${variablesOf(key)}} and gets {${passed}}`);
          }
        }
      }
    }
    expect(seen).toBeGreaterThan(100);
    expect(wrong).toEqual([]);
  });
});
