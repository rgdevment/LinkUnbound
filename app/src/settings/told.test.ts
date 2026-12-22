import { describe, expect, it } from "vitest";
import news from "../news.json";
import { headline, toldFor, toldIn } from "./told";

describe("what a release brings", () => {
  it("reads the news in the language spoken, or the closest one written", () => {
    const [es] = toldFor(["2.14.0"], "es");
    const [chile] = toldFor(["2.14.0"], "es-CL");
    const [en] = toldFor(["2.14.0"], "en");
    const [brazil] = toldFor(["2.14.0"], "pt-BR");
    expect(chile.told).toEqual(es.told);
    expect(brazil.told).toEqual(en.told);
    expect(es.told).not.toEqual(en.told);
    expect(headline("2.14.0", "pt-BR")).toBe(headline("2.14.0", "en"));
    expect(headline("2.14.0", "es-MX")).toBe(headline("2.14.0", "es"));
  });

  it("takes a language's own list as soon as a release carries it", () => {
    const release = {
      version: "9.9.9",
      headline: { es: "Hola", en: "Hello", pt: "Olá" },
      es: [{ title: "es", said: "es" }],
      en: [{ title: "en", said: "en" }],
      pt: [{ title: "pt", said: "pt" }],
    };
    expect(toldIn(release, "pt-BR")).toEqual([{ title: "pt", said: "pt" }]);
    expect(toldIn(release, "fr")).toEqual([{ title: "en", said: "en" }]);
  });

  it("names a whole version once in every entry, with both languages written", () => {
    const versions = news.map((one) => one.version);
    expect(versions.filter((version) => !/^\d+\.\d+\.\d+$/.test(version))).toEqual([]);
    expect(new Set(versions).size).toBe(versions.length);
    for (const one of news) {
      for (const told of [one.es, one.en]) {
        expect(told.length, one.version).toBeGreaterThan(0);
        expect(told.every(({ title, said }) => title.trim() && said.trim())).toBeTruthy();
      }
    }
  });

  it("says nothing of a version it has no news for", () => {
    expect(toldFor(["0.0.0"], "es")).toEqual([]);
    expect(headline("0.0.0", "es")).toBeUndefined();
  });
});
