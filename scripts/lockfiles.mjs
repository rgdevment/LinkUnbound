import { existsSync, readFileSync } from "node:fs";
import { load } from "js-yaml";

const FOLDERS = ["", "app/"];
const SETTINGS = new Set(["pmOnFail", "overrides", "allowBuilds"]);
// The lockfile names no registry, and pnpm runs a pnpmfile even when it runs no install script.
const UNSEEN = [".npmrc", ".pnpmfile.cjs", ".pnpmfile.mjs"];
const RELEASE = /^(?:@[a-z0-9._-]+\/)?[a-z0-9._-]+@\d+\.\d+\.\d+(?:[-+][0-9A-Za-z.+-]+)?$/i;

const read = (path) => load(readFileSync(path, "utf8"));

function lockProblems(lockfile) {
  const lock = read(lockfile);
  if (String(lock.lockfileVersion) !== "9.0") {
    return [`${lockfile} is lockfileVersion ${lock.lockfileVersion}, and this reads 9.0`];
  }
  const found = [];
  for (const [name, entry] of Object.entries(lock.packages ?? {})) {
    const { integrity, ...elsewhere } = entry.resolution ?? {};
    if (!RELEASE.test(name) || Object.keys(elsewhere).length > 0) {
      found.push(`${lockfile}: ${name} is not its own tarball on the npm registry`);
    }
    if (!integrity?.startsWith("sha512-")) {
      found.push(`${lockfile}: ${name} carries no sha512 to check it against`);
    }
  }
  return found;
}

function settingProblems(file) {
  const said = read(file);
  return [
    ...Object.keys(said)
      .filter((key) => !SETTINGS.has(key))
      .map((key) => `${file}: ${key} could change where a package comes from or what it runs`),
    ...Object.entries(said.allowBuilds ?? {})
      .filter(([, may]) => may !== false)
      .map(([name]) => `${file}: ${name} runs a script when it is installed`),
  ];
}

const problems = FOLDERS.flatMap((at) => [
  ...lockProblems(`${at}pnpm-lock.yaml`),
  ...settingProblems(`${at}pnpm-workspace.yaml`),
  ...UNSEEN.filter((one) => existsSync(`${at}${one}`)).map(
    (one) => `${at}${one} could change where a package comes from or run code when it is installed`,
  ),
]);
for (const said of problems) {
  console.log(process.env.GITHUB_ACTIONS ? `::error::${said}` : `x  ${said}`);
}
if (problems.length > 0) process.exit(1);
console.log("ok both lockfiles: each package is its own registry tarball, and none runs an install script");
