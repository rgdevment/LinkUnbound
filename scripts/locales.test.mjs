import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { checkDir, parseJson, report, variablesOf } from "./locales.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const fixture = (name) => join(here, "locales-fixtures", name);
const only = (name, code) => checkDir(fixture(name)).files.find((f) => f.code === code);
const messages = (file) => file.errors.map((e) => `${e.line}: ${e.message}`).join("\n");

test("a folder that does not exist has nothing to check and no errors", () => {
  const result = checkDir(join(here, "locales-fixtures", "nowhere"));
  assert.equal(result.errors, 0);
  assert.match(report(result).text, /nothing to check/);
});

test("a complete translation is clean and at 100%", () => {
  const es = only("valid", "es");
  assert.deepEqual(es.errors, []);
  assert.equal(es.percent, 100);
  assert.equal(es.name, "Español");
});

test("a language may add the plural forms English lacks, and may omit the ones it does not use", () => {
  assert.deepEqual(only("valid", "ru").errors, []);
  const ja = only("valid", "ja");
  assert.deepEqual(ja.errors, []);
  assert.ok(!ja.missing.includes("settings.files_one"));
  assert.equal(ja.total, 5);
});

test("missing and empty texts are progress, never an error", () => {
  const fr = only("incomplete", "fr");
  assert.deepEqual(fr.errors, []);
  assert.equal(fr.done, 1);
  assert.equal(fr.percent, 16);
  assert.ok(fr.missing.includes("settings.greeting"));
  assert.equal(checkDir(fixture("incomplete")).errors, 0);
});

test("a comma too many is found on the line of the comma", () => {
  const de = only("broken", "de");
  assert.match(messages(de), /^5: .*comma after the last item/);
});

test("a comma missing is reported at the end of the previous line", () => {
  assert.match(messages(only("broken", "it")), /^4: .*comma is missing/);
});

test("a quote left open is reported where the text starts", () => {
  assert.match(messages(only("broken", "pl")), /^4: .*closing quote/);
});

test("a broken file does not stop the others from being compared", () => {
  assert.equal(checkDir(fixture("broken")).files.length, 4);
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

test("a key written twice is an error", () => {
  assert.equal(parseJson('{\n"a": "1",\n"a": "2"\n}').duplicates[0].line, 3);
});

test("a lost, renamed or extra variable is named", () => {
  const out = messages(only("lost-variable", "es"));
  assert.match(out, /4: .*settings\.greeting.*missing \{\{userName\}\}/);
  assert.match(out, /6: .*settings\.files_other.*\{\{cuenta\}\}/);
  assert.match(out, /8: .*macos\.about.*\{\{version\}\}/);
});

test("a key English does not have is an error, with the likely key", () => {
  const out = messages(only("extra-key", "es"));
  assert.match(out, /4: .*settings\.titel.*Did you mean “settings\.title”/);
  assert.match(out, /5: .*settings\.extra/);
});

test("a text turned into a section, or the other way round, is one error and not a pile", () => {
  const es = only("type-change", "es");
  const out = messages(es);
  assert.match(out, /3: .*“settings” is a section in en\.json/);
  assert.match(out, /4: .*“shell\.open” is a text in en\.json/);
  assert.match(out, /5: .*macos\.about.*a number/);
  assert.equal(es.errors.length, 3);
});

test("{} and a badly named variable are errors", () => {
  const out = messages(only("braces", "es"));
  assert.match(out, /3: .*settings\.greeting.*lone \{ or \}/);
  assert.match(out, /3: .*settings\.title.*\{\{ \}\}/);
  assert.match(out, /4: .*macos\.about.*lone/);
});

test("a file name that is not a language code is refused, with a suggestion", () => {
  assert.match(messages(only("bad-name", "pt_br")), /Did you mean “pt-BR\.json”/);
});

test("meta.name is required", () => {
  assert.match(messages(only("no-meta", "es")), /“meta” needs a “name”/);
});

test("variables are read with their format and a leading dash", () => {
  assert.deepEqual(variablesOf("{{ appName }} {{- raw}} {{when, datetime}}").names, ["appName", "raw", "when"]);
  assert.deepEqual(variablesOf("{{Bad}} {{1}}").bad, ["{{Bad}}", "{{1}}"]);
});

test("the report writes annotations only on request, escaped, and a summary table", () => {
  const result = checkDir(fixture("lost-variable"));
  assert.deepEqual(report(result).annotations, []);
  const { annotations, markdown } = report(result, { annotate: true });
  assert.ok(annotations.some((a) => a.startsWith("::error file=scripts/locales-fixtures/lost-variable/es.json,line=4,")));
  assert.ok(annotations.some((a) => a.startsWith("::warning file=")));
  assert.match(markdown, /\| Español \| `scripts\/locales-fixtures\/lost-variable\/es\.json` \| 66% \(4\/6\) \| 3 \|/);
});

test("without the English reference the other files are an error", () => {
  const dir = mkdtempSync(join(tmpdir(), "locales-"));
  try {
    writeFileSync(join(dir, "es.json"), '{ "meta": { "name": "Español" } }');
    const result = checkDir(dir);
    assert.equal(result.errors, 1);
    assert.match(result.files[0].errors[0].message, /en\.json.*missing/);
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
  assert.match(bad.stdout, /ERROR line 4/);
});
