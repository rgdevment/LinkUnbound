import { describe, expect, it } from "vitest";
import handlersText from "../src-tauri/tests/ipc/handlers.txt?raw";

// The Rust side pins this list in app/src-tauri/tests/ipc, beside the shape of each answer.
const handlers = handlersText.split(/\r?\n/).filter(Boolean);

const pages = import.meta.glob(["./**/*.ts", "./**/*.tsx", "!./**/*.test.*", "!./tests/**"], {
  query: "?raw",
  import: "default",
  eager: true,
}) as Record<string, string>;
const files = Object.entries(pages).map(([path, text]) => ({ path, text }));

describe("the commands the page calls", () => {
  it("are all registered in Rust", () => {
    const called = files.flatMap(({ path, text }) =>
      [...text.matchAll(/\binvoke(?:<[^(]*>)?\(\s*"([a-z_]+)"/g)].map((m) => ({
        path,
        name: m[1],
      })),
    );
    expect(called.length).toBeGreaterThan(30);
    expect(called.filter(({ name }) => !handlers.includes(name))).toEqual([]);
  });

  it("are all registered in Rust when the name is held in a variable first", () => {
    // `invoke(command, ...)` takes its name from a literal elsewhere, so any literal that begins
    // like a command has to be one.
    const families = new Set(handlers.filter((h) => h.includes("_")).map((h) => h.split("_")[0]));
    const literals = files.flatMap(({ path, text }) =>
      [...text.matchAll(/"([a-z]+_[a-z_]+)"/g)]
        .filter((m) => families.has(m[1].split("_")[0]))
        .map((m) => ({ path, name: m[1] })),
    );
    expect(literals.length).toBeGreaterThan(0);
    expect(literals.filter(({ name }) => !handlers.includes(name))).toEqual([]);
  });

  it("leave no registered command that the page never names", () => {
    const used = new Set(
      files.flatMap(({ text }) => [...text.matchAll(/"([a-z_]+)"/g)].map((m) => m[1])),
    );
    expect(handlers.filter((h) => !used.has(h))).toEqual([]);
  });
});
