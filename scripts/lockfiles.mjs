import { readFileSync } from "node:fs";

const LOCKFILES = ["package-lock.json", "app/package-lock.json"];
const REGISTRY = "https://registry.npmjs.org/";
const MAY_RUN_AT_INSTALL = new Set(["fsevents"]);

const nameOf = (path) => path.slice(path.lastIndexOf("node_modules/") + "node_modules/".length);

const tarballOf = (name, version) => {
  const base = name.slice(name.lastIndexOf("/") + 1);
  return `${REGISTRY}${name}/-/${base}-${version}.tgz`;
};

function problemsIn(lockfile) {
  const lock = JSON.parse(readFileSync(lockfile, "utf8"));
  if (lock.lockfileVersion !== 3) {
    return [`${lockfile} is lockfileVersion ${lock.lockfileVersion}, and this reads 3`];
  }
  const found = [];
  for (const [path, entry] of Object.entries(lock.packages ?? {})) {
    if (path === "" || entry.link) continue;
    const name = entry.name ?? nameOf(path);
    if (entry.hasInstallScript && !MAY_RUN_AT_INSTALL.has(name)) {
      found.push(`${lockfile}: ${name} ${entry.version} runs a script when it is installed`);
    }
    if (entry.inBundle) continue;
    if (entry.resolved !== tarballOf(name, entry.version)) {
      found.push(
        `${lockfile}: ${name} ${entry.version} comes from ${entry.resolved ?? "nowhere named"}, not its own tarball on the npm registry`,
      );
    }
    if (!entry.integrity?.startsWith("sha512-")) {
      found.push(`${lockfile}: ${name} ${entry.version} carries no sha512 to check it against`);
    }
  }
  return found;
}

const problems = LOCKFILES.flatMap(problemsIn);
for (const said of problems) {
  console.log(process.env.GITHUB_ACTIONS ? `::error::${said}` : `x  ${said}`);
}
if (problems.length > 0) process.exit(1);
console.log(`ok ${LOCKFILES.join(" and ")}: each package is its own registry tarball, and no new install script`);
