import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { appendFileSync, copyFileSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const script = join(here, "touched.sh");
const repoRoot = resolve(here, "..");
const dirs = [];

after(() => {
  for (const dir of dirs) rmSync(dir, { recursive: true, force: true });
});

const flagNames = ["rust", "picker", "deps", "packaging", "notices", "installer"];

function git(cwd, ...args) {
  return execFileSync("git", args, { cwd, encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] }).trim();
}

function put(cwd, path, text = "x\n") {
  const full = join(cwd, path);
  mkdirSync(dirname(full), { recursive: true });
  writeFileSync(full, text);
}

// A throwaway repo holding the real script: a base commit with `base`, then a branch commit.
function scenario({ base = [], write = [], remove = [], move = [] } = {}) {
  const cwd = mkdtempSync(join(tmpdir(), "touched-"));
  dirs.push(cwd);
  git(cwd, "init", "-q");
  git(cwd, "config", "user.name", "test");
  git(cwd, "config", "user.email", "test@example.com");
  git(cwd, "config", "core.autocrlf", "false");
  git(cwd, "config", "commit.gpgsign", "false");
  mkdirSync(join(cwd, "scripts"), { recursive: true });
  copyFileSync(script, join(cwd, "scripts", "touched.sh"));
  put(cwd, "README.md", "readme\n");
  for (const path of base) put(cwd, path, "base\n");
  git(cwd, "add", "-A");
  git(cwd, "commit", "-q", "-m", "base");
  const sha = git(cwd, "rev-parse", "HEAD");
  for (const path of write) put(cwd, path, "changed\n");
  for (const path of remove) rmSync(join(cwd, path));
  for (const [from, to] of move) {
    mkdirSync(dirname(join(cwd, to)), { recursive: true });
    git(cwd, "mv", from, to);
  }
  git(cwd, "add", "-A");
  git(cwd, "commit", "-q", "--allow-empty", "-m", "branch");
  return { cwd, sha };
}

function run(cwd, ...args) {
  const result = spawnSync("bash", ["scripts/touched.sh", ...args], { cwd, encoding: "utf8" });
  assert.equal(result.status, 0, result.stderr);
  const flags = {};
  for (const line of result.stdout.split(/\r?\n/).filter(Boolean)) {
    const [name, value] = line.split("=");
    flags[name] = value === "true";
  }
  return { flags, stderr: result.stderr };
}

function flagsOf(options) {
  const { cwd, sha } = scenario(options);
  return run(cwd, sha).flags;
}

const all = (value) => Object.fromEntries(flagNames.map((name) => [name, value]));
const only = (...names) => ({ ...all(false), ...Object.fromEntries(names.map((name) => [name, true])) });

test("without a base every flag is true", () => {
  const { cwd } = scenario();
  assert.deepEqual(run(cwd).flags, all(true));
});

test("a base that cannot be reached runs everything", () => {
  const { cwd } = scenario({ write: ["README.md"] });
  assert.deepEqual(run(cwd, "0".repeat(40)).flags, all(true));
});

test("a branch that changes nothing raises no flag", () => {
  assert.deepEqual(flagsOf(), all(false));
});

test("docs and resources stay out of every flag", () => {
  assert.deepEqual(flagsOf({ write: ["README.md"] }), all(false));
  assert.deepEqual(flagsOf({ write: ["TRANSLATING.md"] }), all(false));
  assert.deepEqual(flagsOf({ write: ["AGENTS.md"] }), all(false));
  assert.deepEqual(flagsOf({ write: [".github/workflows/issue-first.yml"] }), all(false));
  assert.deepEqual(flagsOf({ write: ["resources/icon.txt"] }), all(false));
  assert.deepEqual(flagsOf({ write: ["docs/help/Home.md", "docs/help/Cómo-funciona.md", "docs/help/_Sidebar.md"] }), all(false));
});

test("a path in a new top-level folder runs everything", () => {
  const { cwd, sha } = scenario({ write: ["newdir/x.txt"] });
  const { flags, stderr } = run(cwd, sha);
  assert.deepEqual(flags, all(true));
  assert.match(stderr, /a path no flag knows: newdir\/x\.txt/);
});

test("a core crate change is Rust's and packaged", () => {
  const flags = flagsOf({ write: ["crates/linkunbound-core/src/lib.rs"] });
  assert.deepEqual(flags, only("rust", "packaging"));
});

test("the picker sources raise picker, packaging and notices, not Rust", () => {
  const flags = flagsOf({ write: ["app/src/App.tsx"] });
  assert.deepEqual(flags, only("picker", "packaging", "notices"));
});

test("a dependency moved in the lockfile alone has its notices compared", () => {
  const flags = flagsOf({ write: ["app/pnpm-lock.yaml"] });
  assert.deepEqual(flags, only("picker", "deps", "packaging", "notices"));
});

test("the news alone is read by the window's tests, and builds no installer", () => {
  assert.deepEqual(flagsOf({ write: ["app/src/news.json"] }), only("picker", "notices"));
  assert.deepEqual(flagsOf({ write: ["app/src/news.json", "docs/help/Home.md"] }), only("picker", "notices"));
});

test("the news beside code is judged by the code", () => {
  const window = flagsOf({ write: ["app/src/news.json", "app/src/App.tsx"] });
  assert.deepEqual(window, only("picker", "packaging", "notices"));
  const core = flagsOf({ write: ["app/src/news.json", "crates/linkunbound-core/src/lib.rs"] });
  assert.deepEqual(core, only("rust", "picker", "packaging", "notices"));
});

test("the bundled notices answer to the picker and to Rust", () => {
  const flags = flagsOf({ write: ["THIRD-PARTY-BUNDLED.md"] });
  assert.equal(flags.picker, true);
  assert.equal(flags.rust, true);
  assert.equal(flags.notices, true);
});

test("the ci workflow raises picker and deps", () => {
  const flags = flagsOf({ write: [".github/workflows/ci.yml"] });
  assert.equal(flags.picker, true);
  assert.equal(flags.deps, true);
  assert.equal(flags.packaging, true);
});

test("a rename into an unknown folder runs everything", () => {
  assert.deepEqual(flagsOf({ base: ["app/src/a.ts"], move: [["app/src/a.ts", "newdir/a.ts"]] }), all(true));
  assert.deepEqual(flagsOf({ move: [["README.md", "docs-old/README.md"]] }), all(true));
});

test("a rename inside the picker sources keeps Rust out", () => {
  const flags = flagsOf({ base: ["app/src/a.ts"], move: [["app/src/a.ts", "app/src/b.ts"]] });
  assert.equal(flags.rust, false);
  assert.equal(flags.picker, true);
});

test("deleting a Tauri file is Rust's, so packaging is raised", () => {
  const flags = flagsOf({ base: ["app/src-tauri/tauri.conf.json"], remove: ["app/src-tauri/tauri.conf.json"] });
  assert.equal(flags.rust, true);
  assert.equal(flags.packaging, true);
});

test("deleting a workflow that stays out of Rust's way raises no packaging", () => {
  const flags = flagsOf({ base: [".github/workflows/bundle.yml"], remove: [".github/workflows/bundle.yml"] });
  assert.equal(flags.packaging, false);
  assert.equal(flags.rust, false);
});

test("editing the bundle workflow raises packaging", () => {
  const flags = flagsOf({ write: [".github/workflows/bundle.yml"] });
  assert.equal(flags.packaging, true);
  assert.equal(flags.rust, false);
});

test("editing the Linux package check raises packaging", () => {
  const flags = flagsOf({ write: ["scripts/check-linux-packages.sh"] });
  assert.equal(flags.packaging, true);
});

test("the installer, its hooks, its check and its trial are tried for real", () => {
  for (const path of [
    "app/src-tauri/installer.nsi",
    "app/src-tauri/nsis/hooks.nsh",
    "scripts/check-installer.sh",
    "scripts/try-installer.ps1",
    ".github/workflows/bundle.yml",
  ]) {
    const flags = flagsOf({ write: [path] });
    assert.equal(flags.installer, true, path);
    assert.equal(flags.packaging, true, path);
  }
  assert.equal(flagsOf({ write: ["crates/linkunbound-win/src/lib.rs"] }).installer, false);
});

test("the lockfile tries the installer only when the CLI moves in it", () => {
  const lock = (cli, react) => `packages:\n\n  '@tauri-apps/cli@${cli}':\n    a: 1\n\n  'react@${react}':\n    a: 1\n`;
  const moved = (cli, react) => {
    const { cwd } = scenario();
    put(cwd, "app/pnpm-lock.yaml", lock("2.11.5", "19.3.0"));
    git(cwd, "add", "-A");
    git(cwd, "commit", "-q", "-m", "lock");
    const sha = git(cwd, "rev-parse", "HEAD");
    put(cwd, "app/pnpm-lock.yaml", lock(cli, react));
    git(cwd, "add", "-A");
    git(cwd, "commit", "-q", "-m", "move");
    return run(cwd, sha).flags.installer;
  };
  assert.equal(moved("2.13.1", "19.3.0"), true);
  assert.equal(moved("2.11.5", "19.3.1"), false);
});

test("the Linux crate raises rust and packaging", () => {
  const flags = flagsOf({ write: ["crates/linkunbound-linux/src/lib.rs"] });
  assert.equal(flags.rust, true);
  assert.equal(flags.packaging, true);
});

test("touching the script itself runs everything", () => {
  const { cwd, sha } = scenario();
  appendFileSync(join(cwd, "scripts", "touched.sh"), "\n# changed\n");
  git(cwd, "add", "-A");
  git(cwd, "commit", "-q", "-m", "touch script");
  assert.deepEqual(run(cwd, sha).flags, all(true));
});

test("every tracked path of this repo is known to some flag", () => {
  const tracked = execFileSync("git", ["ls-files", "-z"], { cwd: repoRoot, encoding: "utf8", maxBuffer: 64 << 20 })
    .split("\0")
    .filter((path) => path && path !== "scripts/touched.sh");
  const { cwd, sha } = scenario({ write: tracked });
  const { stderr } = run(cwd, sha);
  assert.doesNotMatch(stderr, /a path no flag knows/);
});
