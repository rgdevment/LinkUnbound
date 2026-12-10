import { afterEach, describe, expect, it } from "vitest";
import {
  CATALOGUES,
  type Catalogues,
  cataloguesFrom,
  choiceOf,
  chosen,
  fill,
  type Key,
  known,
  languagesIn,
  type Stored,
  said,
  say,
  spoken,
} from "./i18n";
import { SAMPLES } from "./tests/sampleLocales";

type Section = Record<string, string>;

const en = CATALOGUES.en?.settings as Section;

const HALF_TRANSLATED: Catalogues = {
  en: {
    meta: { name: "English" },
    settings: {
      navAbout: "Links",
      navRules: "Rules",
      rules_one: "{{count}} rule",
      rules_other: "{{count}} rules",
      defaultNo: "Windows says no",
    },
    platforms: { macos: { defaultNo: "macOS says no" } },
  },
  xx: {
    meta: { name: "Xx" },
    settings: {
      navAbout: "Liens",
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
    expect(said("xx", "navAbout", undefined, HALF_TRANSLATED)).toBe("Liens");
    expect(said("xx", "navRules", undefined, HALF_TRANSLATED)).toBe("Rules");
    expect(said("zz", "navAbout", undefined, HALF_TRANSLATED)).toBe("Links");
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
    expect(said("es", "navAbout")).toBe("Acerca de");
  });

  it("prefers the English directions for a Mac to another language's for Windows", () => {
    onMac(true);
    expect(said("xx", "defaultNo", undefined, HALF_TRANSLATED)).toBe("macOS says no");
    onMac(false);
    expect(said("xx", "defaultNo", undefined, HALF_TRANSLATED)).toBe("Windows dit non");
  });

  it("knows only the reference's keys", () => {
    expect(known("navAbout")).toBe(true);
    expect(known("noSuchKey")).toBe(false);
    expect(known("rules_one")).toBe(false);
    expect(known("toString")).toBe(false);
  });

  it("speaks the language the backend resolved, if there is a file for it", () => {
    expect(spoken("en")).toBe("en");
    expect(spoken("es")).toBe("es");
    expect(spoken("es-CL")).toBe("es");
    expect(spoken("fr")).toBe("en");
    expect(spoken(undefined)).toBe("en");
  });
});

/// A sample language, kept out of `locales/` so it never ships.
const WITH_PORTUGUESE: Catalogues = { ...CATALOGUES, ...SAMPLES };

describe("a language added as a file", () => {
  it("is found by its file name", () => {
    const found = cataloguesFrom({
      "../../locales/en/meta.json": { name: "English" },
      "../../locales/en/app/settings.json": { navAbout: "Links" },
      "../../locales/en/app/settings.macos.json": { navAbout: "Links (Mac)" },
      "../../locales/pt-BR/meta.json": { name: "Português" },
      "../../locales/pt-BR/app/settings.json": { navAbout: "Links" },
      "../../locales/nometa/app/settings.json": { navAbout: "Links" },
      "../../locales/pt-BR/app/meta.json": { navRules: "Regras" },
    });
    expect(Object.keys(found).sort()).toEqual(["en", "pt-BR"]);
    expect(found.en?.platforms?.macos).toEqual({ navAbout: "Links (Mac)" });
    expect(found["pt-BR"]?.meta).toEqual({ name: "Português" });
    expect(found["pt-BR"]?.settings.navRules).toBe("Regras");
    expect(Object.keys(CATALOGUES)).toEqual(expect.arrayContaining(["en", "es"]));
  });

  it("falls back to English for what it does not say yet", () => {
    expect(said("pt-BR", "navRules", undefined, WITH_PORTUGUESE)).toBe("Regras");
    expect(said("pt-BR", "rules", 1, WITH_PORTUGUESE)).toBe("{{count}} regra");
    expect(said("pt-BR", "rules", 3, WITH_PORTUGUESE)).toBe("{{count}} regras");
    expect(said("pt-BR", "appLanguage", undefined, WITH_PORTUGUESE)).toBe("Language");
  });

  it("reads es-CL, then es, then en, key by key", () => {
    expect(said("es-CL", "navAbout", undefined, WITH_PORTUGUESE)).toBe("Enlaces");
    expect(said("es-CL", "appLanguage", undefined, WITH_PORTUGUESE)).toBe("Idioma de la app");
    expect(said("es-CL", "navRules", undefined, WITH_PORTUGUESE)).toBe(
      said("es", "navRules", undefined, WITH_PORTUGUESE),
    );
    expect(said("es-CL", "navRules", undefined, WITH_PORTUGUESE)).not.toBe("navRules");
  });

  it("falls to English when the primary language has no folder", () => {
    expect(said("fr-CA", "navAbout", undefined, WITH_PORTUGUESE)).toBe(en.navAbout);
  });

  it("is listed by the name it gives itself", () => {
    expect(languagesIn(WITH_PORTUGUESE)).toEqual([
      { code: "en", name: "English" },
      { code: "es", name: "Español" },
      { code: "es-CL", name: "Español (Chile)" },
      { code: "pt-BR", name: "Português (Brasil)" },
    ]);
  });
});

/// The same table is in Rust; a case changed here changes there.
describe("the language a system tag asks for", () => {
  const cases: [string | undefined, string[], string][] = [
    ["es", ["en", "es"], "es"],
    ["es-CL", ["en", "es"], "es"],
    ["EN_us", ["en", "es"], "en"],
    ["pt_br", ["en", "pt-BR"], "pt-BR"],
    ["PT-BR", ["en", "pt-BR"], "pt-BR"],
    ["pt-PT", ["en", "pt-BR", "pt-AO"], "pt-AO"],
    ["pt-PT", ["en", "pt-BR", "pt"], "pt"],
    ["pt-PT", ["en", "pt-BR", "pt-PT"], "pt-PT"],
    ["pt", ["en", "pt-BR"], "pt-BR"],
    ["zh-Hant-TW", ["en", "zh-Hans", "zh-Hant"], "zh-Hans"],
    ["zh-Hant-TW", ["en", "zh-Hant-TW", "zh-Hant"], "zh-Hant-TW"],
    ["es_CL.UTF-8", ["en", "es"], "es"],
    ["pt_BR.UTF-8", ["en", "pt-BR"], "pt-BR"],
    ["ca_ES@valencia", ["en", "ca", "es"], "ca"],
    ["  de-AT  ", ["en", "de-DE", "de-CH"], "de-CH"],
    ["C", ["en", "es"], "en"],
    ["fr-FR", ["en", "es"], "en"],
    ["", ["en", "es"], "en"],
    [undefined, ["en", "es"], "en"],
  ];

  for (const [tag, codes, expected] of cases) {
    it(`${String(tag)} among ${codes.join(", ")} is ${expected}`, () => {
      expect(chosen(tag, codes)).toBe(expected);
    });
  }
});

describe("the language preferences.json holds", () => {
  const codes = ["en", "es", "pt-BR"];
  const cases: [Stored, string][] = [
    [{ locale: "system" }, "system"],
    [{ locale: "spanish" }, "es"],
    [{ locale: "english" }, "en"],
    [{}, "system"],
    [{ locale: "system", language: "pt-BR" }, "pt-BR"],
    [{ locale: "system", language: "pt_br" }, "pt-BR"],
    [{ locale: "english", language: "es" }, "es"],
    [{ locale: "spanish", language: "fr" }, "system"],
    [{ locale: "spanish", language: "system" }, "system"],
    [{ locale: "spanish", language: null }, "es"],
    [{ locale: "spanish", language: "" }, "system"],
  ];

  for (const [stored, expected] of cases) {
    it(`${JSON.stringify(stored)} reads as ${expected}`, () => {
      expect(choiceOf(stored, codes)).toBe(expected);
    });
  }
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

describe("the words of Linux", () => {
  const as = (value: string) =>
    Object.defineProperty(navigator, "platform", { value, configurable: true });
  afterEach(() => as(""));

  it.each(["en", "es"])("replaces every text that names Windows, in %s", (code) => {
    as("Linux x86_64");
    const replaced = Object.keys(CATALOGUES[code]?.platforms?.linux ?? {});
    const named = Object.entries(CATALOGUES[code]?.settings ?? {}).flatMap(([key, text]) =>
      /Windows/.test(String(text)) && !key.startsWith("edge") ? [key] : [],
    );
    expect(named.filter((key) => !replaced.includes(key))).toEqual([]);
    for (const key of replaced) expect(said(code, key as Key)).not.toMatch(/Windows/);
  });
});
