import { createContext, useContext } from "react";
import en from "../../locales/en.json";
import es from "../../locales/es.json";
import { platform } from "./platform";

export type Language = "es" | "en";

type Section = Partial<Record<string, string>>;

export type Catalogue = {
  meta: { name: string };
  settings: Section;
  macos?: Section;
  shell?: Section;
};

export type Catalogues = Record<string, Catalogue | undefined>;

export const CATALOGUES: Catalogues = { es, en };

export const REFERENCE = "en";

type Written = keyof typeof en.settings;
type PluralForm = "one" | "other";

type BaseOf<Name> = Name extends `${infer Base}_${PluralForm}` ? Base : never;

export type PluralKey = BaseOf<Written>;

export type Key = Exclude<Written, `${string}_${PluralForm}`>;

export type Values = Readonly<Record<string, string | number>>;

export type Words = {
  (key: PluralKey, values: Values & { readonly count: number }): string;
  (key: Key, values?: Values): string;
};

function sectionsInOrder(catalogues: Catalogues, language: string): (Section | undefined)[] {
  const own = catalogues[language];
  const reference = catalogues[REFERENCE];
  // English Mac directions beat a translation's Windows ones.
  return platform() === "macos"
    ? [own?.macos, reference?.macos, own?.settings, reference?.settings]
    : [own?.settings, reference?.settings];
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
  return Object.hasOwn(en.settings, name) && !/_(one|other)$/.test(name);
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

export function spoken(language: string | undefined): Language {
  return language === "en" ? "en" : "es";
}
