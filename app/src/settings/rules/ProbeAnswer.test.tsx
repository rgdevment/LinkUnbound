import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import ProbeAnswer from "./ProbeAnswer";
import type { Answer } from "./probe";
import type { Probe, RuleView, Why } from "./types";

const RULE: RuleView = {
  id: "host:a.test",
  browser_id: "chrome",
  profile_id: "Default",
  kind: "host",
  covers: "a.test",
  browser: "Google Chrome",
  profile: "Casa",
  icon: null,
  private: false,
  source_app: null,
  resolved: true,
  profile_gone: false,
  private_gone: false,
};

const NEXT: RuleView = { ...RULE, id: "site:a.test", kind: "site" };
const NONE: Probe = { winner: null, why: null, also: [], site: "a.test", file_type: null };

function mount(answer: Partial<Answer>) {
  const onCreate = vi.fn();
  render(
    <ProbeAnswer
      answer={{ probe: null, refusal: null, ...answer }}
      choices={[]}
      onCreate={onCreate}
    />,
  );
  return onCreate;
}

describe("probe answer", () => {
  it("is on screen, empty, before the answer is in", () => {
    mount({});
    expect(screen.getByRole("status")).toBeEmptyDOMElement();
  });

  it("says where the link would open, and that a private window will be used", () => {
    mount({ probe: { ...NONE, winner: { ...RULE, private: true }, why: "alone" } });
    const said = screen.getByRole("status");
    expect(said).toHaveTextContent("Se abriría en");
    expect(said).toHaveTextContent("Google Chrome");
    expect(said).toHaveTextContent("Casa");
    expect(said).toHaveTextContent("privada");
  });

  it.each<[Why, string]>([
    ["alone", "Gana «Subdominio · a.test»: es la única regla que coincide."],
    ["origin", "una regla «Desde» gana sobre las que miran la dirección"],
    ["narrower", "es más específica que «Sitio · a.test»"],
    ["earlier", "es tan específica como «Sitio · a.test» y está antes en la lista"],
  ])("gives the reason when the rule wins as %s", (why, sentence) => {
    mount({ probe: { ...NONE, winner: RULE, why, also: why === "alone" ? [] : [NEXT] } });
    expect(screen.getByRole("status")).toHaveTextContent(sentence);
  });

  it("warns that the winning rule can no longer open where it points", () => {
    mount({ probe: { ...NONE, winner: { ...RULE, resolved: false }, why: "alone" } });
    expect(screen.getByRole("status")).toHaveTextContent(
      "ya no puede abrir el enlace en Google Chrome",
    );
    expect(screen.queryByText("Se abriría en")).toBeNull();
  });

  it("names no browser when the one of the winning rule lost its name", () => {
    const winner = { ...RULE, browser_id: "custom-1", browser: null, resolved: false };
    mount({ probe: { ...NONE, winner, why: "alone" } });
    const said = screen.getByRole("status");
    expect(said).toHaveTextContent("es de un navegador que ya no está: el selector te preguntará");
    expect(said).not.toHaveTextContent(/custom-1|null/);
  });

  it.each([
    [NONE, "a.test", { kind: "site", value: "a.test" }],
    [{ ...NONE, site: "", file_type: "pdf" }, ".pdf", { kind: "file_type", value: "pdf" }],
  ])("offers a rule for what nothing matches: %#", async (probe, target, draft) => {
    const onCreate = mount({ probe });
    expect(screen.getByRole("status")).toHaveTextContent("Ninguna regla coincide");
    expect(screen.getByRole("status")).toHaveTextContent("te preguntará dónde abrirlo");
    await userEvent.tab();
    expect(screen.getByRole("button", { name: `Crear una regla para ${target}` })).toHaveFocus();
    await userEvent.keyboard("{Enter}");
    expect(onCreate).toHaveBeenCalledWith(draft);
  });

  it("keeps the whole name of a long site in the title of its button", () => {
    const site = `${"a".repeat(55)}.test`;
    mount({ probe: { ...NONE, site } });
    const create = screen.getByRole("button", { name: `Crear una regla para ${site}` });
    expect(create).toHaveAttribute("title", `Crear una regla para ${site}`);
    expect(within(create).getByText(`Crear una regla para ${site}`)).toHaveClass("truncate");
  });

  it("says why a link is refused", () => {
    mount({ refusal: "Eso no es una dirección completa" });
    expect(screen.getByRole("status")).toHaveTextContent("Eso no es una dirección completa");
  });
});
