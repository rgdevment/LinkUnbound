import { existsSync, readFileSync } from "node:fs";

const [wantedLock, dir] = process.argv.slice(2);
const packagesOf = (path) => JSON.parse(readFileSync(path, "utf8")).packages ?? {};
const wanted = packagesOf(wantedLock);
const got = packagesOf(`${dir}/package-lock.json`);

const MAIN = "node_modules/@tauri-apps/cli";
const isTheCli = (path) => /^node_modules\/@tauri-apps\/cli(-[a-z0-9-]+)?$/.test(path);
const installed = Object.keys(got).filter((path) => path !== "" && existsSync(`${dir}/${path}`));

const problems = [];
for (const path of installed) {
  const name = path.slice("node_modules/".length);
  if (!isTheCli(path)) {
    problems.push(`${name} came with the CLI, and nothing but the CLI may run here`);
  } else if (!wanted[path]?.integrity || wanted[path].integrity !== got[path].integrity) {
    problems.push(`${name} is not the one the lockfile names`);
  }
}
if (!installed.includes(MAIN)) problems.push("@tauri-apps/cli itself was not installed");
if (!installed.some((path) => isTheCli(path) && path !== MAIN)) {
  problems.push("no build of the CLI for this machine came with it");
}

for (const said of problems) console.log(`::error::${said}`);
if (problems.length > 0) process.exit(1);
console.log(`ok ${installed.map((path) => path.slice("node_modules/".length)).join(", ")}`);
