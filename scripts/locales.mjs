import { appendFileSync, existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { basename, join, relative } from "node:path";
import { pathToFileURL } from "node:url";

// A missing key is never an error: the app falls back (es-CL → es → en), so it only lowers the progress. A missing or extra file is.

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

// Null when the code names a language folder, or what is wrong with it, with a suggestion when one fits.
export const codeProblem = (code) => {
  if (CODE.test(code)) return null;
  const fixed = suggestCode(code);
  const hint = CODE.test(fixed) && fixed !== code ? ` Did you mean “${fixed}”?` : "";
  return `The folder name “${code}” is not a language code. Name it like “es”, “fr” or “pt-BR” (language in lowercase, region in capitals after a dash).${hint}`;
};


const SIDES = ["app", "shell"];
const PLATFORMS = ["macos", "windows", "linux"];

// `settings.macos.json` is the variant of `settings.json` for one platform: it replaces some of its texts there.
const variantOf = (name) => {
  const base = name.replace(/\.json$/, "");
  const dot = base.lastIndexOf(".");
  return dot < 0 ? null : { group: base.slice(0, dot), platform: base.slice(dot + 1) };
};
const REFERENCE = "en";
const ENGLISH = "locales/en";

const entriesOf = (path) => readdirSync(path, { withFileTypes: true }).sort((a, b) => (a.name < b.name ? -1 : 1));
const isDirectory = (path) => existsSync(path) && statSync(path).isDirectory();
const listJson = (dir) => (isDirectory(dir) ? entriesOf(dir).filter((e) => e.isFile() && e.name.endsWith(".json")).map((e) => e.name) : []);

// Reads one file of texts. Returns its keys as a Map, or null when the file cannot be read.
const readTexts = (file, errors) => {
  const fail = (line, message) => errors.push({ file, line, message });
  let parsed;
  try {
    parsed = parseJson(readFileSync(file, "utf8"));
  } catch (error) {
    if (!(error instanceof Broken)) throw error;
    fail(error.line, `This file is not valid JSON. ${error.message}`);
    return null;
  }
  for (const { line, key } of parsed.duplicates) fail(line, `The key “${key}” appears twice in this file. Only one of them can stay.`);
  if (parsed.root.t !== "object") {
    fail(1, "The file must start with { and hold the texts, like the other language files. An empty file is written {}.");
    return null;
  }
  const entries = new Map();
  for (const { key, keyLine, node } of parsed.root.entries) {
    if (node.t === "string") entries.set(key, { value: node.v, line: keyLine });
    else if (node.t === "object") fail(keyLine, `“${key}” holds a group of keys, but these files are one flat list: every key goes directly with its text between quotes.`);
    else fail(keyLine, `“${key}” holds ${node.t === "array" ? "a list" : node.kind}, but every value must be a text between quotes.`);
  }
  return entries;
};

const checkMeta = (dir, errors, code) => {
  const file = join(dir, "meta.json");
  if (!existsSync(file)) {
    errors.push({ file: dir, line: 1, message: `${code} is missing meta.json — copy it from ${ENGLISH}/meta.json and write the name of the language in that language (for example “Español”).` });
    return null;
  }
  const meta = readTexts(file, errors);
  if (!meta) return null;
  const name = meta.get("name");
  if (!name || !name.value.trim()) {
    errors.push({ file, line: name?.line ?? 1, message: "meta.json needs a “name” with the name of the language, written in that language (for example “Español”)." });
    return null;
  }
  return name.value;
};

const pluralOf = (entries, key) => {
  const m = PLURAL.exec(key);
  return m && entries.get(`${m[1]}_other`) ? m : null;
};

// A plural form English has but the language does not use is not asked of it.
const countable = (entries, key, cats) => {
  const m = pluralOf(entries, key);
  return !m || cats.has(m[2]);
};

const claim = (owner, key, file, name, side, line, errors) => {
  const known = owner.get(key);
  if (known) errors.push({ file, line, message: `The key “${key}” is also in ${side}/${known}. A key can live in only one file of the ${side} side.` });
  else owner.set(key, name);
};

const readReference = (root, errors) => {
  const dir = join(root, REFERENCE);
  const name = checkMeta(dir, errors, REFERENCE);
  const sides = {};
  for (const side of SIDES) {
    sides[side] = { files: new Map(), owner: new Map() };
    for (const n of listJson(join(dir, side))) {
      const file = join(dir, side, n);
      const entries = readTexts(file, errors);
      if (!entries) continue;
      sides[side].files.set(n, entries);
      if (variantOf(n)) continue;
      for (const [key, e] of entries) claim(sides[side].owner, key, file, n, side, e.line, errors);
    }
    for (const [n, entries] of sides[side].files) {
      const variant = variantOf(n);
      if (!variant) continue;
      const file = join(dir, side, n);
      const base = sides[side].files.get(`${variant.group}.json`);
      if (!PLATFORMS.includes(variant.platform)) {
        errors.push({ file, line: 1, message: `“${variant.platform}” is not a platform. A file named ${variant.group}.<platform>.json must use ${PLATFORMS.join(", ")}.` });
      } else if (!base) {
        errors.push({ file, line: 1, message: `${n} changes texts of ${variant.group}.json, but there is no ${side}/${variant.group}.json. Create that file first.` });
      } else {
        for (const [key, e] of entries) {
          if (!base.has(key)) errors.push({ file, line: e.line, message: `“${key}” is not in ${side}/${variant.group}.json. A platform file can only replace texts that file already has.` });
        }
      }
    }
  }
  return { sides, name };
};

const checkLanguage = ({ root, code, reference, found }) => {
  const dir = join(root, code);
  const errors = [];
  const notes = [];
  const fail = (file, line, message) => errors.push({ file, line, message });
  const result = { code, dir, errors, notes, name: null, sides: {}, missing: [], keys: new Set(), parent: null };

  const wrong = codeProblem(code);
  if (wrong) fail(dir, 1, wrong);
  result.name = checkMeta(dir, errors, code);

  for (const e of entriesOf(dir)) {
    if (e.name === "meta.json" || (e.isDirectory() && SIDES.includes(e.name))) continue;
    fail(join(dir, e.name), 1, `${code} has “${e.name}”, which is not part of a language. A language folder holds only meta.json, app/ and shell/ — delete it.`);
  }

  const parent = code.includes("-") ? code.slice(0, code.lastIndexOf("-")) : null;
  const ancestor = parent ? found.get(parent) : null;
  result.parent = ancestor ? parent : null;
  const cats = categoriesOf(code);

  for (const side of SIDES) {
    const ref = reference.sides[side];
    const stats = { total: 0, done: 0, percent: 100 };
    result.sides[side] = stats;
    const present = new Set(listJson(join(dir, side)));
    const owner = new Map();

    for (const e of isDirectory(join(dir, side)) ? entriesOf(join(dir, side)) : []) {
      if (!ref.files.has(e.name) || !e.isFile()) {
        fail(join(dir, side, e.name), 1, `${code} has ${side}/${e.name}, which English does not have. Delete it: only the files in ${ENGLISH}/${side}/ are translated.`);
      }
    }

    for (const [n, refEntries] of ref.files) {
      const file = join(dir, side, n);
      let own = new Map();
      if (!present.has(n)) {
        fail(join(dir, side), 1, `${code} is missing ${side}/${n} — copy it from ${ENGLISH}/${side}/${n}. It can be {} while you have not translated anything.`);
      } else {
        own = readTexts(file, errors) ?? new Map();
      }

      const names = new Map();
      for (const [key, e] of own) {
        if (!variantOf(n)) claim(owner, key, file, n, side, e.line, errors);
        const { names: found_, bad, loose } = variablesOf(e.value);
        names.set(key, found_);
        for (const one of bad) fail(file, e.line, `“${key}” has ${one}: a variable is one word like {{appName}} (letters and numbers, first letter lowercase).`);
        if (loose) fail(file, e.line, `“${key}” has a lone { or }. Variables are written with two braces and a name, like {{appName}}; an empty {} is not supported.`);
      }

      const compare = (key, e, base, ignoreCount) => {
        const wanted = new Set(variablesOf(base.value).names);
        const has = new Set(names.get(key));
        if (ignoreCount) {
          wanted.delete("count");
          has.delete("count");
        }
        const lost = [...wanted].filter((v) => !has.has(v));
        const extra = [...has].filter((v) => !wanted.has(v));
        if (lost.length) fail(file, e.line, `“${key}” is missing ${listed(lost)}. The English text has ${listed([...wanted])}; the translation must keep every variable, spelled exactly the same.`);
        if (extra.length) {
          const english = wanted.size ? ` (English has ${listed([...wanted])}); check the spelling` : "";
          fail(file, e.line, `“${key}” has ${listed(extra)}, which English does not use${english}.`);
        }
      };

      for (const [key, e] of own) {
        const r = refEntries.get(key);
        if (r) {
          if (e.value.trim() !== "") compare(key, e, r, Boolean(pluralOf(refEntries, key)));
          continue;
        }
        const m = PLURAL.exec(key);
        const base = m && refEntries.get(`${m[1]}_other`);
        if (base) {
          if (e.value.trim() === "") continue;
          if (cats.has(m[2])) compare(key, e, base, true);
          else notes.push({ file, line: e.line, message: `“${key}” is a plural form (“${m[2]}”) that “${code}” does not use, so it is ignored.` });
          continue;
        }
        const elsewhere = SIDES.map((o) => [o, reference.sides[o].owner.get(key)]).find(([, f]) => f);
        let hint;
        if (elsewhere) hint = ` In English it is in ${elsewhere[0]}/${elsewhere[1]}: move it there.`;
        else {
          const limit = Math.max(1, Math.min(3, Math.ceil(key.length / 3)));
          const guess = [...refEntries.keys()]
            .filter((k) => !own.has(k))
            .map((k) => [k, distance(key, k)])
            .filter(([, d]) => d <= limit)
            .sort((a, b) => a[1] - b[1])[0]?.[0];
          hint = guess ? ` Did you mean “${guess}”?` : " Keys cannot be added or renamed in a translation: only the texts change.";
        }
        fail(file, e.line, `“${key}” does not exist in ${ENGLISH}/${side}/${n} (probably a typo in the key).${hint}`);
      }

      for (const key of refEntries.keys()) {
        if (!countable(refEntries, key, cats)) continue;
        stats.total++;
        const mine = own.get(key);
        const id = `${side}/${n}\u0000${key}`;
        if ((mine && mine.value.trim() !== "") || ancestor?.keys.has(id)) {
          stats.done++;
          result.keys.add(id);
        } else result.missing.push({ file: `${side}/${n}`, key });
      }
    }
    stats.percent = stats.total ? Math.floor((100 * stats.done) / stats.total) : 100;
  }
  return result;
};

export const checkDir = (root) => {
  if (!existsSync(root)) return { exists: false, root, languages: [], errors: 0, general: [] };
  const general = [];
  const dirs = [];
  for (const e of entriesOf(root)) {
    if (e.isDirectory()) dirs.push(e.name);
    else if (e.name.endsWith(".json")) {
      const code = basename(e.name, ".json");
      general.push({ file: join(root, e.name), line: 1, message: `“${e.name}” sits loose in the locales folder. Each language is a folder now: put it in locales/${code}/ and split it like ${ENGLISH}/ is split.` });
    }
  }
  if (!dirs.length && !general.length) return { exists: true, root, languages: [], errors: 0, general };
  if (!dirs.includes(REFERENCE)) {
    general.push({ file: root, line: 1, message: `The folder ${ENGLISH}/, the English reference every other language is compared with, is missing.` });
    return { exists: true, root, languages: [], errors: general.length, general };
  }

  const refErrors = [];
  const reference = readReference(root, refErrors);
  const english = { code: REFERENCE, dir: join(root, REFERENCE), errors: refErrors, notes: [], name: reference.name, reference: true, sides: {}, missing: [], keys: new Set() };
  if (refErrors.length) english.notes.push({ file: english.dir, line: 1, message: "The other languages are not compared with English until it is fixed." });
  const languages = [english];

  if (!refErrors.length) {
    const found = new Map();
    const order = dirs.filter((d) => d !== REFERENCE).sort((a, b) => a.split("-").length - b.split("-").length || (a < b ? -1 : 1));
    for (const code of order) {
      const one = checkLanguage({ root, code, reference, found });
      found.set(code, one);
      languages.push(one);
    }
  }
  const errors = general.length + languages.reduce((sum, l) => sum + l.errors.length, 0);
  return { exists: true, root, languages, errors, general };
};

const escapeData = (s) => s.replace(/%/g, "%25").replace(/\r/g, "%0D").replace(/\n/g, "%0A");
const escapeProperty = (s) => escapeData(s).replace(/:/g, "%3A").replace(/,/g, "%2C");
const slash = (p) => p.replace(/\\/g, "/");

export const report = (result, { annotate = false, cwd = process.cwd() } = {}) => {
  if (!result.exists) return { text: "There is no locales folder yet, so there is nothing to check.", markdown: "", annotations: [] };
  if (!result.languages.length && !result.general.length) return { text: "The locales folder has no languages yet, so there is nothing to check.", markdown: "", annotations: [] };

  const shown = (f) => slash(relative(cwd, f));
  const lines = [];
  const annotations = [];
  const problem = (e) => {
    lines.push(`  ERROR ${shown(e.file)} line ${e.line}: ${e.message}`);
    annotations.push(`::error file=${escapeProperty(shown(e.file))},line=${e.line},title=Language file::${escapeData(e.message)}`);
  };
  for (const e of result.general) problem(e);

  for (const l of result.languages) {
    lines.push(l.reference ? `${l.code} (the reference)` : `${l.code}${l.name ? ` — ${l.name}` : ""}`);
    for (const e of l.errors) problem(e);
    for (const e of l.notes) lines.push(`  note ${shown(e.file)} line ${e.line}: ${e.message}`);
    if (l.reference) continue;
    for (const side of SIDES) {
      const s = l.sides[side];
      if (s) lines.push(`  ${side}: ${s.percent}% translated (${s.done} of ${s.total})`);
    }
    if (!l.missing.length) continue;
    const via = l.parent ? ` (${l.parent} is used first)` : "";
    lines.push(`  warning: ${l.missing.length} text(s) still in English${via}, not an error:`);
    for (const m of l.missing.slice(0, 10)) lines.push(`    - ${m.file}: ${m.key}`);
    if (l.missing.length > 10) lines.push(`    … and ${l.missing.length - 10} more`);
    annotations.push(`::warning file=${escapeProperty(shown(l.dir))},title=Not translated yet::${escapeData(`${l.code}: ${l.missing.length} text(s) are not translated yet and show in ${l.parent ? `${l.parent} or ` : ""}English. This is not an error.`)}`);
  }
  lines.push("", result.errors ? `${result.errors} error(s) to fix.` : "No errors.");

  const md = ["## Languages", "", "| Language | Code | App | Shell | Errors |", "| :-- | :-- | --: | --: | --: |"];
  const cell = (l, side) => (l.reference ? "reference" : l.sides[side] ? `${l.sides[side].percent}% (${l.sides[side].done}/${l.sides[side].total})` : "—");
  for (const l of result.languages) md.push(`| ${l.name ?? "—"} | \`${l.code}\` | ${cell(l, "app")} | ${cell(l, "shell")} | ${l.errors.length} |`);
  for (const l of [{ code: "locales", errors: result.general }, ...result.languages].filter((one) => one.errors.length)) {
    md.push("", `### Errors in \`${l.code}\``, "");
    for (const e of l.errors) md.push(`- \`${shown(e.file)}\` line ${e.line}: ${e.message}`);
  }
  for (const l of result.languages) {
    if (!l.missing.length) continue;
    md.push("", `<details><summary>${l.missing.length} text(s) not translated in <code>${l.code}</code></summary>`, "");
    for (const m of l.missing) md.push(`- \`${m.file}\`: \`${m.key}\``);
    md.push("", "</details>");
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
