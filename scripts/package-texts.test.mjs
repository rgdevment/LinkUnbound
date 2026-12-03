import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { filled, KEYS, msixLanguagesOf, RESERVED_NAMES, resw, textsOf, write } from "./package-texts.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const locales = join(here, "..", "locales");
const english = JSON.parse(readFileSync(join(locales, "en", "shell", "package.json"), "utf8"));
const template = readFileSync(join(here, "..", "app", "src-tauri", "msix", "AppxManifest.xml.in"), "utf8");

const tree = (languages) => {
  const root = mkdtempSync(join(tmpdir(), "package-texts-"));
  for (const [code, texts] of Object.entries(languages)) {
    mkdirSync(join(root, code, "shell"), { recursive: true });
    writeFileSync(join(root, code, "shell", "package.json"), JSON.stringify(texts));
  }
  return root;
};

const ENGLISH = {
  package_display_name: RESERVED_NAMES[0],
  package_short_description: "Short",
  package_long_description: "Long",
};

test("tauri.conf.json carries the English descriptions of locales/en, since Tauri reads it before any script runs", () => {
  const config = JSON.parse(readFileSync(join(here, "..", "app", "src-tauri", "tauri.conf.json"), "utf8"));
  assert.equal(config.bundle.shortDescription, english.package_short_description);
  assert.equal(config.bundle.longDescription, english.package_long_description);
});

test("English and Spanish each get their own texts from locales/", () => {
  const texts = textsOf(locales);
  assert.deepEqual(texts.get("en"), english);
  assert.equal(texts.get("es").package_short_description, "Elige qué navegador abre cada enlace");
  assert.equal(texts.get("es").package_display_name, english.package_display_name);
});

test("a key a language leaves out falls back to its base language, then to English", () => {
  const root = tree({
    en: ENGLISH,
    es: { package_short_description: "Corto" },
    "es-CL": { package_long_description: "Largo" },
    fr: { package_short_description: "   " },
  });
  try {
    const texts = textsOf(root);
    assert.deepEqual(texts.get("es-CL"), { package_display_name: RESERVED_NAMES[0], package_short_description: "Corto", package_long_description: "Largo" });
    assert.deepEqual(texts.get("es"), { ...ENGLISH, package_short_description: "Corto" });
    assert.deepEqual(texts.get("fr"), ENGLISH, "a blank text is a missing one");
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test("English without one of the keys stops the package", () => {
  const root = tree({ en: { package_display_name: RESERVED_NAMES[0], package_short_description: "Short" } });
  try {
    assert.throws(() => textsOf(root), /package_long_description/);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test("a name the Store has not reserved stops the package", () => {
  const root = tree({ en: ENGLISH, fr: { package_display_name: "Tabear - Sélecteur de navigateur" } });
  try {
    assert.throws(() => textsOf(root), /locales\/fr: package_display_name must be one of/);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test("the name the Store reserved before tabear no longer passes", () => {
  const root = tree({ en: { ...ENGLISH, package_display_name: "LinkUnbound - Browser Picker" } });
  try {
    assert.throws(() => textsOf(root), /locales\/en: package_display_name must be one of/);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test("every language in locales/ carries a reserved name", () => {
  for (const [code, texts] of textsOf(locales)) assert.ok(RESERVED_NAMES.includes(texts.package_display_name), code);
});

test("a description longer than Windows takes stops the package", () => {
  const root = tree({ en: ENGLISH, de: { package_short_description: "x".repeat(2049) } });
  try {
    assert.throws(() => textsOf(root), /locales\/de: package_short_description/);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test("a package.windows.json wording wins over package.json", () => {
  const root = tree({ en: ENGLISH });
  try {
    writeFileSync(join(root, "en", "shell", "package.windows.json"), JSON.stringify({ package_short_description: "Windows short" }));
    assert.equal(textsOf(root).get("en").package_short_description, "Windows short");
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test("English and Spanish keep the languages 1.x declared; any other goes in as its folder is named", () => {
  assert.deepEqual([...msixLanguagesOf(["en", "es", "fr", "pt-BR"]).values()], ["en-US", "es-ES", "fr", "pt-BR"]);
});

test("a folder named es-ES keeps that language, and es goes in as es", () => {
  assert.deepEqual(Object.fromEntries(msixLanguagesOf(["en", "es", "es-ES"])), { en: "en-US", es: "es", "es-ES": "es-ES" });
});

test("a .resw holds every key, with the text escaped for XML", () => {
  const out = resw({ ...ENGLISH, package_long_description: 'Tom & "Jerry" <3' });
  for (const key of KEYS) assert.match(out, new RegExp(`<data name="${key}" xml:space="preserve">`));
  assert.match(out, /<value>Tom &amp; &quot;Jerry&quot; &lt;3<\/value>/);
});

test("the manifest takes its name and descriptions from the resources, never as written", () => {
  assert.doesNotMatch(template, /Browser Picker|Choose which browser/);
  assert.match(template, /<DisplayName>ms-resource:package_display_name<\/DisplayName>/);
  assert.equal(template.match(/ms-resource:package_short_description/g).length, 2);
});

test("the package gets a .resw per language and the manifest lists them, English first", () => {
  const out = mkdtempSync(join(tmpdir(), "package-texts-out-"));
  try {
    writeFileSync(join(out, "AppxManifest.xml"), template);
    assert.deepEqual(write(locales, out), ["en-US", "es-ES"]);
    const manifest = readFileSync(join(out, "AppxManifest.xml"), "utf8");
    assert.match(manifest, /<Resources>\s*<Resource Language="en-US" \/>\s*<Resource Language="es-ES" \/>\s*<\/Resources>/);
    assert.doesNotMatch(manifest, /@RESOURCES@/);
    assert.match(readFileSync(join(out, "Strings", "en-US", "resources.resw"), "utf8"), /<value>Choose which browser opens every link<\/value>/);
    assert.match(readFileSync(join(out, "Strings", "es-ES", "resources.resw"), "utf8"), /<value>Elige qué navegador abre cada enlace<\/value>/);
  } finally {
    rmSync(out, { recursive: true, force: true });
  }
});

test("a manifest with nowhere to list the languages stops the package", () => {
  assert.throws(() => filled("<Package />", ["en-US"]), /@RESOURCES@/);
});
