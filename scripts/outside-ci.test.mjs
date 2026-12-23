import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const workflow = readFileSync(new URL("../.github/workflows/outside-ci.yml", import.meta.url), "utf8");
const [, pattern] = workflow.match(/touched=\$\(printf[^\n]*\n\s*\| grep -E '([^']+)'/) ?? [];
const waits = (file) => spawnSync("grep", ["-qE", pattern], { input: `${file}\n` }).status === 0;

test("the pattern is still where this test reads it", () => {
  assert.ok(pattern);
});

test("a file that decides what CI runs waits for the maintainer", () => {
  for (const file of [
    ".github/workflows/ci.yml",
    "scripts/rules.sh",
    "package.json",
    "app/package.json",
    "app/pnpm-lock.yaml",
    "app/pnpm-workspace.yaml",
    ".npmrc",
    ".pnpmfile.cjs",
    ".cargo/mutants.toml",
    ".cargo/config.toml",
    "crates/linkunbound-core/.cargo/config.toml",
    "rust-toolchain.toml",
    "rust-toolchain",
    "rustfmt.toml",
    ".rustfmt.toml",
    "clippy.toml",
    "deny.toml",
    "app/biome.json",
    "app/biome.jsonc",
    ".markdownlint-cli2.jsonc",
    "docs/.markdownlint-cli2.mjs",
    "docs/.markdownlint.yaml",
  ])
    assert.ok(waits(file), file);
});

test("the code, the texts and names that only look alike do not", () => {
  for (const file of [
    "crates/linkunbound-core/src/rule.rs",
    "crates/linkunbound-core/Cargo.toml",
    "app/src/main.tsx",
    "locales/es/shell/picker.json",
    "README.md",
    "docs/scripts/notes.md",
    "docs/deny.toml.md",
    "app/src/biome.ts",
    "cargo/config.toml",
  ])
    assert.ok(!waits(file), file);
});
