import { createContext, useContext } from "react";
import en from "../../locales/en/app/settings.json";
import { platform } from "./platform";

/// The code of a file in `locales/`, as the file is named: `es`, `en`, `pt-BR`.
export type Language = string;

type Section = Partial<Record<string, string>>;

export type Catalogue = {
  meta: { name: string };
  /// Every `app/<group>.json` without a platform, merged: a key lives in one file only.
  settings: Section;
  /// `app/<group>.<platform>.json`, merged per platform: what replaces `settings` there.
  platforms?: Partial<Record<string, Section>>;
};

export type Catalogues = Record<string, Catalogue | undefined>;

/// A language exists because its folder has a `meta.json`: dropping `locales/pt-BR/` in adds
/// Portuguese to the app and to the selector, with no code to touch. `files` maps the path of each
/// `locales/<code>/meta.json` and `locales/<code>/app/<group>.json` to its content.
export function cataloguesFrom(files: Readonly<Record<string, unknown>>): Catalogues {
  const found: Record<string, Catalogue> = {};
  const entries = Object.entries(files).flatMap(([path, content]) => {
    const hit = /([^/\\]+)[/\\](?:(meta)|app[/\\]([^/\\.]+)(?:\.([a-z]+))?)\.json$/.exec(path);
    return hit ? [{ code: hit[1], group: hit[2] ? null : hit[3], variant: hit[4], content }] : [];
  });
  for (const { code, group, content } of entries) {
    if (group === null) found[code] = { meta: content as Catalogue["meta"], settings: {} };
  }
  for (const { code, group, variant, content } of entries) {
    const own = found[code];
    if (!own || group === null) continue;
    if (variant) {
      own.platforms ??= {};
      const platforms = own.platforms;
      platforms[variant] = { ...platforms[variant], ...(content as Section) };
    } else Object.assign(own.settings, content);
  }
  return found;
}

export const CATALOGUES: Catalogues = cataloguesFrom(
  import.meta.glob(["../../locales/*/meta.json", "../../locales/*/app/*.json"], {
    import: "default",
    eager: true,
  }),
);

export const REFERENCE = "en";

/// `pt_BR`, `PT-br`, `pt-BR` and the POSIX `pt_BR.UTF-8` or `pt_BR@euro` are one tag.
function comparable(tag: string): string {
  return tag.trim().toLowerCase().replaceAll("_", "-").split(/[.@]/)[0];
}

/// Byte order, so Rust's `str` ordering agrees.
function ordinal(a: string, b: string): number {
  return a < b ? -1 : a > b ? 1 : 0;
}

/// The language a tag asks for among the codes there are files for: the code that is the tag,
/// else one sharing its primary subtag (the bare one first, then the rest in alphabetical order),
/// else English. Rust resolves `system` the same way; the cases are in `i18n.test.ts`.
export function chosen(tag: string | undefined, codes: readonly string[]): Language {
  const wanted = comparable(tag ?? "");
  if (!wanted) return REFERENCE;
  const exact = codes.find((code) => comparable(code) === wanted);
  if (exact) return exact;
  const primary = wanted.split("-")[0];
  const family = codes
    .filter((code) => {
      const own = comparable(code);
      return own === primary || own.startsWith(`${primary}-`);
    })
    .sort((a, b) => ordinal(comparable(a), comparable(b)));
  return family[0] ?? REFERENCE;
}

export const SYSTEM = "system";

/// What versions before the language files saved, still written by Rust for them to read.
export type Locale = "system" | "spanish" | "english";

/// The language part of `preferences.json`: `language` holds the choice (a file's code or
/// `system`) and wins; without it, the `locale` older versions wrote.
export type Stored = { readonly locale?: string; readonly language?: string | null };

const LEGACY: Readonly<Record<string, Language>> = { spanish: "es", english: "en" };

/// The selector's choice: `system` or the code of a file. A code whose file is gone is `system`.
export function choiceOf(stored: Stored, codes: readonly string[]): string {
  const wanted =
    stored.language != null ? comparable(stored.language) : LEGACY[comparable(stored.locale ?? "")];
  return codes.find((own) => comparable(own) === wanted) ?? SYSTEM;
}

export type Named = { code: Language; name: string };

const BY_NAME = new Intl.Collator("en");

/// Every language there is a file for, by the name it gives itself.
export function languagesIn(catalogues: Catalogues = CATALOGUES): Named[] {
  return Object.entries(catalogues)
    .flatMap(([code, catalogue]) =>
      catalogue ? [{ code, name: catalogue.meta?.name || code }] : [],
    )
    .sort((a, b) => BY_NAME.compare(a.name, b.name) || ordinal(a.code, b.code));
}

type Written = keyof typeof en;
type PluralForm = "one" | "other";

type BaseOf<Name> = Name extends `${infer Base}_${PluralForm}` ? Base : never;

export type PluralKey = BaseOf<Written>;

export type Key = Exclude<Written, `${string}_${PluralForm}`>;

export type Values = Readonly<Record<string, string | number>>;

export type Words = {
  (key: PluralKey, values: Values & { readonly count: number }): string;
  (key: Key, values?: Values): string;
};

/// The catalogues a language reads from, nearest first: its own code, its primary one when
/// there is such a folder (`es-CL` then `es`), then English. No branch per language.
function chainOf(catalogues: Catalogues, language: string): Catalogue[] {
  const primary = language.split(/[-_]/)[0];
  return [language, primary, REFERENCE]
    .filter((code, at, all) => all.indexOf(code) === at)
    .flatMap((code) => (catalogues[code] ? [catalogues[code]] : []));
}

function sectionsInOrder(catalogues: Catalogues, language: string): (Section | undefined)[] {
  const chain = chainOf(catalogues, language);
  const settings = chain.map((own) => own.settings);
  // The platform's texts of the whole chain, English's too, beat a translation's generic ones.
  const variant = platform().localeVariant;
  const own = variant ? chain.map((catalogue) => catalogue.platforms?.[variant]) : [];
  return [...own, ...settings];
}

function find(catalogues: Catalogues, language: string, name: string): string | undefined {
  for (const section of sectionsInOrder(catalogues, language)) {
    const text = section?.[name];
    if (text) return text;
  }
  return undefined;
}

function pluralFormOf(language: string, count: number): string {
  try {
    return new Intl.PluralRules(language).select(count);
  } catch {
    return "other";
  }
}

export function said(
  language: string,
  key: Key | PluralKey,
  count?: number,
  catalogues: Catalogues = CATALOGUES,
): string {
  const plural = count !== undefined && find(catalogues, language, `${key}_other`) !== undefined;
  if (plural) {
    return (
      find(catalogues, language, `${key}_${pluralFormOf(language, count)}`) ??
      find(catalogues, language, `${key}_other`) ??
      key
    );
  }
  return find(catalogues, language, key) ?? key;
}

export function known(name: string): name is Key {
  return Object.hasOwn(en, name) && !/_(one|other)$/.test(name);
}

export function fill(template: string, values: Values = {}): string {
  return template.replace(/\{\{(\w+)\}\}/g, (_, name: string) =>
    Object.hasOwn(values, name) ? String(values[name]) : "",
  );
}

export function say(language: string, key: Key | PluralKey, values?: Values): string {
  const count = typeof values?.count === "number" ? values.count : undefined;
  return fill(said(language, key, count), values);
}

/// Spanish: a window with no provider reads as it always has.
const Spoken = createContext<Language>("es");

export const Speaking = Spoken.Provider;

export function useWords(): Words {
  const language = useContext(Spoken);
  return ((key: Key | PluralKey, values?: Values) => say(language, key, values)) as Words;
}

export function useSpoken(): Language {
  return useContext(Spoken);
}

/// The language the backend resolved, as one there is a file for; English if it said nothing.
export function spoken(language: string | undefined): Language {
  return chosen(language, Object.keys(CATALOGUES));
}
