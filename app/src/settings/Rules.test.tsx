import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import Live from "./Live";
import Rules from "./Rules";
import Toasts from "./Toasts";

const invoke = vi.fn();
vi.mock("@tauri-apps/api/core", () => ({
  invoke: (...a: unknown[]) => invoke(...a),
}));

const SITE = {
  id: "site:github.com",
  browser_id: "chrome",
  profile_id: "Default",
  kind: "site" as const,
  covers: "github.com",
  browser: "Google Chrome",
  profile: "Tu Chrome",
  icon: "data:image/png;base64,iVBORw0KGgo=",
  private: false,
  source_app: null,
  resolved: true,
  profile_gone: false,
  private_gone: false,
};

const LINK = {
  id: "url:https://mail.proton.me/inbox",
  browser_id: "firefox",
  profile_id: null,
  kind: "url" as const,
  covers: "https://mail.proton.me/inbox",
  browser: "Mozilla Firefox",
  profile: null,
  icon: null,
  private: true,
  source_app: null,
  resolved: true,
  profile_gone: false,
  private_gone: false,
};

const FROM_TEAMS = {
  id: "any@teams",
  browser_id: "edge",
  profile_id: "Work",
  kind: "any" as const,
  covers: "",
  browser: "Microsoft Edge",
  profile: "Trabajo",
  icon: null,
  private: false,
  source_app: "teams",
  resolved: true,
  profile_gone: false,
  private_gone: false,
};

const GONE = {
  id: "site:gitlab.com",
  browser_id: "brave",
  profile_id: null,
  kind: "site" as const,
  covers: "gitlab.com",
  browser: "brave",
  profile: null,
  icon: null,
  private: false,
  source_app: null,
  resolved: false,
  profile_gone: false,
  private_gone: false,
};

const BROWSERS = [
  {
    id: "chrome",
    name: "Google Chrome",
    short: "Chrome",
    profiles: [
      { id: "Default", color: "#1a73e8", initial: "T", picture: null },
      { id: "Profile 2", color: "#188038", initial: "T", picture: null },
    ],
    profile_names: [
      ["Default", "Tu Chrome"],
      ["Profile 2", "Trabajo"],
    ],
    private: true,
    hidden: false,
    icon: null,
  },
  {
    id: "firefox",
    name: "Mozilla Firefox",
    short: "Firefox",
    profiles: [],
    profile_names: [],
    private: true,
    hidden: false,
  },
  {
    id: "plain",
    name: "Plain Viewer",
    short: "Plain",
    profiles: [],
    profile_names: [],
    private: false,
    hidden: false,
  },
  {
    id: "edge",
    name: "Microsoft Edge",
    short: "Edge",
    profiles: [{ id: "Default", color: "#e37400", initial: "P", picture: null }],
    profile_names: [["Default", "Personal"]],
    private: true,
    hidden: true,
  },
];

const APP_BOX = "Busca una aplicación o escribe su nombre";

type Rule = { id: string };
type Args = { id: string; removed: { at: number; rule: Rule } };
type Answer = (args: Args) => Promise<unknown>;

function answers(list: unknown[], overrides: Record<string, Answer> = {}) {
  invoke.mockImplementation((cmd: string, args: Args) => {
    if (cmd in overrides) return overrides[cmd](args);
    if (cmd === "browsers_list") return Promise.resolve(BROWSERS);
    if (cmd === "apps_seen") return Promise.resolve([]);
    return Promise.resolve(list);
  });
}

/// A list that changes as the commands would change it on disk.
function store(initial: Rule[], overrides: Record<string, Answer> = {}) {
  let list = [...initial];
  answers([], {
    rules_list: () => Promise.resolve(list),
    rules_remove: ({ id }) => {
      const at = list.findIndex((rule) => rule.id === id);
      const removed = { at, rule: list[at] };
      list = list.filter((rule) => rule.id !== id);
      return Promise.resolve({ rules: list, removed });
    },
    rules_restore: ({ removed }) => {
      list = [...list.slice(0, removed.at), removed.rule, ...list.slice(removed.at)];
      return Promise.resolve(list);
    },
    ...overrides,
  });
}

const calls = (command: string) => invoke.mock.calls.filter(([c]) => c === command);

function Page({ shown = true }: { shown?: boolean }) {
  return (
    <Live>
      <Toasts>
        <main>{shown && <Rules />}</main>
      </Toasts>
    </Live>
  );
}

const mount = () => render(<Page />);

const button = (name: string | RegExp) => screen.getByRole("button", { name });
const addButton = () => button("Agregar regla");
const editOf = (of: string) => button(`Editar la regla de ${of}`);
const removeOf = (of: string) => button(`Eliminar la regla de ${of}`);
const search = () => screen.getByRole("searchbox", { name: "Buscar reglas o probar un enlace" });
const title = () => screen.getByRole("heading", { level: 1 });
const value = () => screen.getByRole("textbox", { name: "google.com" });
const kindButton = () => button(/^Cuándo:/);
const groups = () => screen.queryAllByRole("heading", { level: 2 }).map((h) => h.textContent);
const shownRules = () =>
  [...document.querySelectorAll("li[data-row]")].map((row) => row.getAttribute("data-row"));
const rowOf = (of: string) => screen.getByTitle(of).closest("li") as HTMLElement;
const count = () => screen.getAllByRole("status").find((one) => one.tagName === "SPAN");
const probed = () => document.querySelector("output") as HTMLElement;

async function loaded(of = "github.com") {
  mount();
  await screen.findByTitle(of);
}

async function destination(of: string) {
  return await screen.findByRole("button", { name: `Navegador para la regla de ${of}` });
}

async function tabTo(target: HTMLElement) {
  for (let step = 0; step < 60 && document.activeElement !== target; step++) await userEvent.tab();
  expect(target).toHaveFocus();
}

async function press(target: HTMLElement, keys = "{Enter}") {
  await tabTo(target);
  await userEvent.keyboard(keys);
}

async function pickKind(name: string) {
  await userEvent.click(kindButton());
  await userEvent.click(screen.getByRole("menuitemradio", { name }));
}

const rule = (id: string, over: Partial<typeof SITE> | Record<string, unknown>) => ({
  ...SITE,
  id,
  ...over,
});

describe("rules", () => {
  beforeEach(() => {
    invoke.mockReset();
    answers([SITE, LINK, FROM_TEAMS, GONE]);
  });

  it("explains how rules are made instead of showing an empty box", async () => {
    answers([]);
    mount();
    expect(await screen.findByText(/Todavía no hay ninguna regla/)).toBeInTheDocument();
    expect(screen.getByText(/Solo esta vez/)).toBeInTheDocument();
    expect(screen.queryByRole("searchbox")).toBeNull();
  });

  /// The empty screen used to send people to the picker and nowhere else; a rule for a site one
  /// has not visited yet is written here, and the same command the picker's choice would write.
  it("adds a rule from the empty screen, the way the picker would write it", async () => {
    answers([], { rules_add: () => Promise.resolve([SITE]) });
    mount();
    await userEvent.click(await screen.findByRole("button", { name: "Agregar regla" }));

    await userEvent.type(value(), "github.com");
    await userEvent.click(button("Abrir en"));
    await userEvent.click(screen.getByRole("option", { name: /Chrome · Trabajo/ }));
    await userEvent.click(screen.getByRole("checkbox", { name: "En ventana privada" }));
    await userEvent.click(button("Guardar"));

    expect(invoke).toHaveBeenCalledWith("rules_add", {
      kind: "site",
      value: "github.com",
      browserId: "chrome",
      profileId: "Profile 2",
      private: true,
    });
    expect(await screen.findByTitle("github.com")).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Guardar" })).toBeNull();
    expect(within(rowOf("github.com")).getByText("Nueva")).toBeInTheDocument();
    expect(screen.getByRole("region", { name: "Regla guardada" })).toBeInTheDocument();
  });

  it("offers the form above an existing list too", async () => {
    await loaded();
    await userEvent.click(addButton());
    expect(kindButton()).toHaveAccessibleName("Cuándo: Todo el sitio");
    expect(value()).toBeInTheDocument();
    await userEvent.click(button("Cancelar"));
    expect(screen.queryByRole("form")).toBeNull();
  });

  /// The hint under the kind is the one thing that says what to type: it follows the kind.
  it("changes the hint with the kind, and sends no profile for a browser without one", async () => {
    answers([], { rules_add: () => Promise.resolve([LINK]) });
    mount();
    await userEvent.click(await screen.findByRole("button", { name: "Agregar regla" }));
    await pickKind("Los enlaces de una aplicación");
    const box = screen.getByRole("combobox", { name: APP_BOX });
    await userEvent.type(box, "teams");
    await userEvent.click(button("Abrir en"));
    await userEvent.click(screen.getByRole("option", { name: /Firefox/ }));
    await userEvent.click(button("Guardar"));
    expect(invoke).toHaveBeenCalledWith("rules_add", {
      kind: "app",
      value: "teams",
      browserId: "firefox",
      profileId: null,
      private: false,
    });
  });

  /// Saved, such a rule would wear the badge and never fire: the box is greyed for a browser
  /// with no private window, and a tick made earlier is not sent along.
  it("cannot ask for a private window from a browser that has none", async () => {
    answers([], { rules_add: () => Promise.resolve([SITE]) });
    mount();
    await userEvent.click(await screen.findByRole("button", { name: "Agregar regla" }));
    await userEvent.type(value(), "github.com");
    const box = screen.getByRole("checkbox", { name: "En ventana privada" });
    await userEvent.click(box);
    expect(box).toBeChecked();
    await userEvent.click(button("Abrir en"));
    await userEvent.click(screen.getByRole("option", { name: /Plain/ }));
    expect(box).toBeDisabled();
    expect(box).not.toBeChecked();
    await userEvent.click(button("Guardar"));
    expect(invoke).toHaveBeenCalledWith("rules_add", {
      kind: "site",
      value: "github.com",
      browserId: "plain",
      profileId: null,
      private: false,
    });
  });

  /// A refusal stays with the form, worded, so what was typed can be fixed rather than retyped.
  it("keeps the form and says why when the value is refused", async () => {
    answers([], { rules_add: () => Promise.reject("ruleValueNotHost") });
    mount();
    await userEvent.click(await screen.findByRole("button", { name: "Agregar regla" }));
    await userEvent.type(value(), "just words");
    await userEvent.click(button("Guardar"));
    expect(await screen.findByText(/no es un dominio/)).toBeInTheDocument();
    expect(value()).toHaveValue("just words");
  });

  it("names what each rule covers and where it opens", async () => {
    await loaded();
    const where = await destination("github.com");
    expect(where).toHaveTextContent("Chrome · Tu Chrome");
  });

  it("keeps the full value of a long address in its title", async () => {
    mount();
    expect(await screen.findByTitle("https://mail.proton.me/inbox")).toBeInTheDocument();
  });

  /// A browser with profiles is one destination per profile, as in the picker.
  it("points a rule at another destination, profile and all", async () => {
    mount();
    await userEvent.click(await destination("github.com"));
    const options = within(screen.getByRole("listbox")).getAllByRole("option");
    expect(options.map((o) => o.textContent)).toEqual([
      expect.stringContaining("Chrome · Tu Chrome"),
      expect.stringContaining("Chrome · Trabajo"),
      expect.stringContaining("Firefox"),
      expect.stringContaining("Plain"),
    ]);
    await userEvent.click(options[1]);
    expect(invoke).toHaveBeenCalledWith("rules_retarget", {
      id: "site:github.com",
      browserId: "chrome",
      profileId: "Profile 2",
    });
    expect(screen.queryByRole("listbox")).toBeNull();
  });

  it("sends no profile for a browser that has none", async () => {
    mount();
    await userEvent.click(await destination("github.com"));
    await userEvent.click(screen.getByRole("option", { name: /Firefox/ }));
    expect(invoke).toHaveBeenCalledWith("rules_retarget", {
      id: "site:github.com",
      browserId: "firefox",
      profileId: null,
    });
  });

  it("points a rule at another destination from the keyboard alone", async () => {
    await loaded();
    await press(await destination("github.com"));
    await userEvent.keyboard("{ArrowDown}{Enter}");
    expect(invoke).toHaveBeenCalledWith("rules_retarget", {
      id: "site:github.com",
      browserId: "chrome",
      profileId: "Profile 2",
    });
    expect(screen.queryByRole("listbox")).toBeNull();
    expect(await destination("github.com")).toHaveFocus();
  });

  it("closes the list with Escape and changes nothing", async () => {
    mount();
    await userEvent.click(await destination("github.com"));
    await userEvent.keyboard("{ArrowDown}{Escape}");
    expect(screen.queryByRole("listbox")).toBeNull();
    expect(calls("rules_retarget")).toHaveLength(0);
    expect(await destination("github.com")).toHaveFocus();
  });

  it("keeps the list and says why when a change is refused", async () => {
    answers([SITE], { rules_retarget: () => Promise.reject("ruleGone") });
    mount();
    await userEvent.click(await destination("github.com"));
    await userEvent.click(screen.getByRole("option", { name: /Firefox/ }));
    expect(await screen.findByRole("alert")).toHaveTextContent("Esa regla ya no está");
    expect(screen.getByTitle("github.com")).toBeInTheDocument();
  });

  /// Offering a hidden browser would put it back in the picker; not naming one
  /// a rule already points at shows somebody else's destination instead.
  it("names a destination it does not offer, rather than showing another one", async () => {
    answers([{ ...SITE, browser_id: "edge", profile_id: null, browser: "Microsoft Edge" }]);
    mount();
    const picker = await destination("github.com");
    expect(picker).toHaveTextContent("Microsoft Edge");
    await userEvent.click(picker);
    expect(screen.queryByRole("option", { name: /Microsoft Edge/ })).toBeNull();
  });

  it("shows a rule bound to an origin by the app it came from", async () => {
    await loaded("teams");
    const group = screen.getByRole("region", { name: "Desde una aplicación" });
    expect(within(group).getByTitle("teams")).toBeInTheDocument();
  });

  it("marks the rules that open in a private window", async () => {
    mount();
    expect(await screen.findByText("privada")).toBeInTheDocument();
  });

  /// In a private rule a browser with no private window would turn the rule into one that never
  /// fires: it is shown, greyed, and cannot be chosen.
  it("greys the browsers without a private window in a private rule's picker", async () => {
    mount();
    await userEvent.click(await destination("https://mail.proton.me/inbox"));
    const plain = screen.getByRole("option", { name: /Plain/ });
    expect(plain).toHaveAttribute("aria-disabled", "true");
    expect(plain).toHaveTextContent("sin ventana privada");
    await userEvent.click(plain);
    expect(calls("rules_retarget")).toHaveLength(0);
    expect(screen.getByRole("listbox")).toBeInTheDocument();
  });

  it("keeps the edit and delete buttons in sight on every row", async () => {
    await loaded();
    for (const of of ["github.com", "https://mail.proton.me/inbox", "teams", "gitlab.com"]) {
      expect(editOf(of)).toBeVisible();
      expect(removeOf(of)).toBeVisible();
    }
  });

  it("offers no reordering", async () => {
    await loaded();
    expect(screen.queryByRole("button", { name: /Subir la regla/ })).toBeNull();
    expect(screen.queryByRole("button", { name: /Bajar la regla/ })).toBeNull();
  });

  it("says that the rule higher up wins", async () => {
    mount();
    expect(await screen.findByText(/gana la que está más arriba/)).toBeInTheDocument();
  });

  it("surfaces a broken store instead of showing no rules at all", async () => {
    answers([], { rules_list: () => Promise.reject("rules.json could not be read") });
    mount();
    expect(await screen.findByText(/could not be read/)).toBeInTheDocument();
  });

  describe("groups", () => {
    const ANY = rule("any", { kind: "any", covers: "", source_app: null });

    it("go from the broken ones and the app down to any link, in the order each came", async () => {
      answers([
        ANY,
        rule("file", { kind: "file_type", covers: "pdf" }),
        rule("z", { covers: "z.test" }),
        rule("host", { kind: "host", covers: "a.test" }),
        rule("contains", { kind: "contains", covers: "utm" }),
        rule("a", { covers: "a.test" }),
        LINK,
        rule("prefix", { kind: "prefix", covers: "https://a.test/" }),
        FROM_TEAMS,
        GONE,
      ]);
      await loaded("z.test");
      expect(groups()).toEqual([
        "Necesitan un navegador",
        "Desde una aplicación",
        "Una dirección exacta",
        "Parte de la dirección",
        "Subdominio",
        "Todo el sitio",
        "Tipo de archivo",
        "Cualquier enlace",
      ]);
      expect(shownRules()).toEqual([
        GONE.id,
        FROM_TEAMS.id,
        LINK.id,
        "contains",
        "prefix",
        "host",
        "z",
        "a",
        "file",
        "any",
      ]);
      const last = screen.getByRole("region", { name: "Cualquier enlace" });
      expect(within(last).getByTitle("Cualquier enlace")).toBeInTheDocument();
    });

    it("have no broken one while every rule has its browser", async () => {
      answers([SITE, LINK]);
      await loaded();
      expect(groups()).toEqual(["Una dirección exacta", "Todo el sitio"]);
    });
  });

  describe("search", () => {
    it("counts how many of all the rules the search leaves", async () => {
      await loaded();
      expect(screen.getByText(/^4 reglas\. /)).toBeInTheDocument();
      expect(count()).toBeEmptyDOMElement();
      await userEvent.type(search(), "git");
      expect(screen.getByText(/^2 de 4 reglas\. /)).toBeInTheDocument();
      expect(count()).toHaveTextContent("2 de 4 reglas");
    });

    it("puts the cursor in the search from its icon", async () => {
      await loaded();
      const icon = search().previousElementSibling;
      if (!icon) throw new Error("no icon beside the search");
      await userEvent.click(icon);
      expect(search()).toHaveFocus();
    });

    it("marks where the search found a match, whatever the case", async () => {
      await loaded();
      await userEvent.type(search(), "GIT");
      const marks = [...document.querySelectorAll("mark")];
      expect(marks.map((m) => m.textContent)).toEqual(["git", "git"]);
      expect(shownRules()).toEqual([GONE.id, SITE.id]);
    });

    it("filters as it is typed, without testing anything", async () => {
      await loaded();
      await tabTo(search());
      await userEvent.keyboard("google chrome");
      await new Promise((done) => setTimeout(done, 300));
      expect(shownRules()).toEqual([SITE.id]);
      expect(calls("rules_probe")).toHaveLength(0);
      expect(probed()).toBeNull();
    });

    it.each([
      ["teams", "the app", "teams"],
      ["firefox", "the browser", "https://mail.proton.me/inbox"],
      ["tu chrome", "the profile", "github.com"],
    ])("finds a rule by %s, %s", async (said, _where, of) => {
      await loaded();
      await userEvent.type(search(), said);
      expect(count()).toHaveTextContent("1 de 4 reglas");
      expect(screen.getByTitle(of)).toBeInTheDocument();
    });

    /// A short name need not be part of the full one: «Nightly» is drawn as «Firefox Nightly».
    it("finds a rule by the short name its row shows", async () => {
      const renamed = BROWSERS.map((b) => (b.id === "firefox" ? { ...b, short: "Zorro" } : b));
      answers([SITE, LINK, FROM_TEAMS, GONE], { browsers_list: () => Promise.resolve(renamed) });
      await loaded();
      await userEvent.type(search(), "zorro");
      expect(shownRules()).toEqual([LINK.id]);
    });

    it("finds a rule by its kind", async () => {
      answers([SITE, rule("contains", { kind: "contains", covers: "utm" })]);
      await loaded();
      await userEvent.type(search(), "contiene");
      expect(shownRules()).toEqual(["contains"]);
    });

    it("says nothing matches, and clearing brings every rule back with the cursor in the box", async () => {
      await loaded();
      await userEvent.type(search(), "zzz");
      expect(screen.getByText("Ninguna regla coincide con la búsqueda")).toBeInTheDocument();
      await press(button("Borrar la búsqueda"));
      expect(search()).toHaveValue("");
      expect(search()).toHaveFocus();
      expect(shownRules()).toHaveLength(4);
    });

    it("is emptied by Escape, and keeps the cursor", async () => {
      await loaded();
      await tabTo(search());
      await userEvent.keyboard("git{Escape}");
      expect(search()).toHaveValue("");
      expect(search()).toHaveFocus();
      expect(shownRules()).toHaveLength(4);
    });

    it("gives the controls of the page a hover", async () => {
      await loaded();
      await userEvent.type(search(), "git");
      for (const control of [addButton(), button("Borrar la búsqueda"), removeOf("github.com")]) {
        expect(control.className).toContain("hover:");
      }
    });
  });

  describe("a rule whose browser is gone", () => {
    const fixed = () =>
      answers([SITE, GONE], {
        rules_retarget: () =>
          Promise.resolve([SITE, { ...GONE, resolved: true, browser: "Mozilla Firefox" }]),
      });
    const PICK = "Elegir otro navegador para la regla de gitlab.com";

    it("moves to its group once it has a browser, and keeps the focus in its row", async () => {
      fixed();
      await loaded("gitlab.com");
      await press(button(PICK));
      await userEvent.keyboard("{Enter}");
      expect(await destination("gitlab.com")).toHaveFocus();
      expect(groups()).toEqual(["Todo el sitio"]);
      expect(screen.queryByText("Ninguna regla coincide con la búsqueda")).toBeNull();
    });

    it("says so in its row, and names the browser it lost", async () => {
      await loaded("gitlab.com");
      const row = rowOf("gitlab.com");
      expect(within(row).getByText(/brave ya no está instalado/)).toBeInTheDocument();
      expect(within(row).getByText(/el selector vuelve a preguntar/)).toBeInTheDocument();
    });

    it("opens its own destination list from «Elegir otro navegador»", async () => {
      await loaded("gitlab.com");
      await userEvent.click(await screen.findByRole("button", { name: PICK }));
      const list = within(rowOf("gitlab.com")).getByRole("listbox");
      await userEvent.click(within(list).getByRole("option", { name: /Firefox/ }));
      expect(invoke).toHaveBeenCalledWith("rules_retarget", {
        id: "site:gitlab.com",
        browserId: "firefox",
        profileId: null,
      });
    });

    it("shows the rows that resolve without the note", async () => {
      await loaded();
      expect(screen.getAllByText(/ya no está instalado/)).toHaveLength(1);
      expect(screen.getAllByRole("button", { name: /^Elegir otro navegador/ })).toHaveLength(1);
    });
  });

  describe("deleting", () => {
    const REMOVE = "rules_remove";
    const notice = (of = "github.com") =>
      screen.queryByRole("region", { name: `Regla de ${of} eliminada` });

    beforeEach(() => store([SITE, LINK, FROM_TEAMS]));

    it("does not ask, takes the row away and says the picker will ask again", async () => {
      await loaded();
      await press(removeOf("https://mail.proton.me/inbox"));
      expect(screen.queryByRole("alertdialog")).toBeNull();
      expect(invoke).toHaveBeenCalledWith(REMOVE, { id: LINK.id });
      expect(screen.queryByTitle("https://mail.proton.me/inbox")).toBeNull();
      expect(notice("https://mail.proton.me/inbox")).toHaveTextContent(/volverá a preguntar/);
    });

    it("moves the focus to the delete button of the next row", async () => {
      await loaded();
      await press(removeOf("https://mail.proton.me/inbox"));
      expect(removeOf("github.com")).toHaveFocus();
    });

    it("moves it to the row before when the last one goes", async () => {
      await loaded();
      await press(removeOf("github.com"));
      expect(removeOf("https://mail.proton.me/inbox")).toHaveFocus();
    });

    it("moves it to the title when no rule is left", async () => {
      store([SITE]);
      await loaded();
      await press(removeOf("github.com"));
      expect(screen.getByText(/Todavía no hay ninguna regla/)).toBeInTheDocument();
      expect(title()).toHaveFocus();
    });

    it.each(["Ctrl Z", "the button"])("puts the rule back in its place with %s", async (how) => {
      await loaded();
      const before = shownRules();
      await press(removeOf("https://mail.proton.me/inbox"));
      if (how === "Ctrl Z") await userEvent.keyboard("{Control>}z{/Control}");
      else await press(button(/^Deshacer/));
      expect(invoke).toHaveBeenCalledWith("rules_restore", { removed: { at: 1, rule: LINK } });
      expect(shownRules()).toEqual(before);
      expect(removeOf("https://mail.proton.me/inbox")).toHaveFocus();
    });

    it("hands back what it was given untouched", async () => {
      const removed = { at: 7, rule: { opaque: ["as", "on", "disk"] } };
      answers([SITE], { rules_remove: () => Promise.resolve({ rules: [], removed }) });
      await loaded();
      await press(removeOf("github.com"));
      await userEvent.keyboard("{Control>}z{/Control}");
      const [, sent] = calls("rules_restore")[0] as [string, { removed: unknown }];
      expect(sent.removed).toBe(removed);
    });

    it("says why a rule cannot come back", async () => {
      store([SITE, LINK], { rules_restore: () => Promise.reject("ruleExists") });
      await loaded();
      await press(removeOf("github.com"));
      await userEvent.keyboard("{Control>}z{/Control}");
      expect(
        await screen.findByRole("region", { name: /Ya hay una regla para eso/ }),
      ).toBeInTheDocument();
      expect(document.activeElement).not.toBe(document.body);
    });

    it("says nothing when there was nothing to remove", async () => {
      answers([SITE], { rules_remove: () => Promise.resolve({ rules: [], removed: null }) });
      await loaded();
      await press(removeOf("github.com"));
      expect(screen.queryByRole("region", { name: /eliminada/ })).toBeNull();
      expect(screen.queryByRole("button", { name: /^Deshacer/ })).toBeNull();
      expect(title()).toHaveFocus();
    });

    it("deletes one rule for a double click", async () => {
      store([SITE, LINK], { rules_remove: () => new Promise(() => {}) });
      await loaded();
      await userEvent.dblClick(removeOf("github.com"));
      expect(calls(REMOVE)).toHaveLength(1);
    });

    it("deletes one rule for Enter held down", async () => {
      await loaded();
      await press(removeOf("teams"), "{Enter>3/}");
      expect(calls(REMOVE)).toHaveLength(1);
      expect(shownRules()).toEqual([LINK.id, SITE.id]);
      expect(removeOf("https://mail.proton.me/inbox")).toHaveFocus();
    });

    it("updates the list drawn anew when the notice outlived the page", async () => {
      const { rerender } = mount();
      await screen.findByTitle("github.com");
      await press(removeOf("github.com"));
      rerender(<Page shown={false} />);
      rerender(<Page />);
      await screen.findByTitle("teams");
      expect(screen.queryByTitle("github.com")).toBeNull();
      await userEvent.keyboard("{Control>}z{/Control}");
      expect(await screen.findByTitle("github.com")).toBeInTheDocument();
      expect(removeOf("github.com")).toHaveFocus();
    });

    it("does not take the focus from an open form when undoing", async () => {
      await loaded();
      await press(removeOf("github.com"));
      await press(addButton());
      await tabTo(button("Cancelar"));
      await userEvent.keyboard("{Control>}z{/Control}");
      expect(await screen.findByTitle("github.com")).toBeInTheDocument();
      expect(button("Cancelar")).toHaveFocus();
    });
  });

  describe("the form and the focus", () => {
    const MOVED = { ...SITE, id: "site:example.org", covers: "example.org" };

    it("saves with Enter in the field, and goes back to «Agregar regla»", async () => {
      answers([LINK], { rules_add: () => Promise.resolve([LINK, SITE]) });
      await loaded("https://mail.proton.me/inbox");
      await press(addButton());
      expect(value()).toHaveFocus();
      await userEvent.keyboard("github.com{Enter}");
      expect(calls("rules_add")).toHaveLength(1);
      expect(screen.queryByRole("form")).toBeNull();
      expect(addButton()).toHaveFocus();
    });

    it("is cancelled by Escape, and goes back to «Agregar regla»", async () => {
      await loaded();
      await press(addButton());
      await userEvent.keyboard("{Escape}");
      expect(screen.queryByRole("form")).toBeNull();
      expect(addButton()).toHaveFocus();
    });

    it.each(["kind", "browser"])("leaves Escape to the open %s list", async (which) => {
      await loaded();
      await press(addButton());
      const opener = which === "kind" ? kindButton() : button("Abrir en");
      await press(opener);
      expect(screen.getByRole(which === "kind" ? "menu" : "listbox")).toBeInTheDocument();
      await userEvent.keyboard("{Escape}");
      expect(screen.queryByRole("menu")).toBeNull();
      expect(screen.queryByRole("listbox")).toBeNull();
      expect(screen.getByRole("form", { name: "Nueva regla" })).toBeInTheDocument();
      expect(opener).toHaveFocus();
    });

    it("leaves Escape to the open list of applications", async () => {
      await loaded();
      await press(addButton());
      await press(kindButton());
      await userEvent.keyboard("{End}{ArrowUp}{Enter}");
      const box = screen.getByRole("combobox", { name: APP_BOX });
      expect(box).toHaveFocus();
      expect(await screen.findByRole("listbox")).toBeInTheDocument();
      await userEvent.keyboard("{Escape}");
      expect(screen.queryByRole("listbox")).toBeNull();
      expect(screen.getByRole("form", { name: "Nueva regla" })).toBeInTheDocument();
      expect(box).toHaveFocus();
    });

    it("goes back to the pencil of the row when the edit is cancelled", async () => {
      await loaded();
      await press(editOf("github.com"));
      await userEvent.keyboard("{Escape}");
      expect(editOf("github.com")).toHaveFocus();
      await userEvent.keyboard("{Enter}");
      await press(button("Cancelar"));
      expect(editOf("github.com")).toHaveFocus();
    });

    it("goes to the pencil of the row after saving, even under another id", async () => {
      answers([SITE, LINK], { rules_edit: () => Promise.resolve([MOVED, LINK]) });
      await loaded();
      await press(editOf("github.com"));
      await userEvent.clear(value());
      await userEvent.keyboard("example.org{Enter}");
      expect(await screen.findByTitle("example.org")).toBeInTheDocument();
      expect(editOf("example.org")).toHaveFocus();
    });

    it("keeps the focus on «Guardar» while it saves, and sends it once", async () => {
      answers([SITE], { rules_add: () => new Promise(() => {}) });
      await loaded();
      await press(addButton());
      await userEvent.keyboard("a.test");
      await press(button("Guardar"));
      expect(button("Guardar")).toHaveAttribute("aria-disabled", "true");
      expect(button("Guardar")).toHaveFocus();
      await userEvent.keyboard("{Enter}");
      expect(calls("rules_add")).toHaveLength(1);
    });

    it("cannot be cancelled while it saves", async () => {
      answers([SITE], { rules_add: () => new Promise(() => {}) });
      await loaded();
      await press(addButton());
      await userEvent.keyboard("a.test{Enter}{Escape}");
      await press(button("Cancelar"));
      expect(screen.getByRole("form")).toBeInTheDocument();
      expect(button("Cancelar")).toHaveFocus();
    });

    it("lets no other form take its place while it saves, and says there why it was refused", async () => {
      let refuse = (_why: string) => {};
      const pending = new Promise((_, reject) => {
        refuse = reject;
      });
      answers([SITE, LINK], { rules_add: () => pending });
      await loaded();
      await press(addButton());
      await userEvent.keyboard("a.test{Enter}");
      await userEvent.click(editOf("github.com"));
      await userEvent.click(addButton());
      expect(screen.getByRole("form", { name: "Nueva regla" })).toBeInTheDocument();
      expect(value()).toHaveValue("a.test");
      refuse("ruleExists");
      expect(await screen.findByRole("alert")).toHaveTextContent("Ya hay una regla");
      await userEvent.click(editOf("github.com"));
      expect(screen.getByRole("form", { name: /github.com/ })).toBeInTheDocument();
    });

    it("opens another form once the last one is saved", async () => {
      await loaded();
      await press(addButton());
      await userEvent.keyboard("a.test{Enter}");
      await userEvent.click(editOf("github.com"));
      expect(screen.getByRole("form", { name: /github.com/ })).toBeInTheDocument();
    });

    it.each([
      ["«Agregar regla»", () => addButton()],
      ["the pencil", () => editOf("github.com")],
    ])(
      "stays closed when Enter is held on «Cancelar» and goes back to %s",
      async (_from, opener) => {
        await loaded();
        await press(opener());
        await press(button("Cancelar"), "{Enter>3/}");
        expect(screen.queryByRole("form")).toBeNull();
        expect(opener()).toHaveFocus();
      },
    );

    it("stays closed when Enter is held in the field to save", async () => {
      await loaded();
      await press(addButton());
      await userEvent.keyboard("a.test{Enter}");
      await waitFor(() => expect(addButton()).toHaveFocus());
      // The browser presses the button for a repeat that nobody stopped.
      expect(fireEvent.keyDown(addButton(), { key: "Enter", repeat: true })).toBe(false);
      expect(screen.queryByRole("form")).toBeNull();
      expect(calls("rules_add")).toHaveLength(1);
    });

    it("opens for Enter held down, and does not send itself", async () => {
      await loaded();
      await press(addButton(), "{Enter>3/}");
      expect(screen.getByRole("form")).toBeInTheDocument();
      expect(calls("rules_add")).toHaveLength(0);
      await userEvent.keyboard("{Escape}");
      await press(editOf("github.com"), "{Enter>3/}");
      expect(screen.getByRole("form")).toBeInTheDocument();
      expect(calls("rules_edit")).toHaveLength(0);
    });

    it("stays on its row when the picker saved another rule meanwhile", async () => {
      answers([SITE, LINK], { rules_edit: () => Promise.resolve([FROM_TEAMS, SITE, LINK]) });
      await loaded();
      await press(editOf("github.com"));
      await userEvent.keyboard("{Enter}");
      expect(await screen.findByTitle("teams")).toBeInTheDocument();
      expect(editOf("github.com")).toHaveFocus();
    });
  });

  describe("editing a rule in its place", () => {
    async function edit(of: string) {
      await loaded(of);
      await userEvent.click(editOf(of));
      return await screen.findByRole("form", { name: `Editar la regla de ${of}` });
    }

    it("opens the form with what the rule says", async () => {
      const form = await edit("github.com");
      expect(kindButton()).toHaveAccessibleName("Cuándo: Todo el sitio");
      expect(within(form).getByRole("textbox", { name: "google.com" })).toHaveValue("github.com");
      expect(within(form).getByRole("button", { name: "Abrir en" })).toHaveTextContent(
        "Chrome · Tu Chrome",
      );
    });

    it("keeps the rule being edited on screen whatever is searched", async () => {
      await edit("github.com");
      await userEvent.type(search(), "proton");
      expect(screen.getByRole("form", { name: /Editar la regla/ })).toBeInTheDocument();
    });

    it("starts an app rule on the app kind, with the app typed", async () => {
      const form = await edit("teams");
      expect(kindButton()).toHaveAccessibleName("Cuándo: Los enlaces de una aplicación");
      expect(within(form).getByRole("combobox", { name: APP_BOX })).toHaveValue("teams");
    });

    it("sends the new rule with the id of the one it rewrites", async () => {
      const form = await edit("github.com");
      const box = within(form).getByRole("textbox", { name: "google.com" });
      await userEvent.clear(box);
      await userEvent.type(box, "example.org");
      await pickKind("Este subdominio");
      await userEvent.click(within(form).getByRole("button", { name: "Abrir en" }));
      await userEvent.click(within(form).getByRole("option", { name: /Firefox/ }));
      await userEvent.click(within(form).getByRole("checkbox", { name: "En ventana privada" }));
      await userEvent.click(within(form).getByRole("button", { name: "Guardar" }));

      expect(invoke).toHaveBeenCalledWith("rules_edit", {
        id: "site:github.com",
        kind: "host",
        value: "example.org",
        browserId: "firefox",
        profileId: null,
        private: true,
      });
      expect(screen.queryByRole("form", { name: /Editar la regla/ })).toBeNull();
    });

    it("closes with the list the command answered", async () => {
      answers([SITE], {
        rules_edit: () => Promise.resolve([{ ...SITE, covers: "example.org" }]),
      });
      await edit("github.com");
      await userEvent.click(button("Guardar"));
      expect(await screen.findByTitle("example.org")).toBeInTheDocument();
    });

    /// What was typed stays, with the reason under it, so it can be mended instead of retyped.
    it("keeps the form open and the refusal under it", async () => {
      answers([SITE, LINK], { rules_edit: () => Promise.reject("ruleExists") });
      const form = await edit("github.com");
      const box = within(form).getByRole("textbox", { name: "google.com" });
      await userEvent.clear(box);
      await userEvent.type(box, "gitlab.com");
      await userEvent.click(within(form).getByRole("button", { name: "Guardar" }));

      expect(await within(form).findByRole("alert")).toHaveTextContent(/Ya hay una regla/);
      expect(box).toHaveValue("gitlab.com");
    });

    it("leaves the rule alone when the edit is cancelled", async () => {
      const form = await edit("github.com");
      await userEvent.click(within(form).getByRole("button", { name: "Cancelar" }));
      expect(screen.queryByRole("form")).toBeNull();
      expect(calls("rules_edit")).toHaveLength(0);
      expect(screen.getByTitle("github.com")).toBeInTheDocument();
    });

    it("greys the private box once the new browser has no private window", async () => {
      const form = await edit("https://mail.proton.me/inbox");
      const box = within(form).getByRole("checkbox", { name: "En ventana privada" });
      expect(box).toBeChecked();
      await userEvent.click(within(form).getByRole("button", { name: "Abrir en" }));
      await userEvent.click(within(form).getByRole("option", { name: /Plain/ }));
      expect(box).toBeDisabled();
      expect(box).not.toBeChecked();
    });
  });

  describe("testing a link", () => {
    const HOST = { ...GONE, id: "host:github.com", covers: "github.com", kind: "host" as const };
    const WON = {
      winner: SITE,
      why: "narrower",
      also: [HOST],
      site: "github.com",
      file_type: null,
    };
    const NONE = { winner: null, why: null, also: [], site: "example.org", file_type: null };

    async function test(link: string, list: unknown[] = [SITE], probe: unknown = WON) {
      answers(list, { rules_probe: () => Promise.resolve(probe) });
      mount();
      await userEvent.type(await screen.findByRole("searchbox"), link);
      await vi.waitFor(() => expect(probed().textContent).not.toBe(""));
    }

    it("says where the link would open and why that rule answers", async () => {
      await test("https://github.com/rgment-dev", [SITE, LINK], { ...WON, why: "alone", also: [] });
      expect(calls("rules_probe")).toEqual([
        ["rules_probe", { url: "https://github.com/rgment-dev", fromApp: null }],
      ]);
      expect(probed()).toHaveTextContent("Se abriría en");
      expect(probed()).toHaveTextContent("Chrome · Tu Chrome");
      expect(probed()).toHaveTextContent("«Sitio · github.com»");
    });

    it("lifts the winner in the list and tags the others as also matching", async () => {
      await test("github.com/x", [HOST, SITE, LINK]);
      const winner = document.querySelector(`li[data-row="${SITE.id}"]`) as HTMLElement;
      const other = document.querySelector(`li[data-row="${HOST.id}"]`) as HTMLElement;
      expect(within(winner).getByText("Gana")).toBeInTheDocument();
      expect(winner).toHaveClass("bg-brand-soft");
      expect(within(other).getByText("También coincide")).toBeInTheDocument();
      expect(screen.getAllByText("Gana")).toHaveLength(1);
      expect(shownRules()).toEqual([HOST.id, SITE.id]);
    });

    /// Hold "github.com" in their text, and the probe does not answer with them.
    const NAMES = rule("contains:github.com", { kind: "contains", covers: "github.com/x?a#b" });

    it.each(["github.com/x?", "github.com/x?a#", "https://git.test/x"])(
      "shows for %s the rules the probe answers with, and the ones that hold it",
      async (link) => {
        await test(link, [NAMES, SITE, LINK]);
        const holding = link.startsWith("github") ? [NAMES.id] : [];
        expect(shownRules()).toEqual([...holding, SITE.id]);
      },
    );

    it("shows for a bare domain those, and the ones that name it, with no verdict", async () => {
      await test("github.com", [NAMES, SITE, LINK], { ...WON, why: "alone", also: [] });
      expect(shownRules()).toEqual([NAMES.id, SITE.id]);
      expect(within(rowOf("Contiene · github.com/x?a#b")).queryByText("Gana")).toBeNull();
      expect(screen.queryByText("También coincide")).toBeNull();
      expect(screen.getAllByText("Gana")).toHaveLength(1);
    });

    it("keeps the rule being edited on screen under a link it does not match", async () => {
      answers([SITE, LINK], { rules_probe: () => Promise.resolve(NONE) });
      await loaded();
      await userEvent.click(editOf("github.com"));
      await userEvent.type(search(), "example.org/a");
      await vi.waitFor(() => expect(probed()).toHaveTextContent("Ninguna regla coincide"));
      expect(shownRules()).toEqual([SITE.id]);
      expect(screen.getByRole("form", { name: /Editar la regla/ })).toBeInTheDocument();
    });

    it("sends the application the link is said to come from", async () => {
      await test("github.com", [SITE, FROM_TEAMS]);
      await userEvent.selectOptions(
        screen.getByRole("combobox", { name: "Aplicación de origen" }),
        "teams",
      );
      await vi.waitFor(() =>
        expect(invoke).toHaveBeenLastCalledWith("rules_probe", {
          url: "github.com",
          fromApp: "teams",
        }),
      );
    });

    it("stops asking about an app once its last rule is gone", async () => {
      store([SITE, FROM_TEAMS], { rules_probe: () => Promise.resolve(NONE) });
      await loaded();
      await userEvent.type(search(), "example.org");
      await userEvent.selectOptions(screen.getByRole("combobox"), "teams");
      await userEvent.clear(search());
      await userEvent.click(removeOf("teams"));
      await userEvent.type(search(), "example.org");
      await vi.waitFor(() =>
        expect(invoke).toHaveBeenLastCalledWith("rules_probe", {
          url: "example.org",
          fromApp: null,
        }),
      );
      expect(screen.queryByRole("combobox")).toBeNull();
    });

    it("offers no application to choose when no rule names one", async () => {
      await test("github.com");
      expect(screen.queryByRole("combobox")).toBeNull();
    });

    it("offers to create a rule for the site, and goes to the search once saved", async () => {
      const added = { ...SITE, id: "site:example.org", covers: "example.org" };
      answers([SITE], {
        rules_probe: () => Promise.resolve(NONE),
        rules_add: () => Promise.resolve([SITE, added]),
      });
      await loaded();
      await userEvent.type(search(), "https://docs.example.org/a");
      const create = await screen.findByRole("button", {
        name: "Crear una regla para example.org",
      });
      await press(create);
      expect(kindButton()).toHaveAccessibleName("Cuándo: Todo el sitio");
      expect(value()).toHaveValue("example.org");
      await userEvent.keyboard("{Enter}");
      expect(screen.queryByRole("form")).toBeNull();
      expect(search()).toHaveFocus();
      expect(search()).toHaveValue("https://docs.example.org/a");
    });

    it("goes back to the offer when the new rule is cancelled", async () => {
      answers([SITE], { rules_probe: () => Promise.resolve(NONE) });
      await loaded();
      await userEvent.type(search(), "example.org");
      const offer = "Crear una regla para example.org";
      await press(await screen.findByRole("button", { name: offer }));
      await userEvent.keyboard("{Escape}");
      expect(button(offer)).toHaveFocus();
    });

    it("offers a rule for the type of a document", async () => {
      await test("/home/a/b.pdf", [SITE], { ...NONE, site: "", file_type: "pdf" });
      await userEvent.click(button("Crear una regla para .pdf"));
      expect(kindButton()).toHaveAccessibleName("Cuándo: Un tipo de archivo");
      expect(screen.getByRole("textbox", { name: "pdf, html, svg…" })).toHaveValue("pdf");
    });

    it("says why a link is refused, and clears the lifted rule", async () => {
      let refuse = false;
      answers([SITE], {
        rules_probe: () => (refuse ? Promise.reject("ruleValueNotUrl") : Promise.resolve(WON)),
      });
      await loaded();
      await userEvent.type(search(), "github.com");
      expect(await screen.findByText("Gana")).toBeInTheDocument();

      refuse = true;
      await userEvent.type(search(), "/nope");
      expect(await screen.findByText(/Eso no es una dirección completa/)).toBeInTheDocument();
      expect(screen.queryByText("Se abriría en")).toBeNull();
      expect(screen.queryByText("Gana")).toBeNull();
    });

    it("takes the answer and the lifted rule away with the search", async () => {
      await test("github.com");
      expect(screen.getByText("Gana")).toBeInTheDocument();
      await userEvent.keyboard("{Escape}");
      expect(probed()).toBeNull();
      expect(screen.queryByText("Gana")).toBeNull();
    });
  });
});
