import { describe, expect, it } from "vitest";
import { fileProblems } from "./localeFiles";

const EN = ["meta.json", "app/settings.json", "app/settings.macos.json"];

describe("fileProblems", () => {
  it("accepts a language with the same files as English", () => {
    expect(fileProblems({ en: EN, es: [...EN] })).toEqual([]);
  });

  it("says which file is missing and where to copy it from", () => {
    expect(fileProblems({ en: EN, "es-CL": ["meta.json", "app/settings.json"] })).toEqual([
      "Missing locales/es-CL/app/settings.macos.json: copy it from locales/en/app/",
    ]);
    expect(fileProblems({ en: EN, es: ["app/settings.json", "app/settings.macos.json"] })).toEqual([
      "Missing locales/es/meta.json: copy it from locales/en/",
    ]);
  });

  it("rejects a file English does not have", () => {
    expect(fileProblems({ en: EN, es: [...EN, "app/extra.json"] })).toEqual([
      "Unexpected locales/es/app/extra.json: locales/en/ has no such file, delete or rename it",
    ]);
  });

  it("needs the reference language", () => {
    expect(fileProblems({ es: EN })[0]).toBe("Missing locales/en/: it is the reference language");
  });
});
