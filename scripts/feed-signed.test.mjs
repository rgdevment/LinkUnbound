import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const script = join(here, "feed-signed.sh");
const fixtures = join(here, "..", "app", "src-tauri", "tests", "feed");
const has = (cmd) => !spawnSync(cmd, ["-v"], { encoding: "utf8" }).error;
const skip = !has("minisign") && "minisign is not installed";
const key = (name) => readFileSync(join(fixtures, name), "utf8").trim();

function run(file, sig, pub) {
  return spawnSync("bash", [script, join(fixtures, file), join(fixtures, sig), key(pub)], {
    encoding: "utf8",
  });
}

test("a feed signed with the right key and naming its file passes", { skip }, () => {
  const r = run("latest.json", "latest.json.minisig2", "a.pub");
  assert.equal(r.status, 0, r.stderr);
  assert.match(r.stdout, /latest\.json is signed/);
});

test("a feed checked against another key fails", { skip }, () => {
  assert.equal(run("latest.json", "latest.json.minisig2", "b.pub").status, 1);
});

test("a signature for another file name fails", { skip }, () => {
  const r = run("latest.json", "wrongname.minisig2", "a.pub");
  assert.equal(r.status, 1);
  assert.match(r.stderr, /not file:latest\.json and tabear/);
});

test("a signature that does not name tabear fails", { skip }, () => {
  assert.equal(run("latest.json", "notabear.minisig2", "a.pub").status, 1);
});

test("an ed25519 signature fails even from its own key", { skip }, () => {
  const r = run("latest.json", "ed25519.minisig", "ed25519.pub");
  assert.equal(r.status, 1);
  assert.match(r.stderr, /not an SLH-DSA signature/);
});

test("tampered bytes fail", { skip }, () => {
  const r = run("tampered.json", "latest.json.minisig2", "a.pub");
  assert.equal(r.status, 1);
});

test("the wrong number of arguments is a usage error", { skip }, () => {
  assert.equal(spawnSync("bash", [script], { encoding: "utf8" }).status, 2);
});
