import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { checkDir, parseJson, report, variablesOf } from "./locales.mjs";


const here = dirname(fileURLToPath(import.meta.url));
const fixture = (name) => join(here, "locales-fixtures", name);
const language = (name, code) => checkDir(fixture(name)).languages.find((l) => l.code === code);
const messages = (l) => l.errors.map((e) => `${e.file.replace(/\\/g, "/").split(`/${l.code}/`)[1] ?? ""}:${e.line}: ${e.message}`).join("\n");

test("a folder that does not exist has nothing to check and no errors", () => {
  const result = checkDir(join(here, "locales-fixtures", "nowhere"));
  assert.equal(result.errors, 0);
  assert.match(report(result).text, /nothing to check/);
});

test("a complete translation is clean and at 100% on both sides", () => {
  const es = language("valid", "es");
  assert.deepEqual(es.errors, []);
  assert.equal(es.sides.app.percent, 100);
  assert.equal(es.sides.shell.percent, 100);
  assert.equal(es.name, "Español");
  assert.equal(checkDir(fixture("valid")).errors, 0);
});

test("a language may add the plural forms English lacks, and may omit the ones it does not use", () => {
  assert.deepEqual(language("valid", "ru").errors, []);
  const ja = language("valid", "ja");
  assert.deepEqual(ja.errors, []);
  assert.equal(ja.sides.app.total, 4);
  assert.equal(ja.sides.app.percent, 100);
});

test("an empty file {} is valid and takes everything from its parent language", () => {
  const cl = language("empty-valid", "es-CL");
  assert.deepEqual(cl.errors, []);
  assert.equal(cl.parent, "es");
  assert.equal(cl.sides.app.percent, 100);
  assert.equal(cl.missing.length, 0);
});

test("missing and empty texts are progress, never an error", () => {
  const fr = language("incomplete", "fr");
  assert.deepEqual(fr.errors, []);
  assert.equal(fr.sides.app.done, 1);
  assert.equal(fr.sides.app.percent, 20);
  assert.equal(fr.sides.shell.percent, 50);
  assert.ok(fr.missing.some((m) => m.file === "app/settings.json" && m.key === "greeting"));
  assert.equal(checkDir(fixture("incomplete")).errors, 0);
});

test("a file English has and the language lacks is an error that says where to copy it from", () => {
  const es = language("missing-file", "es");
  assert.equal(es.errors.length, 1);
  assert.match(es.errors[0].message, /^es is missing shell\/tray\.json — copy it from locales\/en\/shell\/tray\.json/);
});

test("a file English does not have is an error", () => {
  const es = language("extra-file", "es");
  assert.equal(es.errors.length, 1);
  assert.match(es.errors[0].message, /^es has app\/extra\.json, which English does not have\. Delete it/);
});

test("a comma too many is found on the line of the comma", () => {
  assert.match(messages(language("broken", "de")), /^app\/settings\.json:4: .*comma after the last item/);
});

test("a comma missing is reported at the end of the previous line", () => {
  assert.match(messages(language("broken", "it")), /^app\/settings\.json:2: .*comma is missing/);
});

test("a quote left open is reported where the text starts", () => {
  assert.match(messages(language("broken", "pl")), /^app\/settings\.json:3: .*closing quote/);
});

test("a broken file does not stop the others from being compared", () => {
  assert.equal(checkDir(fixture("broken")).languages.length, 4);
});

test("other JSON slips come with a hint", () => {
  const hint = (text) => assert.throws(() => parseJson(text), (e) => e.line >= 1 && e.message.length > 20);
  hint("{'a': 'b'}");
  hint('{"a": “b”}');
  hint('{"a": "b" // note\n}');
  hint(String.raw`{"a": "C:\path"}`);
  hint('{"a": "b"');
  hint('{"a": "b"}}');
  hint('{"a" "b"}');
});

test("a key written twice in one file is an error", () => {
  assert.equal(parseJson('{\n"a": "1",\n"a": "2"\n}').duplicates[0].line, 3);
});

test("a key repeated in two files of the same side is an error naming the first file", () => {
  const out = messages(language("duplicate-key", "es"));
  assert.match(out, /^app\/settings\.json:2: .*“title” is also in app\/macos\.json/m);
});

test("a platform file may repeat the keys of its group and is not a repetition", () => {
  const result = checkDir(fixture("variant-valid"));
  assert.equal(result.errors, 0);
  assert.equal(language("variant-valid", "es").sides.app.total, 5);
});

test("a platform that does not exist is an error", () => {
  assert.match(messages(language("variant-bad-platform", "en")), /settings\.mac\.json:1: .*“mac” is not a platform.*macos, windows, linux/);
});

test("a platform file without its group file is an error", () => {
  assert.match(messages(language("variant-no-base", "en")), /preferences\.macos\.json:1: .*no app\/preferences\.json/);
});

test("a platform file can only replace keys its group has", () => {
  assert.match(messages(language("variant-extra-key", "en")), /settings\.macos\.json:2: .*“about” is not in app\/settings\.json/);
});

test("a lost, renamed or extra variable is named", () => {
  const out = messages(language("lost-variable", "es"));
  assert.match(out, /app\/settings\.json:3: .*greeting.*missing \{\{userName\}\}/);
  assert.match(out, /app\/settings\.json:5: .*files_other.*\{\{cuenta\}\}/);
  assert.match(out, /app\/macos\.json:2: .*about.*\{\{appName\}\}/);
});

test("a key English does not have is an error, with the likely key or the file it belongs to", () => {
  const out = messages(language("extra-key", "es"));
  assert.match(out, /app\/settings\.json:2: .*“titel”.*Did you mean “title”/);
  assert.match(out, /app\/settings\.json:3: .*“extra”/);
  assert.match(out, /shell\/tray\.json:3: .*“about”.*In English it is in app\/macos\.json: move it there/);
});

test("a group of keys or a number where a text goes is an error", () => {
  const out = messages(language("type-change", "es"));
  assert.match(out, /app\/settings\.json:2: .*“title” holds a group of keys/);
  assert.match(out, /app\/macos\.json:2: .*“about” holds a number/);
});

test("{} and a badly named variable are errors", () => {
  const out = messages(language("braces", "es"));
  assert.match(out, /app\/settings\.json:3: .*greeting.*lone \{ or \}/);
  assert.match(out, /app\/settings\.json:2: .*title.*\{\{ \}\}/);
  assert.match(out, /app\/macos\.json:2: .*about.*lone/);
});

test("a folder name that is not a language code is refused, with a suggestion", () => {
  assert.match(messages(language("bad-code", "pt_br")), /Did you mean “pt-BR”/);
});

test("meta.json is required and needs a name", () => {
  assert.match(language("no-meta", "es").errors[0].message, /^es is missing meta\.json — copy it from locales\/en\/meta\.json/);
  assert.match(messages(language("no-name", "es")), /meta\.json needs a “name”/);
});

test("loose files and strangers in a language folder are errors", () => {
  assert.match(checkDir(fixture("loose")).general[0].message, /“es\.json” sits loose.*locales\/es\//);
  assert.match(messages(language("stray", "es")), /“README\.md”, which is not part of a language/);
});

test("variables are read with their format and a leading dash", () => {
  assert.deepEqual(variablesOf("{{ appName }} {{- raw}} {{when, datetime}}").names, ["appName", "raw", "when"]);
  assert.deepEqual(variablesOf("{{Bad}} {{1}}").bad, ["{{Bad}}", "{{1}}"]);
});

test("the report writes annotations only on request, escaped, and a summary per language and side", () => {
  const result = checkDir(fixture("lost-variable"));
  assert.deepEqual(report(result).annotations, []);
  const { annotations, markdown, text } = report(result, { annotate: true });
  assert.ok(annotations.some((a) => a.startsWith("::error file=scripts/locales-fixtures/lost-variable/es/app/settings.json,line=3,")));
  assert.match(text, /app: 100% translated \(5 of 5\)/);
  assert.match(markdown, /\| Español \| `es` \| 100% \(5\/5\) \| 100% \(2\/2\) \| 3 \|/);
  const missing = report(checkDir(fixture("incomplete")), { annotate: true });
  assert.ok(missing.annotations.some((a) => a.startsWith("::warning file=")));
});

test("without the English folder nothing can be compared", () => {
  const dir = mkdtempSync(join(tmpdir(), "locales-"));
  try {
    mkdirSync(join(dir, "es"));
    const result = checkDir(dir);
    assert.equal(result.errors, 1);
    assert.match(result.general[0].message, /locales\/en\/.*missing/);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("the command exits 0 with no folder and 1 with an error", () => {
  const env = { ...process.env, GITHUB_ACTIONS: "", GITHUB_STEP_SUMMARY: "" };
  const run = (dir) => spawnSync(process.execPath, [join(here, "locales.mjs"), dir], { encoding: "utf8", env });
  assert.equal(run(join(here, "locales-fixtures", "nowhere")).status, 0);
  assert.equal(run(fixture("valid")).status, 0);
  const bad = run(fixture("lost-variable"));
  assert.equal(bad.status, 1);
  assert.match(bad.stdout, /ERROR .*settings\.json line 3/);
});
