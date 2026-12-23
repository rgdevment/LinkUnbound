import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const script = join(here, "feed.sh");
const dirs = [];

after(() => {
  for (const dir of dirs) rmSync(dir, { recursive: true, force: true });
});

const base = "https://example.com/download/v2.19.0";
const notes = "https://example.com/releases/v2.19.0";

function files(v) {
  return {
    "windows-x86_64": `tabear-update-${v}-windows-x86_64.exe`,
    "darwin-aarch64": `tabear-${v}-macos-aarch64.app.tar.gz`,
    "darwin-x86_64": `tabear-${v}-macos-x86_64.app.tar.gz`,
    "linux-x86_64-deb": `tabear-update-${v}-linux-x86_64.deb`,
    "linux-aarch64-deb": `tabear-update-${v}-linux-aarch64.deb`,
    "linux-x86_64-rpm": `tabear-update-${v}-linux-x86_64.rpm`,
    "linux-aarch64-rpm": `tabear-update-${v}-linux-aarch64.rpm`,
  };
}

function run({ v = "2.19.0", url = base, macos = "true", skip = [] } = {}) {
  const dir = mkdtempSync(join(tmpdir(), "feed-"));
  dirs.push(dir);
  const names = files(v);
  for (const [key, file] of Object.entries(names)) {
    if (!skip.includes(key)) writeFileSync(join(dir, `${file}.sig`), `sig-${key}\n`);
  }
  const result = spawnSync("bash", [script, v, url, notes, dir, macos], { encoding: "utf8" });
  return { ...result, names };
}

test("lists all seven platforms with exact urls and signatures", () => {
  const r = run();
  assert.equal(r.status, 0);
  const feed = JSON.parse(r.stdout);
  assert.equal(feed.version, "2.19.0");
  assert.equal(feed.notes, notes);
  assert.deepEqual(Object.keys(feed.platforms).sort(), Object.keys(r.names).sort());
  for (const [key, file] of Object.entries(r.names)) {
    assert.deepEqual(feed.platforms[key], { url: `${base}/${file}`, signature: `sig-${key}` });
  }
});

test("macos=false omits darwin when its signatures are missing", () => {
  const r = run({ macos: "false", skip: ["darwin-aarch64", "darwin-x86_64"] });
  assert.equal(r.status, 0);
  const keys = Object.keys(JSON.parse(r.stdout).platforms);
  assert.equal(keys.length, 5);
  assert.ok(!keys.some((k) => k.startsWith("darwin")));
});

test("macos=true fails on a missing mac signature", () => {
  const r = run({ macos: "true", skip: ["darwin-x86_64"] });
  assert.notEqual(r.status, 0);
  assert.match(r.stderr, /::error::/);
});

test("a missing linux signature fails and is named", () => {
  const r = run({ skip: ["linux-aarch64-rpm"] });
  assert.notEqual(r.status, 0);
  assert.match(r.stderr, /::error::/);
  assert.match(r.stderr, /linux-aarch64-rpm/);
});

test("a missing windows signature fails", () => {
  const r = run({ skip: ["windows-x86_64"] });
  assert.notEqual(r.status, 0);
  assert.match(r.stderr, /::error::/);
});

test("a trailing slash on the base does not double the slash", () => {
  const r = run({ url: `${base}/` });
  assert.equal(r.status, 0);
  const feed = JSON.parse(r.stdout);
  assert.equal(feed.platforms["windows-x86_64"].url, `${base}/${r.names["windows-x86_64"]}`);
  assert.ok(!JSON.stringify(feed).includes(`${base}//`));
});

test("a prerelease version is part of every file name", () => {
  const r = run({ v: "2.19.0-beta.1" });
  assert.equal(r.status, 0);
  const feed = JSON.parse(r.stdout);
  assert.equal(feed.version, "2.19.0-beta.1");
  for (const entry of Object.values(feed.platforms)) assert.ok(entry.url.includes("2.19.0-beta.1"));
});
