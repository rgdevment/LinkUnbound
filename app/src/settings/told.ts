import { chosen, type Language } from "../i18n";
import written from "../news.json";

export type Told = { title: string; said: string };

/// Each release says what it brings in the languages it was written in: `es` and `en` always,
/// any other code as a list of the same shape.
type Release = {
  version: string;
  headline: Partial<Record<Language, string>>;
  [language: Language]: unknown;
};

const news: readonly Release[] = written;

export function toldIn(release: Release, language: Language): Told[] {
  const codes = Object.keys(release).filter((code) => Array.isArray(release[code]));
  return release[chosen(language, codes)] as Told[];
}

export function toldFor(
  versions: string[],
  language: Language,
): { version: string; told: Told[] }[] {
  return versions.flatMap((version) => {
    const found = news.find((one) => one.version === version);
    return found ? [{ version, told: toldIn(found, language) }] : [];
  });
}

export function headline(version: string | undefined, language: Language): string | undefined {
  const said = news.find((one) => one.version === version)?.headline;
  return said?.[chosen(language, Object.keys(said))];
}
