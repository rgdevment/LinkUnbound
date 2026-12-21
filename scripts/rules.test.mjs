import assert from "node:assert/strict";
import { copyFileSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const dirs = [];

after(() => {
  for (const dir of dirs) rmSync(dir, { recursive: true, force: true });
});

function judged(files, ledger = "", check = "system_cfg_stays_where_it_was_counted") {
  const cwd = mkdtempSync(join(tmpdir(), "rules-"));
  dirs.push(cwd);
  mkdirSync(join(cwd, "scripts"));
  copyFileSync(join(here, "rules.sh"), join(cwd, "scripts", "rules.sh"));
  mkdirSync(join(cwd, "app", "src-tauri"), { recursive: true });
  mkdirSync(join(cwd, ".github"));
  writeFileSync(join(cwd, ".github", "system-cfg.txt"), ledger);
  for (const [at, text] of Object.entries(files)) {
    mkdirSync(join(cwd, dirname(at)), { recursive: true });
    writeFileSync(join(cwd, at), text);
  }
  return spawnSync("bash", ["scripts/rules.sh", check], {
    cwd,
    encoding: "utf8",
    env: { ...process.env, GITHUB_ACTIONS: "", GITHUB_BASE_REF: "" },
  });
}

const tests = `
#[cfg(test)]
mod tests {
    #[cfg(windows)]
    #[test]
    fn braces_in_text_do_not_close_it() {
        assert_eq!('}', "}}".chars().next().unwrap()); // }
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn still_inside() {}
}
`;

test("a system cfg in code outside a platform folder fails, even with a ledger line", () => {
  const said = judged({ "crates/linkunbound-core/src/a.rs": "#[cfg(windows)]\nfn a() {}\n" }, "1 crates/linkunbound-core/src/a.rs\n");
  assert.notEqual(said.status, 0, said.stdout);
  assert.match(said.stdout, /a\.rs has 1 system cfg in its code/);
});

test("a system cfg in a platform folder passes without a ledger line", () => {
  const said = judged({
    "crates/linkunbound-platform/src/windows/a.rs": "#[cfg(windows)]\nfn a() {}\n",
    "crates/linkunbound-shell/src/platform/mod.rs": "#[cfg(target_os = \"macos\")]\nmod mac;\n",
    "app/src-tauri/src/platform/mod.rs": "if cfg!(windows) {}\n",
  });
  assert.equal(said.status, 0, said.stdout);
});

test("the gate atop a native crate passes, and a second cfg under it fails", () => {
  const gate = {
    "crates/linkunbound-win/src/lib.rs": "#![cfg(windows)]\nmod native;\n",
    "crates/linkunbound-linux/src/lib.rs": "#![cfg(target_os = \"linux\")]\nmod native;\n",
    "crates/linkunbound-platform/src/lib.rs": "#[cfg(windows)]\nmod windows;\n",
  };
  assert.equal(judged(gate).status, 0);
  const said = judged({ "crates/linkunbound-mac/src/lib.rs": "#![cfg(target_os = \"macos\")]\n#[cfg(target_os = \"macos\")]\nmod more;\n" });
  assert.notEqual(said.status, 0, said.stdout);
  assert.match(said.stdout, /linkunbound-mac\/src\/lib\.rs has 1 system cfg in its code/);
});

test("a cfg inside a #[cfg(test)] module counts as a test, up to the ceiling", () => {
  const files = { "crates/linkunbound-core/src/a.rs": `fn a() {}\n${tests}` };
  assert.equal(judged(files, "2 crates/linkunbound-core/src/a.rs\n").status, 0);
  const uncounted = judged(files);
  assert.notEqual(uncounted.status, 0);
  assert.match(uncounted.stdout, /has 2 system cfg in its tests and was never counted/);
  const over = judged(files, "1 crates/linkunbound-core/src/a.rs\n");
  assert.match(over.stdout, /2 system cfg in its tests and 1 is the ceiling/);
  const under = judged(files, "3 crates/linkunbound-core/src/a.rs\n");
  assert.match(under.stdout, /Write `2 crates\/linkunbound-core\/src\/a\.rs`/);
});

test("code after a #[cfg(test)] item or module line counts as code", () => {
  const afterItem = "#[cfg(test)]\nfn sample() -> u8 {\n    1\n}\n\n#[cfg(windows)]\nfn shipped() {}\n";
  const said = judged({ "crates/linkunbound-core/src/a.rs": afterItem });
  assert.match(said.stdout, /a\.rs has 1 system cfg in its code/);
  const afterLine = "#[cfg(test)]\n#[path = \"tests/x.rs\"]\nmod x;\nfn a() { if cfg!(windows) {} }\n";
  assert.match(judged({ "crates/linkunbound-core/src/a.rs": afterLine }).stdout, /a\.rs has 1 system cfg in its code/);
  const afterLineule = `${tests}\n#[cfg(unix)]\nfn shipped() {}\n`;
  const both = judged({ "crates/linkunbound-core/src/a.rs": afterLineule }, "2 crates/linkunbound-core/src/a.rs\n");
  assert.match(both.stdout, /a\.rs has 1 system cfg in its code/);
  assert.doesNotMatch(both.stdout, /in its tests/);
});

test("a #[cfg(test)] on a field covers only that field", () => {
  const field =
    "struct S {\n    #[cfg(test)]\n    probe: u8,\n    #[cfg(windows)]\n    handle: u8,\n}\n\nimpl S {\n    fn a() { if cfg!(unix) {} }\n}\n";
  assert.match(judged({ "crates/linkunbound-core/src/a.rs": field }).stdout, /a\.rs has 2 system cfg in its code/);
  const inline = "struct S {\n    #[cfg(test)] probe: u8,\n    #[cfg(windows)]\n    handle: u8,\n}\n";
  assert.match(judged({ "crates/linkunbound-core/src/a.rs": inline }).stdout, /a\.rs has 1 system cfg in its code/);
});

test("a #[cfg(test)] fn with its signature over several lines covers its body", () => {
  const spread = "#[cfg(test)]\npub(crate) fn sample(\n    one: u8,\n) -> u8 {\n    if cfg!(windows) { one } else { 0 }\n}\n";
  assert.equal(judged({ "crates/linkunbound-core/src/a.rs": spread }, "1 crates/linkunbound-core/src/a.rs\n").status, 0);
});

test("tests and examples folders count whole as tests", () => {
  const files = {
    "crates/linkunbound-shell/tests/a.rs": "#![cfg(windows)]\n",
    "crates/linkunbound-shell/examples/b.rs": "#[cfg(windows)]\nfn main() {}\n",
  };
  const ledger = "1 crates/linkunbound-shell/tests/a.rs\n1 crates/linkunbound-shell/examples/b.rs\n";
  assert.equal(judged(files, ledger).status, 0);
});

test("a ledger line that still names code, or a file with nothing left, fails", () => {
  const files = { "crates/linkunbound-shell/tests/a.rs": "#![cfg(windows)]\n" };
  const old = judged(files, "0 1 crates/linkunbound-shell/tests/a.rs\n");
  assert.match(old.stdout, /line 1 of \.github\/system-cfg\.txt is not/);
  const gone = judged(files, "1 crates/linkunbound-shell/tests/a.rs\n1 crates/linkunbound-shell/tests/b.rs\n");
  assert.match(gone.stdout, /tests\/b\.rs is in \.github\/system-cfg\.txt and has no system cfg left/);
});

test("cfg that name no system are not counted", () => {
  const files = {
    "crates/linkunbound-core/src/a.rs": "#[cfg(debug_assertions)]\nfn a() {}\n#[cfg(feature = \"x\")]\nfn b() {}\n",
    "crates/linkunbound-shell/build.rs": "fn main() { if cfg!(windows) {} }\n",
  };
  assert.equal(judged(files).status, 0);
});

const spread = '#[cfg(any(\n    target_os = "windows",\n    target_os = "macos"\n))]\nfn a() {}\n';

test("a system cfg written over several lines is still counted", () => {
  for (const shape of [
    spread,
    '#[cfg(all(\n    unix,\n    not(target_os = "macos")\n))]\nfn a() {}\n',
    '#[cfg(not(\n    windows\n))]\nfn a() {}\n',
    '#[cfg_attr(\n    windows,\n    path = "w.rs"\n)]\nmod a;\n',
    'fn a() -> bool {\n    cfg!(any(\n        windows,\n        unix\n    ))\n}\n',
  ]) {
    const said = judged({ "crates/linkunbound-core/src/a.rs": shape });
    assert.match(said.stdout, /a\.rs has 1 system cfg in its code/, shape);
  }
  assert.equal(judged({ "crates/linkunbound-platform/src/a.rs": spread }).status, 0);
});

test("a system cfg over several lines inside tests counts as one test, and the module stays a test", () => {
  const stacked = `#[cfg(test)]\n${spread.replace("fn a() {}", "mod tests {\n    #[cfg(windows)]\n    fn b() {}\n}")}`;
  assert.equal(judged({ "crates/linkunbound-core/src/a.rs": stacked }, "2 crates/linkunbound-core/src/a.rs\n").status, 0);
  const inside = `#[cfg(test)]\nmod tests {\n    ${spread.replaceAll("\n", "\n    ")}}\n`;
  assert.equal(judged({ "crates/linkunbound-core/src/a.rs": inside }, "1 crates/linkunbound-core/src/a.rs\n").status, 0);
});

test("a gate over several lines atop a native crate passes, and a cfg over several lines naming no system is not counted", () => {
  const gate = '#![cfg(any(\n    windows,\n    target_os = "macos"\n))]\nmod native;\n';
  const counted = { "crates/linkunbound-platform/src/lib.rs": "#[cfg(windows)]\nmod windows;\n" };
  assert.equal(judged({ ...counted, "crates/linkunbound-win/src/lib.rs": gate }).status, 0);
  const plain = '#[cfg(all(\n    feature = "x",\n    debug_assertions\n))]\nfn a() {}\nfn windows_name() {}\n';
  assert.equal(judged({ ...counted, "crates/linkunbound-core/src/a.rs": plain }).status, 0);
});

test("a cfg! over several lines with a brace on its closing line stays in the test module, which still closes", () => {
  const module = '#[cfg(test)]\nmod tests {\n    fn a() {\n        if cfg!(\n            windows\n        ) {\n            let _ = 1;\n        }\n    }\n}\n';
  const path = "crates/linkunbound-core/src/a.rs";
  assert.equal(judged({ [path]: module }, `1 ${path}\n`).status, 0);
  const said = judged({ [path]: `${module}#[cfg(windows)]\nfn b() {}\n` }, `1 ${path}\n`);
  assert.match(said.stdout, /a\.rs has 1 system cfg in its code/);
});

test("vendored crates stay outside the rule, however their cfg are written", () => {
  const files = {
    "crates/linkunbound-platform/src/lib.rs": "#[cfg(windows)]\nmod windows;\n",
    "vendor/softbuffer/src/backends/mod.rs": spread,
  };
  assert.equal(judged(files).status, 0);
});

test("a cfg( that never closes does not hide the cfg after it", () => {
  const unclosed = "/* see cfg( */\n#[cfg(windows)]\nfn shipped() {}\n";
  assert.match(judged({ "crates/linkunbound-core/src/a.rs": unclosed }).stdout, /a\.rs has 1 system cfg in its code/);
});

const spanish = (files) =>
  judged(
    {
      ".github/not-this-spanish.txt": "(^|[^[:alnum:]_])pulsa([^[:alnum:]_]|$)\n",
      "app/src/i18n.ts": "",
      "crates/linkunbound-core/src/i18n.rs": "",
      ...files,
    },
    "",
    "read_by_a_person",
  );

test("a word the Spanish may not use fails in any file of a Spanish locale, a variant included", () => {
  for (const at of ["locales/es/app/settings.json", "locales/es/shell/tray.json", "locales/es-CL/meta.json"]) {
    const { status, stdout } = spanish({ [at]: '{ "save": "Pulsa aquí" }\n' });
    assert.equal(status, 1, stdout);
    assert.ok(stdout.includes(at), stdout);
  }
});

test("neutral Spanish passes, and another language is not read as Spanish", () => {
  const { status, stdout } = spanish({
    "locales/es/app/settings.json": '{ "save": "Haz clic aquí" }\n',
    "locales/est/app/settings.json": '{ "save": "Pulsa" }\n',
    "locales/fr/app/settings.json": '{ "save": "Pulsa" }\n',
  });
  assert.equal(status, 0, stdout);
});
