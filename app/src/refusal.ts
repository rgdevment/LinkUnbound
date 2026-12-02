import { fill, known, type Language, said, say } from "./i18n";

/// Every refusal the backend can send travels as a catalogue key. A fault nobody wrote a sentence
/// for still has to say something in the reader's language, or a Spanish window shows English
/// prose from Rust — or a `Debug` of a Windows enum, which is worse.
export function saidPlainly(language: Language, problem: unknown): string {
  const raw = String(problem)
    .replace(/^Error:\s*/, "")
    .trim();

  if (known(raw)) {
    return said(language, raw);
  }
  const at = raw.indexOf(":");
  const key = at > 0 ? raw.slice(0, at) : "";
  if (known(key)) {
    const sentence = said(language, key);
    const name = /\{\{(\w+)\}\}/.exec(sentence)?.[1];
    return name ? fill(sentence, { [name]: raw.slice(at + 1).trim() }) : sentence;
  }
  return raw
    ? say(language, "internal", { detail: raw })
    : said(language, "internal").replace(/\s*—?\s*\{\{detail\}\}/, "");
}

export function offerMoved(problem: unknown): boolean {
  const raw = String(problem).replace(/^Error:\s*/, "");
  return raw === "updateGone" || raw.startsWith("updateMoved:");
}
