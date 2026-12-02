import { describe, expect, it } from "vitest";
import { MAC, SPEECH } from "./i18n";

type Section = Record<string, string>;
type Catalogue = {
  meta: { name: string };
  settings: Section;
  macos: Section;
  shell: Section;
};

const raw = import.meta.glob<string>("../../locales/*.json", {
  query: "?raw",
  import: "default",
  eager: true,
});

function load(language: "es" | "en"): Catalogue {
  const text = raw[`../../locales/${language}.json`];
  return JSON.parse(text) as Catalogue;
}

const LANGUAGES = ["es", "en"] as const;

const PLURALS: Record<string, string> = {
  rulesOne: "rules_one",
  rulesMany: "rules_other",
  appLinksOne: "appLinks_one",
  appLinksMany: "appLinks_other",
  profilesOne: "profiles_one",
  profilesMany: "profiles_other",
};

const aliased = (key: string) => PLURALS[key] ?? key;

function placeholders(text: string) {
  return [...text.matchAll(/\{\{(\w+)\}\}/g)].map((hit) => hit[1]);
}

function positional(key: string, text: string) {
  return key.endsWith("_one")
    ? text.replaceAll("{{count}}", "1").replace(/\{\{\w+\}\}/g, "{}")
    : text.replace(/\{\{\w+\}\}/g, "{}");
}

function mismatches(old: Record<string, string | undefined>, next: Section) {
  const expected = Object.entries(old).map(([key, text]) => [aliased(key), text] as const);
  const names = new Set(expected.map(([key]) => key));
  return {
    missing: expected.filter(([key]) => !(key in next)).map(([key]) => key),
    extra: Object.keys(next).filter((key) => !names.has(key)),
    different: expected
      .filter(([key, text]) => key in next && positional(key, next[key]) !== text)
      .map(([key, text]) => `${key}: ${JSON.stringify(text)} != ${JSON.stringify(next[key])}`),
  };
}

const none = { missing: [], extra: [], different: [] };

describe("locale files", () => {
  it("name each language", () => {
    expect(load("es").meta.name).toBe("Español");
    expect(load("en").meta.name).toBe("English");
  });

  for (const language of LANGUAGES) {
    describe(language, () => {
      const file = load(language);

      it("keeps every settings string of the old table, and nothing else", () => {
        expect(mismatches(SPEECH[language], file.settings)).toEqual(none);
      });

      it("keeps every macOS string of the old table, and nothing else", () => {
        expect(mismatches(MAC[language], file.macos)).toEqual(none);
      });

      it("overrides only keys that the settings section has", () => {
        const known = new Set(Object.keys(file.settings));
        expect(Object.keys(file.macos).filter((key) => !known.has(key))).toEqual([]);
      });
    });
  }

  for (const section of ["settings", "macos", "shell"] as const) {
    it(`has the same ${section} keys and placeholders in both languages`, () => {
      const es = load("es")[section];
      const en = load("en")[section];
      expect(Object.keys(en).sort()).toEqual(Object.keys(es).sort());
      const drift = Object.keys(es)
        .filter((key) => placeholders(es[key]).join() !== placeholders(en[key] ?? "").join())
        .map((key) => key);
      expect(drift).toEqual([]);
    });
  }
});
