/// <reference types="vitest/config" />
import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import { existsSync, readdirSync } from "node:fs";
import { join, resolve } from "node:path";
import { defineConfig, type Plugin } from "vite";
import { configDefaults } from "vitest/config";
import { fileProblems } from "./src/localeFiles.ts";

// Stryker instruments the sources in place, and these tests read them as text.
const READS_SOURCES = ["src/ipcContract.test.ts", "src/tests/design/**"];

/// Fails the build when a language folder lacks a file English has, or has one it does not.
function localeFiles(): Plugin {
  const root = resolve(import.meta.dirname, "../locales");
  return {
    name: "locale-files",
    apply: "build",
    buildStart() {
      const files: Record<string, string[]> = {};
      for (const code of readdirSync(root, { withFileTypes: true })) {
        if (!code.isDirectory()) continue;
        const own: string[] = [];
        if (existsSync(join(root, code.name, "meta.json"))) own.push("meta.json");
        const app = join(root, code.name, "app");
        if (existsSync(app)) {
          for (const file of readdirSync(app).filter((name) => name.endsWith(".json"))) {
            own.push(`app/${file}`);
          }
        }
        files[code.name] = own;
      }
      const problems = fileProblems(files);
      if (problems.length) this.error(problems.join(String.fromCharCode(10)));
    },
  };
}

export default defineConfig({
  plugins: [react(), tailwindcss(), localeFiles()],

  test: {
    environment: "jsdom",
    setupFiles: "./src/tests/setup.ts",
    include: ["src/**/*.test.ts?(x)"],
    exclude: process.env.STRYKER_MUTATOR_WORKER
      ? [...configDefaults.exclude, ...READS_SOURCES]
      : configDefaults.exclude,
    env: { TZ: "UTC" },
    css: { include: [/(index|focus)[.]css/] },
    coverage: {
      provider: "v8" as const,
      reporter: ["text-summary", "lcov"],
      reportsDirectory: "coverage",
      include: ["src/**/*.{ts,tsx}"],
      exclude: ["src/tests/**", "src/main.tsx", "src/vite-env.d.ts"],
    },
  },

  clearScreen: false,
  server: { port: 1420, strictPort: true, fs: { allow: [".."] } },
});
