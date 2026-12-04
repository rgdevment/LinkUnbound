import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { codeProblem } from "./locales.mjs";
import { checkOne, scaffold, watch } from "./translate.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const script = join(here, "translate.mjs");
const realEnglish = join(here, "..", "locales", "en");

const SETTINGS = `{\n  "title": "Open with {{browser}}",\n  "greeting": "Hello"\n}\n`;
const MACOS = `{\n  "greeting": "Hello, Mac"\n}\n`;
const PICKER = `{\n  "heading": "Choose a browser"\n}\n`;

const withRoot = async (body, { real = false } = {}) => {
  const tmp = mkdtempSync(join(tmpdir(), "translate-test-"));
  const root = join(tmp, "locales");
  try {
    if (real) cpSync(realEnglish, join(root, "en"), { recursive: true });
    else {
      mkdirSync(join(root, "en", "app"), { recursive: true });
      mkdirSync(join(root, "en", "shell"), { recursive: true });
      writeFileSync(join(root, "en", "meta.json"), `{\n  "name": "English"\n}\n`);
      writeFileSync(join(root, "en", "app", "settings.json"), SETTINGS);
      writeFileSync(join(root, "en", "app", "settings.macos.json"), MACOS);
      writeFileSync(join(root, "en", "shell", "picker.json"), PICKER);
    }
    return await body(root, tmp);
  } finally {
    rmSync(tmp, { recursive: true, force: true });
  }
};

const listFiles = (dir, prefix = "") => {
  const out = [];
  for (const name of ["meta.json", "app", "shell"]) {
    const path = join(dir, prefix, name);
    if (!existsSync(path)) continue;
    if (name.endsWith(".json")) out.push(`${prefix}${name}`);
    else out.push(...walk(dir, `${prefix}${name}/`));
  }
  return out;
};

const walk = (dir, prefix) => {
  const out = [];
  const base = join(dir, prefix);
  for (const name of readdirNames(base)) {
    if (name.endsWith(".json")) out.push(`${prefix}${name}`);
    else out.push(...walk(dir, `${prefix}${name}/`));
  }
  return out;
};

const readdirNames = (path) => readdirSync(path).sort();

test("scaffold creates a folder with the same files as English and an empty language name", async () => {
  await withRoot(
    (root) => {
      const made = scaffold(root, "fr");
      assert.equal(made.ok, true);
      assert.equal(made.created, true);
      assert.equal(made.parent, null);
      assert.deepEqual(listFiles(join(root, "fr")), listFiles(join(root, "en")));
      assert.deepEqual([...made.files].sort(), listFiles(join(root, "en")).sort());
      assert.deepEqual(JSON.parse(readFileSync(join(root, "fr", "meta.json"), "utf8")), { name: "" });
      for (const file of made.files.filter((f) => f !== "meta.json")) {
        assert.deepEqual(readFileSync(join(root, "fr", file)), readFileSync(join(root, "en", file)));
      }
    },
    { real: true },
  );
});

test("scaffold copies the shape of the fake English tree with its platform variant", async () => {
  await withRoot((root) => {
    scaffold(root, "fr");
    assert.equal(readFileSync(join(root, "fr", "app", "settings.json"), "utf8"), SETTINGS);
    assert.equal(readFileSync(join(root, "fr", "app", "settings.macos.json"), "utf8"), MACOS);
    assert.equal(readFileSync(join(root, "fr", "shell", "picker.json"), "utf8"), PICKER);
  });
});

test("scaffold ignores stray files in English and the new language still checks clean", async () => {
  await withRoot((root, tmp) => {
    writeFileSync(join(root, "en", "shell", ".DS_Store"), "junk");
    writeFileSync(join(root, "en", "notes.txt"), "notes");
    const made = scaffold(root, "fr");
    assert.equal(made.ok, true);
    assert.equal(existsSync(join(root, "fr", "shell", ".DS_Store")), false);
    assert.equal(existsSync(join(root, "fr", "notes.txt")), false);
    assert.ok(made.files.every((f) => f.endsWith(".json")));
    writeFileSync(join(root, "fr", "meta.json"), `{ "name": "Français" }\n`);
    assert.equal(checkOne(root, "fr", { cwd: tmp }).errors, 0);
  });
});

test("scaffold on an existing folder changes nothing and says it was not created", async () => {
  await withRoot((root) => {
    mkdirSync(join(root, "fr"), { recursive: true });
    writeFileSync(join(root, "fr", "custom.txt"), "keep me");
    writeFileSync(join(root, "fr", "meta.json"), `{ "name": "Français" }`);
    const made = scaffold(root, "fr");
    assert.equal(made.ok, true);
    assert.equal(made.created, false);
    assert.deepEqual(made.files, []);
    assert.equal(readFileSync(join(root, "fr", "custom.txt"), "utf8"), "keep me");
    assert.equal(readFileSync(join(root, "fr", "meta.json"), "utf8"), `{ "name": "Français" }`);
    assert.equal(existsSync(join(root, "fr", "app")), false);
  });
});

test("scaffold refuses codes that are not language codes and creates nothing", async () => {
  await withRoot((root) => {
    for (const code of ["FR_ca", "english", undefined, ""]) {
      const made = scaffold(root, code);
      assert.equal(made.ok, false);
      assert.equal(typeof made.message, "string");
    }
    assert.equal(existsSync(join(root, "FR_ca")), false);
    assert.equal(existsSync(join(root, "english")), false);
    assert.deepEqual(readdirNames(root), ["en"]);
  });
});

test("the message for a badly written code is the shared rule and suggests the fix", async () => {
  await withRoot((root) => {
    const made = scaffold(root, "FR_ca");
    assert.equal(made.message, codeProblem("FR_ca"));
    assert.match(made.message, /fr-CA/);
  });
});

test("scaffold with no code tells how to say which language", async () => {
  await withRoot((root) => {
    const made = scaffold(root, undefined);
    assert.equal(made.ok, false);
    assert.match(made.message, /Say which language/);
  });
});

test("a regional variant of a language that exists gets empty files and an empty name", async () => {
  await withRoot((root) => {
    mkdirSync(join(root, "es"));
    const made = scaffold(root, "es-CL");
    assert.equal(made.ok, true);
    assert.equal(made.created, true);
    assert.equal(made.parent, "es");
    assert.deepEqual(JSON.parse(readFileSync(join(root, "es-CL", "meta.json"), "utf8")), { name: "" });
    for (const file of made.files.filter((f) => f !== "meta.json")) {
      assert.deepEqual(JSON.parse(readFileSync(join(root, "es-CL", file), "utf8")), {});
    }
  });
});

test("a regional variant without its base language gets English copies", async () => {
  await withRoot((root) => {
    const made = scaffold(root, "pt-BR");
    assert.equal(made.ok, true);
    assert.equal(made.parent, null);
    assert.equal(readFileSync(join(root, "pt-BR", "app", "settings.json"), "utf8"), SETTINGS);
    assert.deepEqual(JSON.parse(readFileSync(join(root, "pt-BR", "meta.json"), "utf8")), { name: "" });
  });
});

test("scaffold fails when there is no English folder to copy from", async () => {
  const tmp = mkdtempSync(join(tmpdir(), "translate-test-"));
  try {
    const root = join(tmp, "locales");
    mkdirSync(root);
    const made = scaffold(root, "fr");
    assert.equal(made.ok, false);
    assert.match(made.message, /no .*en\/ to copy from/);
    assert.equal(existsSync(join(root, "fr")), false);
  } finally {
    rmSync(tmp, { recursive: true, force: true });
  }
});

test("checkOne is clean once the language has a name and reports a broken variable with file and line", async () => {
  await withRoot((root, tmp) => {
    scaffold(root, "fr");
    assert.ok(checkOne(root, "fr", { cwd: tmp }).errors > 0);
    writeFileSync(join(root, "fr", "meta.json"), `{ "name": "Français" }\n`);
    const clean = checkOne(root, "fr", { cwd: tmp });
    assert.equal(clean.errors, 0);
    assert.match(clean.text, /No errors\./);

    writeFileSync(join(root, "fr", "app", "settings.json"), SETTINGS.replace("{{browser}}", "{{browsr}}"));
    const broken = checkOne(root, "fr", { cwd: tmp });
    assert.ok(broken.errors > 0);
    assert.match(broken.text, /fr\/app\/settings\.json line 2:/);
    assert.match(broken.text, /\{\{browsr\}\}/);
  });
});

test("checkOne does not count the errors of another language", async () => {
  await withRoot((root, tmp) => {
    scaffold(root, "fr");
    scaffold(root, "de");
    writeFileSync(join(root, "fr", "meta.json"), `{ "name": "Français" }\n`);
    writeFileSync(join(root, "de", "app", "settings.json"), SETTINGS.replace("{{browser}}", "{{browsr}}"));
    const result = checkOne(root, "fr", { cwd: tmp });
    assert.equal(result.errors, 0);
    assert.doesNotMatch(result.text, /de\/app\/settings\.json/);
  });
});

test("watch reports the problem again after a file is saved with a broken variable", async () => {
  await withRoot(async (root, tmp) => {
    scaffold(root, "fr");
    writeFileSync(join(root, "fr", "meta.json"), `{ "name": "Français" }\n`);
    let watcher;
    try {
      const reported = new Promise((resolve, reject) => {
        const timeout = setTimeout(() => reject(new Error("the watcher never reported the broken variable")), 10000);
        watcher = watch(
          root,
          "fr",
          (result) => {
            if (!/browsr/.test(result.text)) return;
            clearTimeout(timeout);
            resolve(result);
          },
          { delay: 50, cwd: tmp },
        );
      });
      await new Promise((resolve) => setTimeout(resolve, 200));
      writeFileSync(join(root, "fr", "app", "settings.json"), SETTINGS.replace("{{browser}}", "{{browsr}}"));
      const result = await reported;
      assert.ok(result.errors > 0);
      assert.match(result.text, /fr\/app\/settings\.json line 2:/);
    } finally {
      watcher?.close();
    }
  });
});

const run = (args, cwd) => spawnSync(process.execPath, [script, ...args], { cwd, encoding: "utf8" });

test("the command creates the language the first time and says it already exists the second", async () => {
  await withRoot((root, tmp) => {
    const first = run(["fr", root, "--once"], tmp);
    assert.equal(first.status, 1);
    assert.match(first.stdout, /Created locales\/fr\//);
    assert.match(first.stdout, /meta\.json needs a/);
    assert.ok(existsSync(join(root, "fr", "meta.json")));

    const second = run(["fr", root, "--once"], tmp);
    assert.equal(second.status, 1);
    assert.match(second.stdout, /already exists/);
    assert.doesNotMatch(second.stdout, /Created/);
  });
});

test("the command exits clean when the new language already has its name", async () => {
  await withRoot((root, tmp) => {
    run(["fr", root, "--once"], tmp);
    writeFileSync(join(root, "fr", "meta.json"), `{ "name": "Français" }\n`);
    const again = run(["fr", root, "--once"], tmp);
    assert.equal(again.status, 0);
    assert.match(again.stdout, /No errors\./);
  });
});

test("the command refuses an invalid code with a message on stderr and creates nothing", async () => {
  await withRoot((root, tmp) => {
    const result = run(["FR_ca", root, "--once"], tmp);
    assert.equal(result.status, 1);
    assert.match(result.stderr, /fr-CA/);
    assert.deepEqual(readdirNames(root), ["en"]);
  });
});

test("the command with no arguments exits with an error asking for the language", async () => {
  await withRoot((root, tmp) => {
    const result = run([], tmp);
    assert.equal(result.status, 1);
    assert.match(result.stderr, /Say which language/);
  });
});
