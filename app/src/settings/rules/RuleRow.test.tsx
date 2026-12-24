import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { ComponentProps } from "react";
import { describe, expect, it, vi } from "vitest";
import RuleRow from "./RuleRow";
import type { Destination, RuleView } from "./types";

const RULE: RuleView = {
  id: "site:github.com",
  browser_id: "chrome",
  profile_id: "Default",
  kind: "site",
  covers: "github.com",
  browser: "Google Chrome",
  profile: "Casa",
  icon: "data:image/png;base64,AA==",
  private: false,
  source_app: null,
  resolved: true,
  profile_gone: false,
  private_gone: false,
};

const CHOICES: Destination[] = [
  {
    browserId: "chrome",
    profileId: "Default",
    label: "Chrome · Casa",
    icon: null,
    opensPrivately: true,
  },
  { browserId: "firefox", profileId: null, label: "Firefox", icon: null, opensPrivately: true },
];

function inList(over: Partial<ComponentProps<typeof RuleRow>> = {}) {
  const props = {
    rule: RULE,
    query: "",
    verdict: null,
    isNew: false,
    choices: CHOICES,
    onRetarget: vi.fn(),
    onEdit: vi.fn(),
    onRemove: vi.fn(),
    ...over,
  };
  render(
    <ul>
      <RuleRow {...props} />
    </ul>,
  );
  return props;
}

const BROKEN: RuleView = { ...RULE, resolved: false, browser: "brave" };
const PICK = "Elegir otro navegador para la regla de github.com";

describe("rule row", () => {
  it("shows the full value in its title, and where it opens, leaving the kind to its group", () => {
    const long = `https://example.org/${"a".repeat(120)}`;
    inList({ rule: { ...RULE, kind: "url", covers: long } });
    const row = screen.getByRole("listitem");
    expect(within(row).queryByText("Esta URL")).toBeNull();
    expect(within(row).getByTitle(long)).toHaveClass("truncate");
    expect(within(row).getByText("Chrome · Casa")).toBeInTheDocument();
  });

  it("names the destination as the catalogue does, with its badge, while it offers it", () => {
    const offered: Destination = {
      browserId: RULE.browser_id,
      profileId: RULE.profile_id,
      label: "Chrome · Casa",
      icon: null,
      profile: { color: "#188038", initial: "C", picture: null },
      opensPrivately: true,
    };
    inList({ choices: [offered] });
    expect(screen.getByText("Chrome · Casa")).toBeInTheDocument();
    expect(document.querySelector("circle")).toHaveAttribute("fill", "#188038");
  });

  it.each([
    ["prefix", "Empieza con"],
    ["suffix", "Termina con"],
    ["contains", "Contiene"],
  ] as const)("says the kind of a %s rule, whose group holds several", (kind, said) => {
    inList({ rule: { ...RULE, kind, covers: "utm" } });
    expect(screen.getByTitle(`${said} · utm`)).toHaveTextContent(`${said} utm`);
  });

  it.each([
    ["the winner", { verdict: "wins" as const }],
    ["a broken rule", { rule: { ...BROKEN, private: true } }],
  ])("keeps the tags of %s plain, the only tone that reads on its ground", (_row, over) => {
    inList({ rule: { ...RULE, private: true }, isNew: true, ...over });
    for (const tag of ["Nueva", "privada"]) {
      expect(screen.getByText(tag)).toHaveClass("bg-fill-h", "text-ink2");
    }
  });

  it("marks every place the search found, whatever the case, and nothing else", () => {
    inList({ rule: { ...RULE, covers: "git.github.com/Git" }, query: " GIT " });
    const marks = [...document.querySelectorAll("mark")].map((m) => m.textContent);
    expect(marks).toEqual(["git", "git", "Git"]);
    expect(screen.getByTitle("git.github.com/Git")).toHaveTextContent("git.github.com/Git");
  });

  it("names the app of a rule the picker bound to a site and an app at once", () => {
    inList({ rule: { ...RULE, source_app: "slack" }, query: "sla" });
    const value = screen.getByTitle("slack · Sitio · github.com");
    expect(value).toHaveTextContent("slack · Sitio github.com");
    expect(value.querySelector("mark")).toHaveTextContent("sla");
  });

  it("marks nothing when the search is blank", () => {
    inList({ query: "   " });
    expect(document.querySelector("mark")).toBeNull();
  });

  it.each([
    ["wins", "Gana"],
    ["also", "También coincide"],
  ] as const)("says under the address that the rule %s", (verdict, said) => {
    inList({ verdict });
    expect(screen.getByTitle("github.com").parentElement).toHaveTextContent(said);
  });

  it("tags a rule just added", () => {
    inList({ isNew: true });
    expect(screen.getByText("Nueva")).toBeInTheDocument();
  });

  it("offers edit and delete, each named after what the rule covers", async () => {
    const { onEdit, onRemove } = inList();
    await userEvent.click(screen.getByRole("button", { name: "Editar la regla de github.com" }));
    await userEvent.click(screen.getByRole("button", { name: "Eliminar la regla de github.com" }));
    expect(onEdit).toHaveBeenCalledOnce();
    expect(onRemove).toHaveBeenCalledOnce();
  });

  it("deletes once for a double click, and once for Enter held down", async () => {
    const user = userEvent.setup();
    const { onRemove } = inList();
    const remove = screen.getByRole("button", { name: "Eliminar la regla de github.com" });
    await user.dblClick(remove);
    expect(onRemove).toHaveBeenCalledTimes(1);
    await user.keyboard("{Enter>3/}");
    expect(onRemove).toHaveBeenCalledTimes(2);
  });

  it("names a rule for an app by the app", () => {
    inList({ rule: { ...RULE, kind: "any", covers: "", source_app: "teams" } });
    expect(screen.getByTitle("teams")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Editar la regla de teams" })).toBeInTheDocument();
  });

  it("marks a private rule", () => {
    inList({ rule: { ...RULE, private: true } });
    expect(screen.getByText("privada")).toBeInTheDocument();
  });

  it("explains a rule whose browser is gone and offers to choose another", async () => {
    const { onRetarget } = inList({ rule: BROKEN });
    expect(screen.getByText(/brave ya no está instalado/)).toBeInTheDocument();
    const pick = screen.getByRole("button", { name: PICK });
    expect(pick).toHaveTextContent("Elegir otro navegador");
    await userEvent.click(pick);
    await userEvent.click(screen.getByRole("option", { name: /Firefox/ }));
    expect(onRetarget).toHaveBeenCalledWith("firefox\0");
  });

  it.each([
    ["with others to choose", CHOICES],
    ["with none", []],
  ])("never shows the id of a removed browser whose name was lost, %s", (_with, choices) => {
    inList({ rule: { ...BROKEN, browser_id: "custom-1", browser: null }, choices });
    expect(screen.getByText(/^El navegador de esta regla ya no está/)).toHaveClass("text-caution");
    expect(screen.getByRole("listitem").innerHTML).not.toMatch(/custom-1|null/);
  });

  it("gives the broken rule's pick button a hover", () => {
    inList({ rule: BROKEN });
    expect(screen.getByRole("button", { name: PICK }).className).toContain("hover:");
  });

  it("paints a broken rule with caution, never danger", () => {
    inList({ rule: BROKEN });
    expect(screen.getByRole("listitem")).toHaveClass("bg-caution-soft");
    expect(screen.getByText(/brave ya no está instalado/)).toHaveClass("text-caution");
    expect(screen.getByRole("listitem").innerHTML).not.toContain("danger");
  });

  it("blames the profile, not the browser, when only the profile is gone", () => {
    inList({ rule: { ...RULE, resolved: false, profile_gone: true, profile: null } });
    expect(
      screen.getByText(/El perfil de Google Chrome que usaba esta regla ya no está/),
    ).toBeInTheDocument();
    expect(screen.queryByText(/ya no está instalado/)).toBeNull();
  });

  it("blames the private window when the browser is there and opens none", () => {
    inList({ rule: { ...RULE, private: true, resolved: false, private_gone: true } });
    expect(screen.getByText(/Google Chrome no abre ventanas privadas/)).toBeInTheDocument();
    expect(screen.queryByText(/ya no está/)).toBeNull();
    expect(screen.getByRole("button", { name: PICK })).toBeInTheDocument();
  });

  it("offers no way to choose another browser when there is none to choose", () => {
    inList({ rule: BROKEN, choices: [] });
    expect(screen.getByText(/brave ya no está instalado/)).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: PICK })).toBeNull();
  });

  it("still says where a rule opens when there is no browser to choose", () => {
    inList({ choices: [] });
    expect(screen.getByText("Google Chrome · Casa")).toBeInTheDocument();
  });

  it.each([RULE, BROKEN])("drops its menu away from the edge it sits on: %#", async (rule) => {
    inList({ rule });
    await userEvent.click(screen.getByRole("button", { name: /navegador para|Navegador para/ }));
    expect(screen.getByRole("listbox")).toHaveClass("right-0");
  });
});
