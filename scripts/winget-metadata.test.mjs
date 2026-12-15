import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath } from "node:url";
import { apply, blocks, overlay } from "./winget-metadata.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const script = join(here, "winget-metadata.mjs");
const realMetadata = join(here, "..", "app", "src-tauri", "winget");
const dirs = [];

after(() => {
  for (const dir of dirs) rmSync(dir, { recursive: true, force: true });
});

const crlf = (text) => text.replace(/\n/g, "\r\n");

const enUS = `# Created with komac v2.16.0
# yaml-language-server: $schema=https://aka.ms/winget-manifest.defaultLocale.1.12.0.schema.json

PackageIdentifier: rgdevment.LinkUnbound
PackageVersion: 2.19.0
PackageLocale: en-US
Publisher: rgdevment
License: GPL-3.0
ShortDescription: Choose which browser opens every link.
Description: |-
  tabear (formerly LinkUnbound) puts itself between a link and your browsers, so every link
  opens where you want it.
Moniker: linkunbound
Tags:
- browser
- linkunbound
- utility
ReleaseNotes: |-
  v2.19.0
  tabear comes to Linux and knows your browser profiles.
  - Your profiles, everywhere: tabear reads the profiles of Chrome, Edge,
    Brave and the other Chromium browsers.
ManifestType: defaultLocale
ManifestVersion: 1.12.0
`;

const es = `# Created with komac v2.16.0
# yaml-language-server: $schema=https://aka.ms/winget-manifest.locale.1.12.0.schema.json

PackageIdentifier: rgdevment.LinkUnbound
PackageVersion: 2.19.0
PackageLocale: es
Publisher: rgdevment
License: GPL-3.0-only
ShortDescription: Elige con qué navegador se abre cada enlace.
Description: |-
  tabear (antes LinkUnbound) se pone entre un enlace y tus navegadores para que cada enlace
  abra donde tú quieres.
Tags:
- enlaces
- tabear
ManifestType: locale
ManifestVersion: 1.12.0
`;

const metadata = `# header comment
Moniker: tabear
Tags:
- browser
- tabear
# comment between keys
Description: |-
  New text line one
  New text line two
InstallationNotes: |-
  Updates itself.
ReleaseNotesUrl: https://example.com/releases/tag/v{{version}}
Documentations:
- DocumentLabel: Help
  DocumentUrl: https://example.com/docs
`;

const keyNames = (text) => blocks(text).keys.map((b) => b.key);

test("replaces an existing scalar key", () => {
  const out = overlay(enUS, metadata);
  assert.match(out, /^Moniker: tabear$/m);
  assert.doesNotMatch(out, /linkunbound$/m);
});

test("replaces a list key wholesale", () => {
  const out = overlay(enUS, metadata);
  assert.ok(out.includes("Tags:\n- browser\n- tabear\nReleaseNotes:"));
  assert.doesNotMatch(out, /- utility/);
});

test("replaces a block scalar", () => {
  const out = overlay(enUS, metadata);
  assert.ok(out.includes("Description: |-\n  New text line one\n  New text line two\nMoniker:"));
  assert.doesNotMatch(out, /puts itself between/);
});

test("inserts missing keys before ManifestType and keeps the manifest keys last", () => {
  const keys = keyNames(overlay(enUS, metadata));
  for (const key of ["InstallationNotes", "Documentations", "ReleaseNotesUrl"]) {
    assert.ok(keys.indexOf(key) > keys.indexOf("ReleaseNotes"));
    assert.ok(keys.indexOf(key) < keys.indexOf("ManifestType"));
  }
  assert.deepEqual(keys.slice(-2), ["ManifestType", "ManifestVersion"]);
});

test("leaves keys absent from the metadata and the header comments untouched", () => {
  const out = overlay(enUS, metadata);
  assert.ok(out.startsWith("# Created with komac v2.16.0\n# yaml-language-server:"));
  for (const line of ["PackageVersion: 2.19.0", "PackageLocale: en-US", "PackageIdentifier: rgdevment.LinkUnbound"]) {
    assert.ok(out.includes(`${line}\n`));
  }
  const notes = enUS.slice(enUS.indexOf("ReleaseNotes:"), enUS.indexOf("ManifestType:"));
  assert.ok(out.includes(notes));
});

test("replaces {{version}} with the PackageVersion", () => {
  const out = overlay(enUS, metadata);
  assert.match(out, /^ReleaseNotesUrl: https:\/\/example\.com\/releases\/tag\/v2\.19\.0$/m);
  assert.doesNotMatch(out, /\{\{version\}\}/);
});

test("keeps CRLF manifests CRLF and LF manifests LF", () => {
  const withCrlf = overlay(crlf(enUS), metadata);
  assert.ok(withCrlf.includes("\r\n"));
  assert.ok(!/(^|[^\r])\n/.test(withCrlf));
  const withLf = overlay(enUS, metadata);
  assert.ok(!withLf.includes("\r"));
});

test("is idempotent", () => {
  const once = overlay(enUS, metadata);
  assert.equal(overlay(once, metadata), once);
  const onceCrlf = overlay(crlf(es), metadata);
  assert.equal(overlay(onceCrlf, metadata), onceCrlf);
});

test("rejects metadata that names keys owned by komac", () => {
  for (const key of ["PackageIdentifier", "PackageVersion", "PackageLocale", "ManifestType", "ManifestVersion"]) {
    assert.throws(() => overlay(enUS, `${key}: x\n`), /belongs to komac/);
  }
});

test("throws when the manifest has no PackageVersion", () => {
  assert.throws(() => overlay(enUS.replace("PackageVersion: 2.19.0\n", ""), metadata), /no PackageVersion/);
});

test("comment lines in the metadata do not leak into the output", () => {
  const out = overlay(enUS, metadata);
  assert.doesNotMatch(out, /header comment/);
  assert.doesNotMatch(out, /comment between keys/);
});

function manifestDir(files) {
  const dir = mkdtempSync(join(tmpdir(), "winget-metadata-"));
  dirs.push(dir);
  for (const [name, text] of Object.entries(files)) writeFileSync(join(dir, name), text);
  return dir;
}

test("apply lays the real metadata over both locale manifests", () => {
  const dir = manifestDir({
    "rgdevment.LinkUnbound.locale.en-US.yaml": crlf(enUS),
    "rgdevment.LinkUnbound.locale.es.yaml": crlf(es),
  });
  const written = apply(realMetadata, dir);
  assert.equal(written.length, 2);
  const en = readFileSync(join(dir, "rgdevment.LinkUnbound.locale.en-US.yaml"), "utf8");
  const sp = readFileSync(join(dir, "rgdevment.LinkUnbound.locale.es.yaml"), "utf8");
  assert.match(en, /^Moniker: tabear\r$/m);
  assert.doesNotMatch(sp, /Moniker/);
  assert.match(en, /^License: GPL-3\.0-only\r$/m);
  assert.match(sp, /^License: GPL-3\.0-only\r$/m);
  assert.match(en, /releases\/tag\/v2\.19\.0\r$/m);
});

test("apply throws when a locale file is missing in the manifest dir", () => {
  const dir = manifestDir({ "rgdevment.LinkUnbound.locale.en-US.yaml": enUS });
  assert.throws(() => apply(realMetadata, dir), /ENOENT/);
});

test("apply throws when the metadata dir has no locale files", () => {
  const dir = manifestDir({});
  mkdirSync(join(dir, "sub"));
  assert.throws(() => apply(join(dir, "sub"), dir), /no locale/);
});

test("the CLI exits 2 without arguments", () => {
  const result = spawnSync(process.execPath, [script], { encoding: "utf8" });
  assert.equal(result.status, 2);
  assert.match(result.stderr, /usage/);
});

test("the CLI applies the metadata", () => {
  const dir = manifestDir({
    "rgdevment.LinkUnbound.locale.en-US.yaml": enUS,
    "rgdevment.LinkUnbound.locale.es.yaml": es,
  });
  const result = spawnSync(process.execPath, [script, realMetadata, dir], { encoding: "utf8" });
  assert.equal(result.status, 0, result.stderr);
  assert.match(readFileSync(join(dir, "rgdevment.LinkUnbound.locale.en-US.yaml"), "utf8"), /^Moniker: tabear$/m);
});
