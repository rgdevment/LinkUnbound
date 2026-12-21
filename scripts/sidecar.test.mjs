import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { chmodSync, copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { delimiter, dirname, join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const dirs = [];

after(() => {
  for (const dir of dirs) rmSync(dir, { recursive: true, force: true });
});

// A tree whose earlier build left a binary, and a cargo that ends as it is told and builds nothing.
function sidecar(ends, ...args) {
  const cwd = mkdtempSync(join(tmpdir(), "sidecar-"));
  dirs.push(cwd);
  for (const dir of ["scripts", "bin", "target/debug", "target/some-target/debug"]) mkdirSync(join(cwd, dir), { recursive: true });
  copyFileSync(join(here, "sidecar.sh"), join(cwd, "scripts", "sidecar.sh"));
  for (const at of ["target/debug", "target/some-target/debug"]) writeFileSync(join(cwd, at, "linkunbound-shell"), "earlier\n");
  const tools = { cargo: `exit ${ends}`, rustc: "echo 'host: some-host'" };
  for (const [name, does] of Object.entries(tools)) {
    writeFileSync(join(cwd, "bin", name), `#!/usr/bin/env bash\n${does}\n`);
    chmodSync(join(cwd, "bin", name), 0o755);
  }
  const { status, stderr } = spawnSync("bash", ["scripts/sidecar.sh", ...args], {
    cwd,
    encoding: "utf8",
    env: { ...process.env, CARGO_TARGET_DIR: "", PATH: `${join(cwd, "bin")}${delimiter}${process.env.PATH}` },
  });
  return { status, stderr, landed: (triple) => join(cwd, "app", "src-tauri", "binaries", `linkunbound-shell-${triple}`) };
}

test("a build that fails stops the script and lands no earlier binary", () => {
  for (const [triple, args] of [["some-host", []], ["some-target", ["debug", "some-target"]]]) {
    const { status, landed } = sidecar(101, ...args);
    assert.notEqual(status, 0, triple);
    assert.equal(existsSync(landed(triple)), false, triple);
  }
});

test("a build that ends well lands its binary under the target's name", () => {
  for (const [triple, args] of [["some-host", []], ["some-target", ["debug", "some-target"]]]) {
    const { status, stderr, landed } = sidecar(0, ...args);
    assert.equal(status, 0, stderr);
    assert.equal(readFileSync(landed(triple), "utf8"), "earlier\n");
  }
});
