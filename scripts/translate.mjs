import { copyFileSync, existsSync, mkdirSync, readdirSync, watch as watchFiles, writeFileSync } from "node:fs";
import { join, relative } from "node:path";
import { pathToFileURL } from "node:url";
import { checkDir, codeProblem, report } from "./locales.mjs";

const REFERENCE = "en";
const META = `{\n  "name": ""\n}\n`;
const EMPTY = "{}\n";

const slash = (p) => p.replace(/\\/g, "/");

const SIDES = ["app", "shell"];

const jsonIn = (dir) =>
  existsSync(dir)
    ? readdirSync(dir, { withFileTypes: true })
        .filter((e) => e.isFile() && e.name.endsWith(".json"))
        .map((e) => e.name)
        .sort()
    : [];

const filesOf = (english) => ["meta.json", ...SIDES.flatMap((side) => jsonIn(join(english, side)).map((name) => `${side}/${name}`))];

const parentOf = (code) => (code.includes("-") ? code.slice(0, code.lastIndexOf("-")) : null);

export const scaffold = (root, code) => {
  const problem = codeProblem(code ?? "");
  if (!code || problem) return { ok: false, message: code ? problem : "Say which language: npm run translate -- <code>, for example npm run translate -- fr." };
  const english = join(root, REFERENCE);
  if (!existsSync(english)) return { ok: false, message: `There is no ${slash(english)}/ to copy from. Run this from the project folder.` };
  const dir = join(root, code);
  if (existsSync(dir)) return { ok: true, created: false, dir, files: [] };

  const parent = parentOf(code);
  // A regional variant gets {} files, so it inherits its base language instead of hiding it under English.
  const inherits = parent && existsSync(join(root, parent)) ? parent : null;
  const files = filesOf(english);
  for (const file of files) {
    const target = join(dir, file);
    mkdirSync(join(target, ".."), { recursive: true });
    if (file === "meta.json") writeFileSync(target, META);
    else if (inherits) writeFileSync(target, EMPTY);
    else copyFileSync(join(english, file), target);
  }
  return { ok: true, created: true, dir, files, parent: inherits };
};

export const checkOne = (root, code, { cwd = process.cwd() } = {}) => {
  const all = checkDir(root);
  const languages = all.languages.filter((l) => l.reference || l.code === code);
  const errors = all.general.length + languages.reduce((sum, l) => sum + l.errors.length, 0);
  return { errors, text: report({ ...all, languages, errors }, { cwd }).text };
};

export const watch = (root, code, onCheck, { delay = 200, cwd } = {}) => {
  let timer = null;
  const run = () => {
    timer = null;
    try {
      onCheck(checkOne(root, code, { cwd }));
    } catch (error) {
      onCheck({ errors: 0, text: `The files could not be read yet (${error.message}). The check runs again on the next save.` });
    }
  };
  const watcher = watchFiles(join(root, code), { recursive: true }, () => {
    if (timer) clearTimeout(timer);
    timer = setTimeout(run, delay);
  });
  watcher.on("error", (error) => {
    onCheck({ errors: 0, text: `The folder is no longer watched: ${error.message}` });
    watcher.close();
  });
  const close = watcher.close.bind(watcher);
  watcher.close = () => {
    if (timer) clearTimeout(timer);
    close();
  };
  return watcher;
};

const main = () => {
  const args = process.argv.slice(2);
  const once = args.includes("--once");
  const [code, root = "locales"] = args.filter((a) => a !== "--once");
  const made = scaffold(root, code);
  if (!made.ok) {
    console.error(made.message);
    process.exitCode = 1;
    return;
  }
  const shown = slash(relative(process.cwd(), made.dir));
  if (made.created) {
    const from = made.parent ? `with {} files that take every text from ${made.parent}` : `with the files of ${slash(join(root, REFERENCE))}/ to translate`;
    console.log(`Created ${shown}/ ${from} (${made.files.length} files).`);
    console.log(`Write the name of your language in ${shown}/meta.json, then translate the values. Keys and {{variables}} stay as they are.`);
  } else {
    console.log(`${shown}/ already exists: nothing was copied or overwritten.`);
  }

  const first = checkOne(root, code);
  console.log(`\n${first.text}`);
  if (once) {
    process.exitCode = first.errors ? 1 : 0;
    return;
  }
  console.log(`\nWatching ${shown}/: every save runs the check again. Press Ctrl+C to stop.`);
  watch(root, code, ({ text }) => console.log(`\n— checked at ${new Date().toLocaleTimeString()} —\n${text}`));
};

if (import.meta.url === pathToFileURL(process.argv[1] ?? "").href) main();
