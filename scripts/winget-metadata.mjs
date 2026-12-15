// komac update copies every text field from the previous version; this writes ours over them.
import { readFileSync, readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const IDENTIFIER = "rgdevment.LinkUnbound";
const OWNED_BY_KOMAC = new Set(["PackageIdentifier", "PackageVersion", "PackageLocale", "ManifestType", "ManifestVersion"]);
const TOP_LEVEL_KEY = /^([A-Za-z][A-Za-z0-9]*):(?:\s|$)/;

export function blocks(text) {
  const lines = text.replace(/\r\n/g, "\n").split("\n");
  if (lines.at(-1) === "") lines.pop();
  const head = [];
  const keys = [];
  for (const line of lines) {
    const key = TOP_LEVEL_KEY.exec(line);
    if (key) keys.push({ key: key[1], lines: [line] });
    else if (keys.length === 0) head.push(line);
    else if (line === "" || line.startsWith(" ") || line.startsWith("-")) keys.at(-1).lines.push(line);
    else if (!line.startsWith("#")) throw new Error(`unexpected line at the top level: ${line}`);
  }
  return { head, keys };
}

function versionOf(target) {
  const line = target.keys.find((b) => b.key === "PackageVersion")?.lines[0];
  if (!line) throw new Error("the manifest has no PackageVersion");
  return line.slice(line.indexOf(":") + 1).trim();
}

export function overlay(manifest, metadata) {
  const target = blocks(manifest);
  const version = versionOf(target);
  for (const block of blocks(metadata).keys) {
    if (OWNED_BY_KOMAC.has(block.key)) throw new Error(`${block.key} belongs to komac, not to the metadata`);
    const replacement = { key: block.key, lines: block.lines.map((l) => l.replaceAll("{{version}}", version)) };
    const at = target.keys.findIndex((b) => b.key === block.key);
    if (at >= 0) target.keys[at] = replacement;
    else {
      const manifestType = target.keys.findIndex((b) => b.key === "ManifestType");
      target.keys.splice(manifestType < 0 ? target.keys.length : manifestType, 0, replacement);
    }
  }
  const eol = manifest.includes("\r\n") ? "\r\n" : "\n";
  return [...target.head, ...target.keys.flatMap((b) => b.lines)].join(eol) + eol;
}

export function apply(metadataDir, manifestDir) {
  const sources = readdirSync(metadataDir).filter((name) => /^locale\.[A-Za-z-]+\.yaml$/.test(name));
  if (sources.length === 0) throw new Error(`no locale.*.yaml in ${metadataDir}`);
  return sources.map((source) => {
    const file = join(manifestDir, `${IDENTIFIER}.${source}`);
    const metadata = readFileSync(join(metadataDir, source), "utf8");
    writeFileSync(file, overlay(readFileSync(file, "utf8"), metadata));
    return file;
  });
}

if (process.argv[1]?.endsWith("winget-metadata.mjs")) {
  const [metadataDir, manifestDir] = process.argv.slice(2);
  if (!metadataDir || !manifestDir) {
    console.error("usage: node scripts/winget-metadata.mjs <metadata-dir> <manifest-dir>");
    process.exit(2);
  }
  for (const file of apply(metadataDir, manifestDir)) console.log(`${file}: metadata applied`);
}
