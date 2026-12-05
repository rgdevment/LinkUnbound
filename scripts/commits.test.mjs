import assert from "node:assert/strict";
import { copyFileSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { execFileSync, spawnSync } from "node:child_process";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const script = join(here, "commits.sh");
const dirs = [];

after(() => {
  for (const dir of dirs) rmSync(dir, { recursive: true, force: true });
});

function git(cwd, ...args) {
  return execFileSync("git", args, { cwd, encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] }).trim();
}

function commit(cwd, file, ...message) {
  writeFileSync(join(cwd, file), `${file}\n`);
  git(cwd, "add", "-A");
  git(cwd, "commit", "-q", ...message.flatMap((part) => ["-m", part]));
  return git(cwd, "rev-parse", "HEAD");
}

// main lands a subject with lines under it; a branch already pushed then brings main in with a merge.
function mergedFromMain() {
  const cwd = mkdtempSync(join(tmpdir(), "commits-"));
  dirs.push(cwd);
  git(cwd, "init", "-q", "-b", "main");
  git(cwd, "config", "user.name", "test");
  git(cwd, "config", "user.email", "test@example.com");
  git(cwd, "config", "core.autocrlf", "false");
  git(cwd, "config", "commit.gpgsign", "false");
  mkdirSync(join(cwd, "scripts"), { recursive: true });
  copyFileSync(script, join(cwd, "scripts", "commits.sh"));
  commit(cwd, "base.txt", "chore: start");
  git(cwd, "switch", "-q", "-c", "refactor/long");
  const pushed = commit(cwd, "branch.txt", "refactor(shell): move one thing");
  git(cwd, "switch", "-q", "main");
  commit(cwd, "main.txt", "ci: gate each workflow", "a body main took when it landed");
  git(cwd, "switch", "-q", "refactor/long");
  git(cwd, "merge", "-q", "--no-edit", "main");
  const ours = commit(cwd, "after.txt", "Not a subject anybody wrote on purpose");
  return { cwd, pushed, ours };
}

function judge(cwd, ...args) {
  return spawnSync("bash", ["scripts/commits.sh", ...args], { cwd, encoding: "utf8" });
}

test("a merge from main still answers for the main commits it brings when nothing narrows the range", () => {
  const { cwd, pushed } = mergedFromMain();
  const said = judge(cwd, `${pushed}..HEAD~1`);
  assert.notEqual(said.status, 0, said.stdout);
  assert.match(said.stdout, /carries lines under its subject/);
});

test("--not main leaves out what main already holds", () => {
  const { cwd, pushed } = mergedFromMain();
  const said = judge(cwd, `${pushed}..HEAD~1`, "--not", "main");
  assert.equal(said.status, 0, said.stdout + said.stderr);
});

test("--not main still weighs the branch's own commits", () => {
  const { cwd, pushed, ours } = mergedFromMain();
  const said = judge(cwd, `${pushed}..HEAD`, "--not", "main");
  assert.notEqual(said.status, 0, said.stdout);
  assert.match(said.stdout, new RegExp(ours.slice(0, 8)));
});
