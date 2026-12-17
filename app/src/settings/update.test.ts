import { describe, expect, it } from "vitest";
import { changelogPage, downloadPage } from "./update";

describe("the pages the app links to", () => {
  it("opens the Spanish download page in Spanish and the English one otherwise", () => {
    expect(downloadPage("es")).toBe("https://www.tabear.app/es/#download");
    expect(downloadPage("en")).toBe("https://www.tabear.app/#download");
    expect(downloadPage("pt-BR")).toBe("https://www.tabear.app/#download");
  });

  it("opens the Spanish changelog in Spanish and the English one otherwise", () => {
    expect(changelogPage("es")).toBe("https://www.tabear.app/es/novedades/");
    expect(changelogPage("en")).toBe("https://www.tabear.app/changelog/");
    expect(changelogPage("pt-BR")).toBe("https://www.tabear.app/changelog/");
  });
});
