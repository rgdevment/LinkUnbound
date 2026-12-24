import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { nsisLanguagesOf, nsisString, plistString, render, TAURI_STRINGS, write } from "./bundle-texts.mjs";
import { checkDir } from "./locales.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const repo = join(here, "..");
const locales = join(repo, "locales");

const english = (file) => JSON.parse(readFileSync(join(locales, "en", "shell", file), "utf8"));

const scratch = (languages) => {
  const root = mkdtempSync(join(tmpdir(), "bundle-texts-"));
  for (const [code, files] of Object.entries(languages)) {
    mkdirSync(join(root, code, "shell"), { recursive: true });
    for (const [file, texts] of Object.entries(files)) writeFileSync(join(root, code, "shell", file), JSON.stringify(texts));
  }
  return root;
};

const withEnglish = (others) =>
  scratch({ en: { "installer.json": english("installer.json"), "macos_system.json": english("macos_system.json") }, ...others });

const line = (nsh, name) => nsh.split("\n").find((l) => l.startsWith(`LangString ${name} `));

test("the repository's languages are clean, so the bundle can be built from them", () => {
  assert.equal(checkDir(locales).errors, 0);
});

test("English and Spanish each get every installer string, in their own language table", () => {
  const { nsis } = render(locales);
  assert.deepEqual([...nsis.keys()], ["English", "Spanish"]);
  const keys = Object.keys(english("installer.json"));
  for (const [name, nsh] of nsis) {
    const strings = nsh.split("\n").filter((l) => l.startsWith("LangString "));
    assert.equal(strings.length, keys.length, name);
    assert.ok(strings.every((l) => l.includes(`\${LANG_${name.toUpperCase()}}`)), name);
    assert.doesNotMatch(nsh, /\{\{/, `${name} keeps a {{variable}} NSIS would print as is`);
  }
  assert.equal(line(nsis.get("English"), "createDesktop"), 'LangString createDesktop ${LANG_ENGLISH} "Create desktop shortcut"');
  assert.match(line(nsis.get("Spanish"), "createDesktop"), /"Crear un acceso directo en el escritorio"$/);
});

test("Tauri's strings keep Tauri's names, and the hooks' strings keep their keys", () => {
  const spanish = render(locales).nsis.get("Spanish");
  for (const name of Object.values(TAURI_STRINGS)) assert.ok(line(spanish, name), name);
  assert.ok(line(spanish, "chooseHowToInstall"));
  assert.match(line(spanish, "installer_register_failed"), /\(código \$0\)"$/);
});

test("each variable becomes what NSIS fills it with, per string", () => {
  const { nsis } = render(locales);
  const en = nsis.get("English");
  assert.match(line(en, "alreadyInstalledLong"), /"\$\{PRODUCTNAME\} \$\{VERSION\} is already installed/);
  assert.match(line(en, "appRunning"), /"\$\{PRODUCTNAME\} is currently running/);
  assert.match(line(en, "olderOrUnknownVersionInstalled"), /An \$R4 version/);
  assert.match(line(en, "webview2DownloadError"), /- \$0"$/);
  assert.match(line(en, "webview2InstallError"), /exit code \$1"$/);
});

test("NSIS's own characters are escaped before the variables go in", () => {
  assert.equal(nsisString("installer_older", 'Pay $5 "now"\nor\tlater'), 'Pay $$5 $\\"now$\\"$\\r$\\nor$\\tlater');
  assert.equal(nsisString("installer_app_running", "{{productName}} costs $1"), "${PRODUCTNAME} costs $$1");
  assert.throws(() => nsisString("installer_older", "{{browser}}"), /\{\{browser\}\} has no value/);
});

test("a key a language lacks falls back to English", () => {
  const root = withEnglish({ es: { "installer.json": { installer_older: "anterior" }, "macos_system.json": {} } });
  try {
    const { nsis, macos } = render(root);
    const spanish = nsis.get("Spanish");
    assert.match(line(spanish, "older"), /"anterior"$/);
    assert.match(line(spanish, "createDesktop"), /"Create desktop shortcut"$/);
    assert.match(line(spanish, "installer_legacy_kept"), /"LinkUnbound 1.x was left in place"$/);
    assert.match(macos.get("es"), /^"Web document" = "Web document";$/m);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test("a regional language with no base takes what it leaves out, or empty, from English", () => {
  const root = withEnglish({
    es: { "installer.json": { installer_unknown: "desconocida" }, "macos_system.json": {} },
    "es-CL": { "installer.json": { installer_older: "más vieja", installer_unknown: " " }, "macos_system.json": {} },
  });
  try {
    const { macos } = render(root);
    assert.deepEqual([...macos.keys()], ["en", "es", "es-CL"]);
    rmSync(join(root, "es"), { recursive: true });
    const chile = render(root).nsis.get("Spanish");
    assert.match(line(chile, "older"), /"más vieja"$/);
    assert.match(line(chile, "unknown"), /"unknown"$/);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test("a region's texts come before its base's when both exist", () => {
  const root = withEnglish({
    es: { "installer.json": {}, "macos_system.json": { macos_web_document_type: "Documento web" } },
    "es-CL": { "installer.json": {}, "macos_system.json": {} },
    "es-MX": { "installer.json": {}, "macos_system.json": { macos_web_document_type: "Documento de internet" } },
  });
  try {
    const { macos } = render(root);
    assert.match(macos.get("es-CL"), /"Web document" = "Documento web";/);
    assert.match(macos.get("es-MX"), /"Web document" = "Documento de internet";/);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test("a platform file replaces texts of its group on that platform only", () => {
  const root = withEnglish({
    es: {
      "installer.json": { installer_older: "anterior" },
      "installer.windows.json": { installer_older: "previa" },
      "macos_system.json": { macos_web_document_type: "Documento web" },
      "macos_system.macos.json": { macos_web_document_type: "Documento de la web" },
    },
  });
  try {
    const { nsis, macos } = render(root);
    assert.match(line(nsis.get("Spanish"), "older"), /"previa"$/);
    assert.match(macos.get("es"), /^"Web document" = "Documento de la web";$/m);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test("each code finds its NSIS language, a base before a region, and the rest is said aloud", () => {
  const said = [];
  const chosen = nsisLanguagesOf(["en", "es", "es-CL", "pt-BR", "pt-PT", "zh-Hant-TW", "xx", "en-GB"], (m) => said.push(m));
  assert.deepEqual(Object.fromEntries(chosen), {
    English: "en",
    Spanish: "es",
    PortugueseBR: "pt-BR",
    Portuguese: "pt-PT",
    TradChinese: "zh-Hant-TW",
  });
  assert.equal(said.length, 3);
  assert.match(said.join("\n"), /xx has no language in NSIS/);
  assert.match(said.join("\n"), /es-CL and es are both Spanish to NSIS; the Windows installer uses es/);
  assert.match(said.join("\n"), /en-GB and en are both English/);
});

test("a language NSIS does not know is left out of the installer with a warning", () => {
  const root = withEnglish({ tlh: { "installer.json": {}, "macos_system.json": {} } });
  try {
    const said = [];
    const { nsis, macos } = render(root, { warn: (m) => said.push(m) });
    assert.deepEqual([...nsis.keys()], ["English"]);
    assert.deepEqual([...macos.keys()], ["en", "tlh"]);
    assert.match(said[0], /tlh has no language in NSIS/);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test("a string Tauri's template needs and English lacks stops the build", () => {
  const { installer_older: _, ...rest } = english("installer.json");
  const root = scratch({ en: { "installer.json": rest, "macos_system.json": english("macos_system.json") } });
  try {
    assert.throws(() => render(root), /has no installer_older, which Tauri's installer needs/);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test("macOS gets an InfoPlist.strings per language, with the document type keyed by its English name", () => {
  const { macos } = render(locales);
  assert.deepEqual([...macos.keys()], ["en", "es"]);
  const es = macos.get("es");
  assert.match(es, /^"NSDesktopFolderUsageDescription" = "TaBear abre .*Escritorio\.";$/m);
  assert.match(es, /^"NSDocumentsFolderUsageDescription" = ".*";$/m);
  assert.match(es, /^"NSDownloadsFolderUsageDescription" = ".*";$/m);
  assert.match(es, /^"Web document" = "Documento web";$/m);
  assert.match(macos.get("en"), /^"Web document" = "Web document";$/m);
  assert.equal(plistString('say "hi"\\\nbye'), 'say \\"hi\\"\\\\\\nbye');
});

test("Info.plist says in English what en/shell/macos_system.json says", () => {
  const plist = readFileSync(join(repo, "app", "src-tauri", "Info.plist"), "utf8");
  const value = (key) => new RegExp(`<key>${key}</key>\\s*<string>([^<]*)</string>`).exec(plist)?.[1];
  const en = english("macos_system.json");
  assert.equal(value("NSAppDataUsageDescription"), en.macos_app_data_usage);
  assert.equal(value("NSDesktopFolderUsageDescription"), en.macos_desktop_folder_usage);
  assert.equal(value("NSDocumentsFolderUsageDescription"), en.macos_documents_folder_usage);
  assert.equal(value("NSDownloadsFolderUsageDescription"), en.macos_downloads_folder_usage);
  assert.equal(value("CFBundleTypeName"), en.macos_web_document_type);
});

test("the files land where tauri.conf.json looks, and a language taken away leaves nothing behind", () => {
  const out = mkdtempSync(join(tmpdir(), "bundle-out-"));
  try {
    mkdirSync(join(out, "macos", "fr.lproj"), { recursive: true });
    write(locales, out);
    const entry = readFileSync(join(out, "nsis", "languages.nsh"), "utf8");
    assert.notEqual(entry.charCodeAt(0), 0xfeff, "Tauri adds the BOM to the file it copies");
    assert.match(entry, /^!insertmacro MUI_LANGUAGE "Spanish"$/m);
    assert.doesNotMatch(entry, /MUI_LANGUAGE "English"/);
    assert.ok(entry.includes(`!include "${join(out, "nsis", "English.nsh")}"`));
    assert.ok(entry.includes(`!include "${join(out, "nsis", "Spanish.nsh")}"`));
    assert.equal(readFileSync(join(out, "nsis", "Spanish.nsh"), "utf8").charCodeAt(0), 0xfeff);
    assert.match(readFileSync(join(out, "macos", "es.lproj", "InfoPlist.strings"), "utf8"), /Documento web/);
    assert.throws(() => readFileSync(join(out, "macos", "fr.lproj", "InfoPlist.strings")));

    const conf = JSON.parse(readFileSync(join(repo, "app", "src-tauri", "tauri.conf.json"), "utf8"));
    assert.equal(conf.build.beforeBundleCommand, "node ../scripts/bundle-texts.mjs");
    assert.deepEqual(conf.bundle.windows.nsis.languages, ["English"]);
    assert.deepEqual(conf.bundle.windows.nsis.customLanguageFiles, { English: "gen/locales/nsis/languages.nsh" });
    assert.deepEqual(conf.bundle.macOS.files, { Resources: "gen/locales/macos" });
  } finally {
    rmSync(out, { recursive: true, force: true });
  }
});
