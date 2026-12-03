import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { dump, FAILSAFE_SCHEMA, load } from "js-yaml";

// komac update copies the last published locales, so the visible fields come from packaging/winget.
export const VISIBLE = ["PackageName", "Moniker", "Tags", "ShortDescription", "Description", "PackageUrl"];

const LOCALE = /\.locale\.[A-Za-z0-9-]+\.yaml$/;
const INSTALLER = /\.installer\.yaml$/;

const readAsStrings = (text) => load(text, { schema: FAILSAFE_SCHEMA }) ?? {};
const header = (text) => text.match(/^(?:#[^\n]*\r?\n|[ \t]*\r?\n)*/)[0];

const withKey = (manifest, key, value) => {
  if (key in manifest) return { ...manifest, [key]: value };
  const entries = Object.entries(manifest);
  const at = entries.findIndex(([name]) => name === "ManifestType");
  entries.splice(at < 0 ? entries.length : at, 0, [key, value]);
  return Object.fromEntries(entries);
};

export const overlay = (generated, reference) => {
  const from = readAsStrings(reference);
  let out = readAsStrings(generated);
  for (const field of ["PackageIdentifier", "PackageLocale"]) {
    if (from[field] !== out[field]) {
      throw new Error(`${field} is ${out[field]} in komac's manifest and ${from[field]} in packaging/winget`);
    }
  }
  for (const key of VISIBLE) {
    if (key in from) out = withKey(out, key, from[key]);
  }
  return header(generated) + dump(out, { lineWidth: -1 });
};

export const keepsProductCode = (installer, code) => {
  const manifest = readAsStrings(installer);
  const installers = manifest.Installers ?? [];
  return (
    installers.length > 0 &&
    installers.every((one) => {
      const entries = one.AppsAndFeaturesEntries ?? manifest.AppsAndFeaturesEntries ?? [];
      return (one.ProductCode ?? manifest.ProductCode) === code && entries.some((entry) => entry.ProductCode === code);
    })
  );
};

const named = (dir, pattern) =>
  readdirSync(dir)
    .filter((name) => pattern.test(name))
    .sort();

export const apply = (referenceDir, generatedDir) => {
  const wanted = named(referenceDir, LOCALE);
  const made = named(generatedDir, LOCALE);
  if (wanted.length === 0) throw new Error(`there is no locale in ${referenceDir} to take the visible fields from`);
  if (wanted.join("\n") !== made.join("\n")) {
    throw new Error(`packaging/winget has ${wanted.join(", ")} and komac wrote ${made.join(", ") || "no locale"}`);
  }
  for (const name of wanted) {
    const target = join(generatedDir, name);
    writeFileSync(target, overlay(readFileSync(target, "utf8"), readFileSync(join(referenceDir, name), "utf8")));
  }

  const [reference] = named(referenceDir, INSTALLER);
  const [installer] = named(generatedDir, INSTALLER);
  const code = reference && readAsStrings(readFileSync(join(referenceDir, reference), "utf8")).ProductCode;
  if (!code) throw new Error(`the installer manifest in ${referenceDir} names no ProductCode to look for`);
  if (!installer || !keepsProductCode(readFileSync(join(generatedDir, installer), "utf8"), code)) {
    throw new Error(
      `komac's installer manifest lost ProductCode ${code} or its AppsAndFeaturesEntries, so winget list and upgrade would not find the installed app`,
    );
  }
  return wanted;
};

if (import.meta.url === pathToFileURL(process.argv[1] ?? "").href) {
  const [referenceDir, generatedDir] = process.argv.slice(2);
  try {
    if (!referenceDir || !generatedDir) throw new Error("usage: winget-manifests.mjs <packaging/winget> <komac's version folder>");
    for (const name of apply(referenceDir, generatedDir)) console.log(`${name}: ${VISIBLE.join(", ")} from packaging/winget`);
  } catch (error) {
    console.error(`${process.env.GITHUB_ACTIONS ? "::error::" : ""}${error.message}`);
    process.exit(1);
  }
}
