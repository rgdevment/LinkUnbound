import { appendFileSync, existsSync, readdirSync, readFileSync } from "node:fs";
import { basename, join, relative } from "node:path";
import { pathToFileURL } from "node:url";

// A missing key is never an error: the app falls back to English, so it only lowers the progress.

const CODE = /^[a-z]{2,3}(-[A-Z][a-z]{3})?(-([A-Z]{2}|[0-9]{3}))?$/;
const VARIABLE = /\{\{\s*(-?)\s*([^{}]*?)\s*\}\}/g;
const NAME = /^[a-z][A-Za-z0-9]*$/;
const PLURAL = /^(.+)_(zero|one|two|few|many|other)$/;

class Broken extends Error {
  constructor(line, message) {
    super(message);
    this.line = line;
  }
}

export const parseJson = (source) => {
  const text = source.replace(/^﻿/, "");
  let at = 0;
  let line = 1;
  const duplicates = [];

  const skip = () => {
    while (at < text.length) {
      const c = text[at];
      if (c === "\n") line++;
      else if (c !== " " && c !== "\t" && c !== "\r") break;
      at++;
    }
    if (text[at] === "/" && (text[at + 1] === "/" || text[at + 1] === "*")) {
      throw new Broken(line, "A note (// or /* */) was found. JSON does not allow notes: delete it.");
    }
  };

  const shown = (c) => (c === undefined ? "the end of the file" : `“${c}”`);

  const string = () => {
    const start = line;
    at++;
    let out = "";
    for (;;) {
      const c = text[at];
      if (c === undefined || c === "\n") {
        throw new Broken(start, 'A text starts here but its closing quote (") is missing.');
      }
      if (c === '"') {
        at++;
        return out;
      }
      if (c !== "\\") {
        out += c;
        at++;
        continue;
      }
      const next = text[at + 1];
      if (next && '"\\/bfnrt'.includes(next)) {
        out += { b: "\b", f: "\f", n: "\n", r: "\r", t: "\t" }[next] ?? next;
        at += 2;
      } else if (next === "u" && /^[0-9a-fA-F]{4}$/.test(text.slice(at + 2, at + 6))) {
        out += String.fromCharCode(parseInt(text.slice(at + 2, at + 6), 16));
        at += 6;
      } else {
        throw new Broken(
          line,
          `A backslash (\\) is followed by “${next ?? ""}”, which JSON does not understand. To show a backslash write two (\\\\); to put a quote inside a text write \\".`,
        );
      }
    }
  };

  const value = () => {
    skip();
    const c = text[at];
    const here = line;
    if (c === "{") return object();
    if (c === "[") return array();
    if (c === '"') return { t: "string", v: string(), line: here };
    for (const word of ["true", "false", "null"]) {
      if (text.startsWith(word, at)) {
        at += word.length;
        return { t: "other", kind: word === "null" ? "null" : "true or false", line: here };
      }
    }
    const number = /^-?\d+(\.\d+)?([eE][+-]?\d+)?/.exec(text.slice(at));
    if (number) {
      at += number[0].length;
      return { t: "other", kind: "a number", line: here };
    }
    if (c === "'") throw new Broken(here, "Single quotes (') are not allowed. Texts go between double quotes (\").");
    if (c === "“" || c === "”") {
      throw new Broken(here, 'A curly quote (“ ”) was found. Use the plain straight quote (") that JSON needs.');
    }
    if (c === "," || c === "}" || c === "]") {
      throw new Broken(here, `A value is missing before ${shown(c)}. Is there a comma too many?`);
    }
    throw new Broken(here, `Found ${shown(c)} where a text between quotes was expected.`);
  };

  const array = () => {
    const here = line;
    at++;
    skip();
    if (text[at] === "]") {
      at++;
      return { t: "array", line: here };
    }
    for (;;) {
      value();
      skip();
      if (text[at] === ",") {
        const comma = line;
        at++;
        skip();
        if (text[at] === "]") throw new Broken(comma, "There is a comma after the last item of a list. Delete that comma.");
      } else if (text[at] === "]") {
        at++;
        return { t: "array", line: here };
      } else {
        throw new Broken(line, `Found ${shown(text[at])} where a comma or the end of a list (]) was expected.`);
      }
    }
  };

  const object = () => {
    const here = line;
    const entries = [];
    const seen = new Set();
    at++;
    skip();
    if (text[at] === "}") {
      at++;
      return { t: "object", line: here, entries };
    }
    for (;;) {
      skip();
      if (text[at] !== '"') {
        throw new Broken(line, `Found ${shown(text[at])} where the name of a key between quotes was expected.`);
      }
      const keyLine = line;
      const key = string();
      skip();
      if (text[at] !== ":") throw new Broken(line, `A colon (:) is missing after the key “${key}”.`);
      at++;
      const node = value();
      if (seen.has(key)) duplicates.push({ line: keyLine, key });
      seen.add(key);
      entries.push({ key, keyLine, node });
      const endOfValue = line;
      skip();
      if (text[at] === ",") {
        const comma = line;
        at++;
        skip();
        if (text[at] === "}") throw new Broken(comma, "There is a comma after the last item of a section. Delete that comma.");
      } else if (text[at] === "}") {
        at++;
        return { t: "object", line: here, entries };
      } else if (text[at] === '"') {
        const next = /^"([^"\n]*)/.exec(text.slice(at))?.[1] ?? "";
        throw new Broken(endOfValue, `A comma is missing at the end of this line (before the next key “${next}”).`);
      } else {
        throw new Broken(line, `Found ${shown(text[at])} where a comma or the end of a section (}) was expected. Is a closing } missing?`);
      }
    }
  };

  const root = value();
  skip();
  if (at < text.length) throw new Broken(line, `Found ${shown(text[at])} after the end of the content. Is there a } too many?`);
  return { root, duplicates };
};

export const flatten = (root) => {
  const map = new Map();
  const walk = (node, path, line) => {
    if (node.t === "object") {
      if (path) map.set(path, { kind: "object", line });
      for (const { key, keyLine, node: child } of node.entries) walk(child, path ? `${path}.${key}` : key, keyLine);
    } else if (node.t === "string") {
      map.set(path, { kind: "string", value: node.v, line });
    } else {
      map.set(path, { kind: "other", what: node.t === "array" ? "a list" : node.kind, line });
    }
  };
  walk(root, "", 1);
  return map;
};

const parentOf = (path) => path.slice(0, Math.max(0, path.lastIndexOf(".")));
const lastOf = (path) => path.slice(path.lastIndexOf(".") + 1);

export const variablesOf = (text) => {
  const names = [];
  const bad = [];
  for (const match of text.matchAll(VARIABLE)) {
    const name = match[2].split(",")[0].trim();
    if (NAME.test(name)) names.push(name);
    else bad.push(match[0]);
  }
  return { names, bad, loose: /[{}]/.test(text.replace(VARIABLE, "")) };
};

const listed = (names) => names.map((n) => `{{${n}}}`).join(", ");

const distance = (a, b) => {
  let row = Array.from({ length: b.length + 1 }, (_, i) => i);
  for (let i = 1; i <= a.length; i++) {
    const next = [i];
    for (let j = 1; j <= b.length; j++) {
      next[j] = Math.min(row[j] + 1, next[j - 1] + 1, row[j - 1] + (a[i - 1] === b[j - 1] ? 0 : 1));
    }
    row = next;
  }
  return row[b.length];
};

const categoriesOf = (code) => {
  try {
    return new Set(new Intl.PluralRules(code).resolvedOptions().pluralCategories);
  } catch {
    return new Set(["one", "other"]);
  }
};

const suggestCode = (code) =>
  code.replace(/_/g, "-").replace(/^([A-Za-z]+)(?:-([A-Za-z]+))?$/, (_, language, region) => {
    if (!region) return language.toLowerCase();
    const fixed = region.length === 2 ? region.toUpperCase() : region[0].toUpperCase() + region.slice(1).toLowerCase();
    return `${language.toLowerCase()}-${fixed}`;
  });

const readTree = (code, text, errors) => {
  if (!CODE.test(code)) {
    const fixed = suggestCode(code);
    const hint = CODE.test(fixed) && fixed !== code ? ` Did you mean “${fixed}.json”?` : "";
    errors.push({
      line: 1,
      message: `The file name “${code}.json” is not a language code. Name it like “es.json”, “fr.json” or “pt-BR.json” (language in lowercase, region in capitals after a dash).${hint}`,
    });
  }
  try {
    const { root, duplicates } = parseJson(text);
    for (const { line, key } of duplicates) {
      errors.push({ line, message: `The key “${key}” appears twice in the same section. Only one of them can stay.` });
    }
    if (root.t !== "object") {
      errors.push({ line: 1, message: "The file must start with { and hold sections, like the other language files." });
      return null;
    }
    return flatten(root);
  } catch (error) {
    if (!(error instanceof Broken)) throw error;
    errors.push({ line: error.line, message: `The file is not valid JSON. ${error.message}` });
    return null;
  }
};

const variablesChecked = (path, entry, errors) => {
  const { names, bad, loose } = variablesOf(entry.value);
  for (const one of bad) {
    errors.push({ line: entry.line, message: `“${path}” has ${one}: a variable is one word like {{appName}} (letters and numbers, first letter lowercase).` });
  }
  if (loose) {
    errors.push({ line: entry.line, message: `“${path}” has a lone { or }. Variables are written with two braces and a name, like {{appName}}; an empty {} is not supported.` });
  }
  return names;
};

export const checkFile = ({ code, text, reference }) => {
  const errors = [];
  const result = { code, errors, missing: [], notes: [], total: 0, done: 0, percent: null, name: null };
  const flat = readTree(code, text, errors);
  if (!flat) return result;

  const name = flat.get("meta.name");
  if (!name) {
    errors.push({ line: 1, message: "“meta” needs a “name” with the name of the language, written in that language (for example “Español”)." });
  } else if (name.kind !== "string" || !name.value.trim()) {
    errors.push({ line: name.line, message: "“meta.name” must be a text with the name of the language; it cannot be empty." });
  } else {
    result.name = name.value;
  }

  const own = new Map();
  for (const [path, entry] of flat) {
    if (entry.kind === "other") errors.push({ line: entry.line, message: `“${path}” holds ${entry.what}, but every value must be a text between quotes (or a section).` });
    else if (entry.kind === "string") own.set(path, variablesChecked(path, entry, errors));
  }
  if (!reference) return result;

  const cats = categoriesOf(code);
  const pluralOf = (path) => {
    const m = PLURAL.exec(path);
    return m && reference.get(`${m[1]}_other`)?.kind === "string" ? m : null;
  };

  const compareVariables = (path, entry, ref, ignoreCount) => {
    const wanted = new Set(variablesOf(ref.value).names);
    const has = new Set(own.get(path));
    if (ignoreCount) {
      wanted.delete("count");
      has.delete("count");
    }
    const lost = [...wanted].filter((n) => !has.has(n));
    const extra = [...has].filter((n) => !wanted.has(n));
    if (lost.length) {
      errors.push({ line: entry.line, message: `“${path}” is missing ${listed(lost)}. The English text has ${listed([...wanted])}; the translation must keep every variable, spelled exactly the same.` });
    }
    if (extra.length) {
      const english = wanted.size ? ` (English has ${listed([...wanted])}); check the spelling` : "";
      errors.push({ line: entry.line, message: `“${path}” has ${listed(extra)}, which English does not use${english}.` });
    }
  };

  const mismatched = [];
  for (const [path, entry] of flat) {
    if (entry.kind === "other" || mismatched.some((one) => path.startsWith(`${one}.`))) continue;
    const ref = reference.get(path);
    if (ref) {
      if (ref.kind !== entry.kind) {
        mismatched.push(path);
        errors.push({
          line: entry.line,
          message: ref.kind === "object"
            ? `“${path}” is a section in en.json (it holds other keys), but here it is a text.`
            : `“${path}” is a text in en.json, but here it is a section.`,
        });
      } else if (entry.kind === "string" && entry.value.trim() !== "") {
        compareVariables(path, entry, ref, Boolean(pluralOf(path)));
      }
      continue;
    }
    const m = PLURAL.exec(path);
    const base = m && reference.get(`${m[1]}_other`);
    if (base?.kind === "string" && entry.kind === "string") {
      if (entry.value.trim() === "") continue;
      if (cats.has(m[2])) compareVariables(path, entry, base, true);
      else result.notes.push({ line: entry.line, message: `“${path}” is a plural form (“${m[2]}”) that “${code}” does not use, so it is ignored.` });
      continue;
    }
    const mine = lastOf(path);
    const guess = [...reference.keys()]
      .filter((k) => parentOf(k) === parentOf(path))
      .map((k) => [lastOf(k), distance(mine, lastOf(k))])
      .filter(([, d]) => d <= Math.max(1, Math.min(3, Math.ceil(mine.length / 3))))
      .sort((a, b) => a[1] - b[1])[0]?.[0];
    const prefix = parentOf(path) ? `${parentOf(path)}.` : "";
    const hint = guess ? ` Did you mean “${prefix}${guess}”?` : " Keys cannot be added or renamed in a translation: only the texts change.";
    errors.push({ line: entry.line, message: `“${path}” does not exist in en.json (probably a typo in the key).${hint}` });
  }

  for (const [path, ref] of reference) {
    if (ref.kind !== "string" || path.startsWith("meta.")) continue;
    const m = pluralOf(path);
    if (m && !cats.has(m[2])) continue;
    result.total++;
    const mine = flat.get(path);
    if (mine?.kind === "string" && mine.value.trim() !== "") result.done++;
    else result.missing.push(path);
  }
  result.percent = result.total ? Math.floor((100 * result.done) / result.total) : 100;
  return result;
};

export const checkDir = (dir) => {
  if (!existsSync(dir)) return { exists: false, files: [], errors: 0 };
  const names = readdirSync(dir).filter((n) => n.endsWith(".json")).sort();
  const read = (n) => readFileSync(join(dir, n), "utf8");
  const files = [];
  let reference = null;

  if (names.includes("en.json")) {
    const en = checkFile({ code: "en", text: read("en.json"), reference: null });
    Object.assign(en, { file: join(dir, "en.json"), reference: true });
    files.push(en);
    if (en.errors.length) en.notes.push({ line: 1, message: "The other languages are not compared with it until it is fixed." });
    else reference = flatten(parseJson(read("en.json")).root);
  } else if (names.length) {
    const message = "en.json, the English reference every other language is compared with, is missing.";
    files.push({ file: join(dir, "en.json"), code: "en", errors: [{ line: 1, message }], missing: [], notes: [] });
  }

  for (const n of names.filter((one) => one !== "en.json")) {
    const one = checkFile({ code: basename(n, ".json"), text: read(n), reference });
    one.file = join(dir, n);
    files.push(one);
  }
  return { exists: true, files, errors: files.reduce((sum, f) => sum + f.errors.length, 0) };
};

const escapeData = (s) => s.replace(/%/g, "%25").replace(/\r/g, "%0D").replace(/\n/g, "%0A");
const escapeProperty = (s) => escapeData(s).replace(/:/g, "%3A").replace(/,/g, "%2C");
const slash = (p) => p.replace(/\\/g, "/");

export const report = (result, { annotate = false, cwd = process.cwd() } = {}) => {
  if (!result.exists) return { text: "There is no locales folder yet, so there is nothing to check.", markdown: "", annotations: [] };
  if (!result.files.length) return { text: "The locales folder has no language files yet, so there is nothing to check.", markdown: "", annotations: [] };

  const shown = (f) => slash(relative(cwd, f.file));
  const lines = [];
  const annotations = [];
  for (const f of result.files) {
    const file = shown(f);
    lines.push(f.reference ? `${file} (the reference)` : file);
    for (const e of f.errors) {
      lines.push(`  ERROR line ${e.line}: ${e.message}`);
      annotations.push(`::error file=${escapeProperty(file)},line=${e.line},title=Language file::${escapeData(e.message)}`);
    }
    for (const e of f.notes) lines.push(`  note line ${e.line}: ${e.message}`);
    if (f.percent === null || f.reference) continue;
    lines.push(`  ${f.percent}% translated (${f.done} of ${f.total}).`);
    if (!f.missing.length) continue;
    lines.push(`  warning: ${f.missing.length} text(s) still in English (not an error):`);
    for (const key of f.missing.slice(0, 10)) lines.push(`    - ${key}`);
    if (f.missing.length > 10) lines.push(`    … and ${f.missing.length - 10} more`);
    annotations.push(`::warning file=${escapeProperty(file)},title=Not translated yet::${escapeData(`${f.missing.length} text(s) are not translated yet and show in English. This is not an error.`)}`);
  }
  lines.push("", result.errors ? `${result.errors} error(s) to fix.` : "No errors.");

  const md = ["## Language files", "", "| Language | File | Translated | Errors |", "| :-- | :-- | --: | --: |"];
  for (const f of result.files) {
    const progress = f.reference ? "reference" : f.percent === null ? "—" : `${f.percent}% (${f.done}/${f.total})`;
    md.push(`| ${f.name ?? "—"} | \`${shown(f)}\` | ${progress} | ${f.errors.length} |`);
  }
  for (const f of result.files) {
    if (f.errors.length) {
      md.push("", `### Errors in \`${shown(f)}\``, "");
      for (const e of f.errors) md.push(`- line ${e.line}: ${e.message}`);
    }
    if (f.missing.length) {
      md.push("", `<details><summary>${f.missing.length} text(s) not translated in <code>${shown(f)}</code></summary>`, "");
      for (const key of f.missing) md.push(`- \`${key}\``);
      md.push("", "</details>");
    }
  }
  return { text: lines.join("\n"), markdown: `${md.join("\n")}\n`, annotations: annotate ? annotations : [] };
};

const main = () => {
  const result = checkDir(process.argv[2] ?? "locales");
  const { text, markdown, annotations } = report(result, { annotate: process.env.GITHUB_ACTIONS === "true" });
  for (const a of annotations) console.log(a);
  console.log(text);
  if (process.env.GITHUB_STEP_SUMMARY && markdown) appendFileSync(process.env.GITHUB_STEP_SUMMARY, markdown);
  process.exitCode = result.errors ? 1 : 0;
};

if (import.meta.url === pathToFileURL(process.argv[1] ?? "").href) main();
