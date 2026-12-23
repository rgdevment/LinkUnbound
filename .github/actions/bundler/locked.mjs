import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";

// Read by hand: nothing is installed where this runs, so there is no YAML parser to ask.
const ENTRY =
  /^ {2}'(@tauri-apps\/cli(?:-[a-z0-9-]+)?)@([^'()]+)':\r?\n {4}resolution: \{integrity: (sha512-[^\s,}]+)\}/gm;

export const lockedCli = (lockfile) =>
  new Map(
    [...readFileSync(lockfile, "utf8").matchAll(ENTRY)].map(([, name, version, integrity]) => [
      name,
      { version, integrity },
    ]),
  );

if (import.meta.url === pathToFileURL(process.argv[1] ?? "").href) {
  console.log(lockedCli(process.argv[2]).get("@tauri-apps/cli")?.version ?? "");
}
