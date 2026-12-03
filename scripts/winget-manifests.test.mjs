import assert from "node:assert/strict";
import { cpSync, mkdtempSync, readFileSync, rmSync, unlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { FAILSAFE_SCHEMA, load } from "js-yaml";
import { apply, keepsProductCode, overlay, VISIBLE } from "./winget-manifests.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const packaging = join(here, "..", "packaging", "winget");
const published = join(here, "winget-fixtures", "2.14.0");
const ID = "rgdevment.LinkUnbound";

const text = (dir, kind) => readFileSync(join(dir, `${ID}.${kind}.yaml`), "utf8");
const parsed = (yaml) => load(yaml, { schema: FAILSAFE_SCHEMA });
const without = (manifest, keys) => Object.fromEntries(Object.entries(manifest).filter(([key]) => !keys.includes(key)));

const komacOutput = () => {
  const dir = mkdtempSync(join(tmpdir(), "winget-manifests-"));
  cpSync(published, dir, { recursive: true });
  return dir;
};

test("the default locale takes the six visible fields from packaging/winget and keeps everything komac wrote", () => {
  const before = parsed(text(published, "locale.en-US"));
  const reference = parsed(text(packaging, "locale.en-US"));
  const result = overlay(text(published, "locale.en-US"), text(packaging, "locale.en-US"));
  const after = parsed(result);

  for (const key of VISIBLE) assert.deepEqual(after[key], reference[key], key);
  assert.deepEqual(without(after, VISIBLE), without(before, VISIBLE));
  assert.equal(after.PackageName, "tabear");
  assert.equal(after.Moniker, "linkunbound");
  assert.equal(after.ReleaseNotes, before.ReleaseNotes);
  assert.match(result, /^# Created with komac v2\.16\.0\n# yaml-language-server: /);
});

test("a locale whose reference has no Moniker is not given one", () => {
  const before = parsed(text(published, "locale.es"));
  const after = parsed(overlay(text(published, "locale.es"), text(packaging, "locale.es")));

  assert.equal("Moniker" in after, false);
  assert.equal(after.PackageName, "tabear");
  assert.equal(after.PackageUrl, "https://www.tabear.app/es/");
  assert.ok(after.Tags.includes("tabear") && after.Tags.includes("linkunbound"));
  assert.deepEqual(without(after, VISIBLE), without(before, VISIBLE));
});

test("a field komac left out goes in before ManifestType", () => {
  const generated = text(published, "locale.en-US").replace(/^Moniker: .*\n/m, "");
  const after = parsed(overlay(generated, text(packaging, "locale.en-US")));
  const keys = Object.keys(after);

  assert.equal(after.Moniker, "linkunbound");
  assert.equal(keys.indexOf("Moniker"), keys.indexOf("ManifestType") - 1);
});

test("a version that looks like a number comes out quoted, so it is still a string", () => {
  const generated = text(published, "locale.es").replace("PackageVersion: 2.14.0", "PackageVersion: 3.10");
  const result = overlay(generated, text(packaging, "locale.es"));

  assert.match(result, /^PackageVersion: '3\.10'$/m);
  assert.equal(load(result).PackageVersion, "3.10");
});

test("a reference for another locale is refused", () => {
  assert.throws(
    () => overlay(text(published, "locale.es"), text(packaging, "locale.en-US")),
    /PackageLocale is es in komac's manifest and en-US/,
  );
});

test("the ProductCode is found at the root, on each installer, or not at all", () => {
  const rooted = text(published, "installer");
  assert.equal(keepsProductCode(rooted, "LinkUnbound"), true);
  assert.equal(keepsProductCode(rooted, "tabear"), false);

  const perInstaller = [
    "PackageIdentifier: rgdevment.LinkUnbound",
    "Installers:",
    "- Architecture: x64",
    "  ProductCode: LinkUnbound",
    "  AppsAndFeaturesEntries:",
    "  - DisplayName: tabear",
    "    ProductCode: LinkUnbound",
    "ManifestType: installer",
  ].join("\n");
  assert.equal(keepsProductCode(perInstaller, "LinkUnbound"), true);

  assert.equal(keepsProductCode(rooted.replace(/^AppsAndFeaturesEntries:\n- ProductCode: LinkUnbound\n/m, ""), "LinkUnbound"), false);
  assert.equal(keepsProductCode(rooted.replace(/^ProductCode: LinkUnbound\n/m, ""), "LinkUnbound"), false);
  assert.equal(keepsProductCode(rooted.replace("- Architecture: x64", "- Architecture: x64\n  ProductCode: Other"), "LinkUnbound"), false);
  assert.equal(keepsProductCode("ManifestType: installer\n", "LinkUnbound"), false);
});

test("apply rewrites every locale of komac's folder and checks its installer", (t) => {
  const dir = komacOutput();
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const installer = text(dir, "installer");

  assert.deepEqual(apply(packaging, dir), [`${ID}.locale.en-US.yaml`, `${ID}.locale.es.yaml`]);
  assert.equal(parsed(text(dir, "locale.en-US")).PackageName, "tabear");
  assert.equal(parsed(text(dir, "locale.es")).PackageName, "tabear");
  assert.equal(text(dir, "installer"), installer);
});

test("apply refuses a komac folder whose locales are not the ones in packaging/winget", (t) => {
  const dir = komacOutput();
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  unlinkSync(join(dir, `${ID}.locale.es.yaml`));

  assert.throws(() => apply(packaging, dir), /packaging\/winget has .*locale\.es\.yaml and komac wrote .*locale\.en-US\.yaml$/);
});

test("apply refuses an installer that lost its ProductCode", (t) => {
  const dir = komacOutput();
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  writeFileSync(join(dir, `${ID}.installer.yaml`), text(dir, "installer").replace(/^ProductCode: LinkUnbound\n/m, ""));

  assert.throws(() => apply(packaging, dir), /lost ProductCode LinkUnbound/);
});

test("packaging/winget shows tabear and keeps the LinkUnbound moniker and ProductCode", () => {
  const english = parsed(text(packaging, "locale.en-US"));
  const spanish = parsed(text(packaging, "locale.es"));

  assert.equal(english.Moniker, "linkunbound");
  for (const locale of [english, spanish]) {
    assert.equal(locale.PackageName, "tabear");
    assert.ok(locale.Tags.includes("tabear") && locale.Tags.includes("linkunbound"));
    assert.match(locale.Description, /^tabear \(/);
  }
  assert.equal(parsed(text(packaging, "installer")).ProductCode, "LinkUnbound");
  assert.equal(keepsProductCode(text(packaging, "installer"), "LinkUnbound"), true);
});
