import { describe, expect, it } from "vitest";

type Section = Record<string, string>;
type Catalogue = { meta: { name: string } } & Partial<
  Record<"settings" | "macos" | "shell", Section>
>;

const files = import.meta.glob<Catalogue>("../../locales/*.json", {
  import: "default",
  eager: true,
});

function load(language: string): Catalogue {
  const file = files[`../../locales/${language}.json`];
  if (!file) throw new Error(`no locales/${language}.json`);
  return file;
}

const SECTIONS = ["settings", "macos", "shell"] as const;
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
  const others = Object.keys(files)
    .map((path) => /([^/]+)\.json$/.exec(path)?.[1] ?? "")
    .filter((language) => language !== "en");

  it("include Spanish beside the English reference", () => {
    expect(others).toContain("es");
  });

  it("name each language", () => {
    expect(load("es").meta.name).toBe("Español");
    expect(en.meta.name).toBe("English");
  });

  it("override on a Mac only keys that the settings section has", () => {
    const known = new Set(Object.keys(en.settings ?? {}));
    expect(Object.keys(en.macos ?? {}).filter((key) => !known.has(key))).toEqual([]);
  });

  it("ship nothing blank in the reference", () => {
    for (const section of SECTIONS) {
      const blank = Object.entries(en[section] ?? {}).filter(([, text]) => !text.trim());
      expect(blank, section).toEqual([]);
    }
  });

  for (const language of others) {
    describe(language, () => {
      const file = load(language);

      for (const section of SECTIONS) {
        const english = en[section] ?? {};
        const own = file[section] ?? {};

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
