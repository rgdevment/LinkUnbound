import { describe, expect, it } from "vitest";
import { cataloguesFrom } from "./i18n";

type Section = Record<string, string>;
type Catalogue = { meta: { name: string }; settings: Section; platforms?: Record<string, Section> };

const files = import.meta.glob(["../../locales/*/meta.json", "../../locales/*/app/*.json"], {
  import: "default",
  eager: true,
});

const found = cataloguesFrom(files) as Record<string, Catalogue>;

function load(language: string): Catalogue {
  const file = found[language];
  if (!file) throw new Error(`no locales/${language}/meta.json`);
  return file;
}

const SECTIONS = ["settings", "macos"] as const;
const sectionOf = (file: Catalogue, name: (typeof SECTIONS)[number]): Section | undefined =>
  name === "settings" ? file.settings : file.platforms?.[name];
const PLURAL_FORM = /_(zero|one|two|few|many|other)$/;

function placeholders(text: string) {
  return [...text.matchAll(/\{\{(\w+)\}\}/g)].map((hit) => hit[1]).sort();
}

function englishBeside(section: Section, key: string): string | undefined {
  return (
    section[key] ??
    (PLURAL_FORM.test(key) ? section[key.replace(PLURAL_FORM, "_other")] : undefined)
  );
}

describe("locale files", () => {
  const en = load("en");
  const others = Object.keys(found).filter((language) => language !== "en");

  // It names the 1.x copy still installed, which was only ever LinkUnbound and shows under that
  // name in Finder: a tabear 1.x never existed.
  const THE_1X_LINE = ["legacyTitle"];

  it("never call the app by its old name", () => {
    for (const [code, file] of Object.entries(found)) {
      for (const section of [file.settings, ...Object.values(file.platforms ?? {})]) {
        for (const [key, text] of Object.entries(section)) {
          if (THE_1X_LINE.includes(key)) continue;
          expect(text.toLowerCase(), `${code} ${key}`).not.toContain("linkunbound");
        }
      }
    }
  });

  it("include Spanish beside the English reference", () => {
    expect(others).toContain("es");
  });

  it("name each language", () => {
    expect(load("es").meta.name).toBe("Español");
    expect(en.meta.name).toBe("English");
  });

  it("override on a platform only keys that the settings section has", () => {
    const known = new Set(Object.keys(en.settings));
    expect(Object.keys(sectionOf(en, "macos") ?? {}).filter((key) => !known.has(key))).toEqual([]);
  });

  it("ship nothing blank in the reference", () => {
    for (const section of SECTIONS) {
      const blank = Object.entries(sectionOf(en, section) ?? {}).filter(([, text]) => !text.trim());
      expect(blank, section).toEqual([]);
    }
  });

  for (const language of others) {
    describe(language, () => {
      const file = load(language);

      for (const section of SECTIONS) {
        const english = sectionOf(en, section) ?? {};
        const own = sectionOf(file, section) ?? {};

        it(`says in ${section} only what English says`, () => {
          const extra = Object.keys(own).filter((key) => englishBeside(english, key) === undefined);
          expect(extra).toEqual([]);
        });

        it(`keeps the variables of each ${section} sentence`, () => {
          const drift = Object.keys(own).filter((key) => {
            const text = englishBeside(english, key);
            return (
              text !== undefined && placeholders(own[key]).join() !== placeholders(text).join()
            );
          });
          expect(drift).toEqual([]);
        });
      }
    });
  }
});
