import { act, cleanup, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useState } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { SystemState } from "../system";
import Defaults from "./Defaults";
import Live from "./Live";
import Toasts from "./Toasts";

const invoke = vi.fn();
vi.mock("@tauri-apps/api/core", () => ({ invoke: (...a: unknown[]) => invoke(...a) }));

const PREFS = {
  prefs: {
    schema_version: 1,
    theme: "system",
    locale: "system",
    edge_warning_dismissed: false,
  },
  shortcut_held: "Alt+Shift+L",
  language: "es",
};

const HELD = { held: true, owner: null, optional: false };
const BASE: SystemState = {
  registered: true,
  is_default: true,
  associations: [
    { scheme: "http", ...HELD },
    { scheme: "https", ...HELD },
  ],
  starts_with_system: true,
  startup_is_ours: true,
  health: "fine",
  registered_path: null,
  edge_installed: false,
};

const CHROME = { name: "Chrome", icon: "data:image/png;base64,AAAA" };
const MISSING: SystemState = {
  ...BASE,
  is_default: false,
  associations: [
    { scheme: "http", held: true, owner: null, optional: false },
    { scheme: "https", held: false, owner: CHROME, optional: false },
    { scheme: ".htm", held: false, owner: { name: "Edge", icon: null }, optional: false },
    { scheme: ".pdf", held: false, owner: { name: "Acrobat", icon: null }, optional: true },
  ],
};

const SYSTEMS = { windows: "", mac: "MacIntel", linux: "Linux x86_64" } as const;
function on(system: keyof typeof SYSTEMS) {
  Object.defineProperty(navigator, "platform", { value: SYSTEMS[system], configurable: true });
}

function answers(overrides: Record<string, () => Promise<unknown>> = {}) {
  invoke.mockImplementation((cmd: string) => {
    if (cmd in overrides) return overrides[cmd]();
    if (cmd === "prefs_get" || cmd === "prefs_set") return Promise.resolve(PREFS);
    if (cmd === "system_legacy") return Promise.resolve(null);
    if (cmd === "apps_list") return Promise.resolve([]);
    return Promise.resolve(BASE);
  });
}

function Shown({ children }: { children: React.ReactNode }) {
  return (
    <Live>
      <Toasts>
        <main>{children}</main>
      </Toasts>
    </Live>
  );
}

function view(state: SystemState | null = BASE) {
  const onState = vi.fn();
  const change = vi.fn();
  const run = vi.fn();
  render(
    <Shown>
      <Defaults state={state} onState={onState} change={change} run={run} />
    </Shown>,
  );
  return { onState, change, run };
}

/// The window around the page: what an action answers becomes the state the page is given.
function Window({ from }: { from: SystemState }) {
  const [state, setState] = useState(from);
  const take = (command: string, args?: Record<string, unknown>) => {
    void invoke(command, args).then((next: SystemState | null) => {
      if (next) setState(next);
    });
  };
  return (
    <Defaults
      state={state}
      onState={setState}
      change={(command, enabled) => take(command, { enabled })}
      run={take}
    />
  );
}

function live(from: SystemState) {
  render(
    <Shown>
      <Window from={from} />
    </Shown>,
  );
}

function deferred<T>() {
  let give: (value: T) => void = () => {};
  const promise = new Promise<T>((resolve) => {
    give = resolve;
  });
  return { promise, give };
}

const button = (name: string) => screen.getByRole("button", { name });
const title = () => screen.getByRole("heading", { name: "Predeterminadas" });
const calls = (command: string) => invoke.mock.calls.filter(([cmd]) => cmd === command).length;

async function tabTo(target: HTMLElement) {
  for (let pressed = 0; pressed < 40 && document.activeElement !== target; pressed++) {
    await userEvent.tab();
  }
  expect(target).toHaveFocus();
}

async function press(target: HTMLElement) {
  await tabTo(target);
  await userEvent.keyboard("{Enter}");
}

const opener = (group: string) => button(`Ver cada tipo de ${group}`);

async function open(group: string): Promise<HTMLElement> {
  const toggle = opener(group);
  await userEvent.click(toggle);
  const panel = document.getElementById(toggle.getAttribute("aria-controls") ?? "");
  if (!panel) throw new Error(`no panel for ${group}`);
  return panel;
}

const groupRow = (group: string) => opener(group).parentElement as HTMLElement;

function rowOf(scheme: string): HTMLElement {
  const row = screen
    .getAllByText(scheme)
    .map((one) => one.closest("li"))
    .find((one) => one !== null);
  if (!row) throw new Error(`no row for ${scheme}`);
  return row;
}

beforeEach(() => {
  invoke.mockReset();
  answers();
  on("windows");
});
afterEach(() => {
  cleanup();
  on("windows");
});

describe("health notices", () => {
  it("names the binary the registration really points at", () => {
    const { run } = view({
      ...BASE,
      health: "wrong_binary",
      registered_path: String.raw`"C:\Program Files\LinkUnbound\linkunbound-settings.exe" "%1"`,
    });
    expect(screen.getByText(/no sabe abrir un enlace/)).toBeInTheDocument();
    expect(screen.getByText(/Windows ejecutaría/).textContent).toContain(
      "linkunbound-settings.exe",
    );
    expect(run).not.toHaveBeenCalled();
  });

  it("does not hide a registration left behind by a build tree", () => {
    view({
      ...BASE,
      health: "build_tree",
      registered_path: String.raw`"D:\Code\LinkUnbound\target\debug\linkunbound-shell.exe" "%1"`,
    });
    expect(screen.getByText(/Windows ejecutaría/).textContent).toContain(String.raw`target\debug`);
  });

  it("wraps the registered path at its separators, not inside a name", () => {
    view({
      ...BASE,
      health: "stale",
      registered_path: String.raw`C:\Users\Mario\AppData\Local\Programs\LinkUnbound\linkunbound-shell.exe`,
    });
    const shown = screen.getByText(/Windows ejecutaría/);
    expect(shown.textContent).toBe(
      String.raw`Windows ejecutaría: C:\Users\Mario\AppData\Local\Programs\LinkUnbound\linkunbound-shell.exe`,
    );
    const pieces = Array.from(shown.querySelectorAll("span")).map((span) => span.textContent ?? "");
    expect(pieces.at(-1)).toBe("linkunbound-shell.exe");
    expect(pieces.every((piece) => !/[\\/]/.test(piece.slice(0, -1)))).toBe(true);
    expect(shown.querySelectorAll("wbr")).toHaveLength(pieces.length - 1);
  });

  it("names no path when the registration names none", () => {
    view({ ...BASE, health: "stale", registered_path: null });
    expect(screen.getByText(/apunta a otra copia/)).toBeInTheDocument();
    expect(screen.queryByText(/ejecutaría/)).toBeNull();
  });

  it("warns and offers to repair a registration pointing somewhere else", async () => {
    const { run } = view({ ...BASE, health: "stale", registered_path: String.raw`C:\Other\x.exe` });
    expect(screen.getByText(/no está recibiendo los enlaces/)).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "Reparar" }));
    expect(run).toHaveBeenCalledWith("system_repair", undefined, expect.any(Function));
  });

  it("lets a build tree register itself on purpose, and says what that costs", async () => {
    const { run } = view({ ...BASE, health: "build_tree" });
    expect(screen.getByText(/recién compilada/)).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Reparar" })).toBeNull();
    expect(screen.getByText(/si mueves o limpias la carpeta/)).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "Registrar esta copia igualmente" }));
    expect(run).toHaveBeenCalledWith("system_register_anyway", undefined, expect.any(Function));
  });

  it("offers a build tree no registration on a Mac", () => {
    on("mac");
    view({ ...BASE, health: "build_tree" });
    expect(screen.getByText(/fuera de un paquete/)).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Registrar esta copia igualmente" })).toBeNull();
  });

  it("sends a copy without its resident to the download, not to a repair", async () => {
    const { run } = view({ ...BASE, health: "no_resident" });
    expect(screen.getByText(/Falta el programa/)).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Reparar" })).toBeNull();
    await userEvent.click(screen.getByRole("button", { name: "Descargar de nuevo" }));
    expect(run).toHaveBeenCalledWith(
      "system_open_elsewhere",
      { url: "https://www.tabear.app/es/#download" },
      expect.any(Function),
    );
  });

  it("says under the remedy why it was refused", async () => {
    const { run } = view({ ...BASE, health: "stale" });
    const repair = screen.getByRole("button", { name: "Reparar" });
    await userEvent.click(repair);
    act(() => run.mock.lastCall?.[2]("the registry is busy"));
    const alert = screen.getByRole("alert");
    expect(alert).toHaveTextContent("the registry is busy");
    expect(repair.compareDocumentPosition(alert)).toBe(Node.DOCUMENT_POSITION_FOLLOWING);
    expect(repair).toHaveFocus();
  });

  it("warns a copy running from the disk image, and offers no repair", () => {
    view({ ...BASE, health: "mounted" });
    expect(screen.getByText(/imagen de disco/)).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Reparar" })).toBeNull();
  });

  it("leaves the choice and the steps out while the registration is broken", () => {
    view({ ...MISSING, health: "stale" });
    expect(screen.getByRole("button", { name: "Reparar" })).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Abrir Configuración de Windows" })).toBeNull();
    expect(screen.queryByText(/haz clic en «Establecer predeterminado»/)).toBeNull();
    expect(screen.queryByRole("button", { name: "Ver la guía paso a paso" })).toBeNull();
  });

  it.each([
    ["stale", "Reparar", "system_repair"],
    ["no_resident", "Descargar de nuevo", "system_open_elsewhere"],
    ["build_tree", "Registrar esta copia igualmente", "system_register_anyway"],
  ] as const)("keeps focus on the page once the %s notice is gone", async (health, name, cmd) => {
    answers({ [cmd]: () => Promise.resolve(BASE) });
    live({ ...BASE, health });
    await press(button(name));
    await waitFor(() => expect(screen.queryByRole("button", { name })).toBeNull());
    expect(title()).toHaveFocus();
  });

  it("says nothing about the handler when it is healthy", () => {
    view(BASE);
    expect(screen.queryByText(/no está recibiendo los enlaces/)).toBeNull();
  });
});

describe("status", () => {
  it("says the links arrive here, and checks again on request", async () => {
    const { onState } = view(BASE);
    const status = screen.getByText("TaBear recibe todos tus enlaces").closest('[role="status"]');
    expect(status).not.toBeNull();
    expect(screen.getByText(/pasan por el selector/)).toBeInTheDocument();
    await press(button("Comprobar ahora"));
    expect(invoke).toHaveBeenCalledWith("system_state");
    // An answer that changes nothing still says the check ran.
    const toast = await screen.findByRole("region", { name: "Todo en orden" });
    expect(toast).toHaveTextContent("TaBear sigue recibiendo todos los tipos.");
    expect(onState).toHaveBeenCalledWith(BASE);
    expect(button("Comprobar ahora")).toHaveFocus();
    expect(screen.queryByRole("button", { name: "Abrir Configuración de Windows" })).toBeNull();
  });

  it("holds the check button, and its focus, while the answer is on its way", async () => {
    const answer = deferred<SystemState>();
    answers({ system_state: () => answer.promise });
    view(BASE);
    const check = button("Comprobar ahora");
    await press(check);
    expect(check).toHaveAttribute("aria-disabled", "true");
    expect(check).toHaveFocus();
    await userEvent.keyboard("{Enter}");
    expect(calls("system_state")).toBe(1);
    await act(async () => answer.give(BASE));
    expect(check).toHaveAttribute("aria-disabled", "false");
    expect(check).toHaveFocus();
  });

  it("says nothing is in order when the check finds a type gone", async () => {
    answers({ system_state: () => Promise.resolve(MISSING) });
    live(BASE);
    await press(button("Comprobar ahora"));
    expect(await screen.findByText("TaBear recibe 1 de 3 tipos")).toBeInTheDocument();
    expect(screen.queryByRole("region", { name: "Todo en orden" })).toBeNull();
    expect(button("Abrir Configuración de Windows")).toHaveFocus();
  });

  it("says why the check failed, and lets it be tried again", async () => {
    answers({ system_state: () => Promise.reject("the registry is busy") });
    const { onState } = view(BASE);
    await press(button("Comprobar ahora"));
    expect(await screen.findByRole("alert")).toHaveTextContent("the registry is busy");
    expect(onState).not.toHaveBeenCalled();
    expect(screen.queryByRole("region", { name: "Todo en orden" })).toBeNull();
    expect(button("Comprobar ahora")).toHaveAttribute("aria-disabled", "false");
    expect(button("Comprobar ahora")).toHaveFocus();
    answers();
    await userEvent.keyboard("{Enter}");
    await waitFor(() => expect(screen.queryByRole("alert")).toBeNull());
  });

  it("counts what it holds against what a browser is asked to carry, optional ones apart", () => {
    view(MISSING);
    expect(screen.getByText("TaBear recibe 1 de 3 tipos")).toBeInTheDocument();
    expect(screen.getByText(/Faltan 2: otra aplicación los abre/)).toBeInTheDocument();
  });

  it("uses the singular when one is missing", () => {
    view({
      ...BASE,
      associations: [
        { scheme: "http", ...HELD },
        { scheme: "https", held: false, owner: CHROME, optional: false },
      ],
    });
    expect(screen.getByText("TaBear recibe 1 de 2 tipos")).toBeInTheDocument();
    expect(screen.getByText(/Falta 1: otra aplicación lo abre/)).toBeInTheDocument();
  });

  it("leaves the optional associations out of both numbers", () => {
    view({
      ...BASE,
      associations: [
        { scheme: "http", ...HELD },
        { scheme: "https", held: false, owner: null, optional: false },
        { scheme: ".pdf", held: true, owner: null, optional: true },
        { scheme: ".svg", held: true, owner: null, optional: true },
        { scheme: ".xml", held: false, owner: null, optional: true },
        { scheme: ".webp", held: false, owner: null, optional: true },
      ],
    });
    expect(screen.getByText("TaBear recibe 1 de 2 tipos")).toBeInTheDocument();
  });

  it("counts everything held once only optional types are missing", () => {
    view({
      ...BASE,
      associations: [
        { scheme: "http", ...HELD },
        { scheme: ".pdf", held: false, owner: null, optional: true },
      ],
    });
    expect(screen.getByText("TaBear recibe todos tus enlaces")).toBeInTheDocument();
  });

  it("falls back to is_default when the system reports no association", async () => {
    const { run } = view({ ...BASE, is_default: false, associations: [] });
    expect(screen.getByText("TaBear todavía no recibe tus enlaces")).toBeInTheDocument();
    expect(screen.getByText(/Mientras no lo elijas en Windows/)).toBeInTheDocument();
    expect(screen.queryByText(/de 0 tipos/)).toBeNull();
    expect(screen.queryByText("Qué abre cada tipo hoy")).toBeNull();
    await userEvent.click(screen.getByRole("button", { name: "Abrir Configuración de Windows" }));
    expect(invoke).toHaveBeenCalledWith("system_open_default_apps");
    expect(run).not.toHaveBeenCalled();
  });

  it("falls back to is_default being true without any association", () => {
    view({ ...BASE, is_default: true, associations: [] });
    expect(screen.getByText("TaBear recibe todos tus enlaces")).toBeInTheDocument();
  });

  it("says nothing about the links while the backend has not answered", () => {
    view(null);
    expect(screen.queryByRole("status", { name: /TaBear/ })).toBeNull();
    expect(screen.queryByText(/TaBear recibe/)).toBeNull();
    expect(screen.queryByText(/todavía no recibe/)).toBeNull();
    expect(screen.queryByText(/no está recibiendo/)).toBeNull();
  });
});

describe("how to choose", () => {
  it.each([
    ["windows", "En Windows, haz clic en «Establecer predeterminado». Al volver,"],
    ["mac", "macOS te lo pregunta una vez: elige «Usar TaBear»."],
    ["linux", "Se fija al instante, sin diálogos."],
  ] as const)("says it in one sentence beside the guide on %s", async (system, sentence) => {
    on(system);
    view(MISSING);
    expect(screen.getByText((said) => said.startsWith(sentence))).toBeInTheDocument();
    await press(button("Ver la guía paso a paso"));
    expect(invoke).toHaveBeenCalledWith("welcome_show");
  });

  it("is left out once everything is held", () => {
    view(BASE);
    expect(screen.queryByText(/haz clic en «Establecer predeterminado»/)).toBeNull();
    expect(screen.queryByRole("button", { name: "Ver la guía paso a paso" })).toBeNull();
  });

  it.each([
    ["links", "Los enlaces los abre Chrome sin preguntarte.", ["http", "https"]],
    ["pages", "Las páginas web guardadas las abre Chrome sin preguntarte.", [".htm", ".html"]],
  ] as const)("names the one app that opens the missing %s", (_group, sentence, missing) => {
    view({
      ...BASE,
      associations: ["http", "https", ".htm", ".html"].map((scheme) =>
        (missing as readonly string[]).includes(scheme)
          ? { scheme, held: false, owner: CHROME, optional: false }
          : { scheme, ...HELD },
      ),
    });
    expect(screen.getByText(sentence)).toBeInTheDocument();
    expect(screen.queryByText(/^Faltan/)).toBeNull();
  });

  it("counts instead of naming when two groups are missing, even to the same app", () => {
    view({
      ...BASE,
      associations: [
        { scheme: "http", held: false, owner: CHROME, optional: false },
        { scheme: ".htm", held: false, owner: CHROME, optional: false },
      ],
    });
    expect(screen.getByText(/Faltan 2: otra aplicación los abre/)).toBeInTheDocument();
    expect(screen.queryByText(/abre Chrome sin preguntarte/)).toBeNull();
  });
});

describe("groups", () => {
  const groups = ["Enlaces", "Páginas web guardadas", "Opcionales"];

  it("start closed, one for links, saved pages and optional types", () => {
    view(MISSING);
    for (const group of groups) {
      expect(opener(group)).toHaveAttribute("aria-expanded", "false");
      expect(opener(group)).not.toHaveAttribute("aria-controls");
    }
    expect(screen.queryByRole("list")).toBeNull();
    expect(within(groupRow("Enlaces")).getByText("https")).toBeInTheDocument();
    expect(within(groupRow("Páginas web guardadas")).getByText(".htm")).toBeInTheDocument();
    expect(within(groupRow("Opcionales")).getByText(".pdf")).toBeInTheDocument();
  });

  it("leave out a group with no type", () => {
    view(BASE);
    expect(opener("Enlaces")).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Ver cada tipo de Opcionales" })).toBeNull();
  });

  it("open and close from the keyboard, keeping the focus", async () => {
    view(MISSING);
    const links = opener("Enlaces");
    await press(links);
    expect(links).toHaveAttribute("aria-expanded", "true");
    expect(document.getElementById(links.getAttribute("aria-controls") ?? "")).not.toBeNull();
    expect(screen.getByRole("list")).toBeInTheDocument();
    expect(links).toHaveFocus();
    await userEvent.keyboard(" ");
    expect(links).toHaveAttribute("aria-expanded", "false");
    expect(screen.queryByRole("list")).toBeNull();
    expect(links).toHaveFocus();
  });

  it("say it depends on the type when owners are mixed, and name a single one", () => {
    view(MISSING);
    expect(within(groupRow("Enlaces")).getByText("Depende del tipo")).toBeInTheDocument();
    expect(within(groupRow("Páginas web guardadas")).getByText("Lo abre Edge")).toBeInTheDocument();
    expect(within(groupRow("Opcionales")).getByText("Lo abre Acrobat")).toBeInTheDocument();
  });

  it("name the one owner of every type of the group, with its icon", () => {
    view({
      ...BASE,
      associations: ["http", "https"].map((scheme) => ({
        scheme,
        held: false,
        owner: CHROME,
        optional: false,
      })),
    });
    const links = groupRow("Enlaces");
    expect(within(links).getByText("Lo abre Chrome")).toBeInTheDocument();
    expect(links.querySelector("img")?.getAttribute("src")).toBe(CHROME.icon);
  });

  it("say TaBear asks, or that nothing opens them", () => {
    view({
      ...BASE,
      associations: [
        { scheme: "http", ...HELD },
        { scheme: ".htm", held: false, owner: null, optional: false },
      ],
    });
    expect(within(groupRow("Enlaces")).getByText("TaBear te pregunta")).toBeInTheDocument();
    expect(
      within(groupRow("Páginas web guardadas")).getByText("Ninguna app lo abre por ahora"),
    ).toBeInTheDocument();
  });
});

describe("rows", () => {
  it("shows what opens each type: owner name and icon, kind word", async () => {
    view(MISSING);
    await open("Enlaces");
    await open("Páginas web guardadas");
    await open("Opcionales");
    const https = rowOf("https");
    // The group's title says it once, so a link's row carries no kind word.
    expect(within(https).queryByText("Enlaces")).toBeNull();
    expect(within(https).getByText("Lo abre Chrome")).toBeInTheDocument();
    expect(https.querySelector("img")?.getAttribute("src")).toBe(CHROME.icon);

    expect(within(rowOf(".htm")).getByText("Archivo web")).toBeInTheDocument();
    expect(within(rowOf(".htm")).getByText("Lo abre Edge")).toBeInTheDocument();
    expect(within(rowOf(".pdf")).getByText("Documento")).toBeInTheDocument();
  });

  it("marks a held type as asked by TaBear, with a tag and no action", async () => {
    view(MISSING);
    await open("Enlaces");
    const http = rowOf("http");
    expect(within(http).getByText("TaBear te pregunta")).toBeInTheDocument();
    expect(within(groupRow("Enlaces")).getByText("http")).toBeInTheDocument();
    expect(within(http).queryByRole("button")).toBeNull();
    expect(http.querySelector("img")).not.toBeNull();
  });

  it.each(["windows", "mac", "linux"] as const)(
    "only inform, with no button of their own, on %s",
    async (system) => {
      on(system);
      view(MISSING);
      for (const group of ["Enlaces", "Páginas web guardadas", "Opcionales"]) {
        const panel = await open(group);
        expect(within(panel).queryByRole("button")).toBeNull();
      }
      expect(screen.queryByRole("button", { name: /^(Cambiar en Windows|Fijar ·)/ })).toBeNull();
    },
  );

  it("says that no app opens a type nobody owns and TaBear does not hold", async () => {
    view({
      ...BASE,
      associations: [{ scheme: ".shtml", held: false, owner: null, optional: true }],
    });
    await open("Opcionales");
    expect(within(rowOf(".shtml")).getByText("Ninguna app lo abre por ahora")).toBeInTheDocument();
  });

  it.each([".webp", ".avif"])("calls %s an image under its name", async (scheme) => {
    view({
      ...BASE,
      associations: [{ scheme, held: false, owner: null, optional: false }],
    });
    await open("Páginas web guardadas");
    expect(within(rowOf(scheme)).getByText("Imagen")).toBeInTheDocument();
  });

  it("mentions the mail left out", () => {
    view(MISSING);
    expect(screen.getByText(/El correo \(mailto\) queda fuera/)).toBeInTheDocument();
  });
});

describe("choosing", () => {
  it("opens the Windows panel when another browser holds the links", async () => {
    const { onState } = view(MISSING);
    await userEvent.click(screen.getByRole("button", { name: "Abrir Configuración de Windows" }));
    await waitFor(() => expect(invoke).toHaveBeenCalledWith("system_open_default_apps"));
    expect(invoke).not.toHaveBeenCalledWith("system_set_registered", { enabled: true });
    await waitFor(() => expect(onState).toHaveBeenCalledWith(MISSING));
  });

  it("registers before opening the Windows panel when it is not listed", async () => {
    view({ ...MISSING, registered: false });
    await userEvent.click(screen.getByRole("button", { name: "Abrir Configuración de Windows" }));
    await waitFor(() => expect(invoke).toHaveBeenCalledWith("system_open_default_apps"));
    const calls = invoke.mock.calls.map((c) => c[0]);
    expect(invoke).toHaveBeenCalledWith("system_set_registered", { enabled: true });
    expect(calls.indexOf("system_set_registered")).toBeLessThan(
      calls.indexOf("system_open_default_apps"),
    );
  });

  it("says plainly why the panel could not open, in the alert", async () => {
    answers({ system_open_default_apps: () => Promise.reject("boom") });
    view(MISSING);
    await userEvent.click(screen.getByRole("button", { name: "Abrir Configuración de Windows" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("boom");
    expect(screen.queryByRole("button", { name: "Abrir Ajustes del Sistema" })).toBeNull();
  });

  it("clears the complaint the moment another try is made", async () => {
    let refuse = true;
    answers({
      system_open_default_apps: () => (refuse ? Promise.reject("boom") : Promise.resolve(null)),
    });
    view(MISSING);
    const go = screen.getByRole("button", { name: "Abrir Configuración de Windows" });
    await userEvent.click(go);
    await screen.findByRole("alert");
    refuse = false;
    await userEvent.click(go);
    await waitFor(() => expect(screen.queryByRole("alert")).toBeNull());
  });

  it("holds the button while asking Windows, then waits for the answer on the way back", async () => {
    const answer = deferred<null>();
    const back = deferred<SystemState>();
    answers({ system_open_default_apps: () => answer.promise, system_state: () => back.promise });
    const { onState } = view(MISSING);
    const go = button("Abrir Configuración de Windows");
    await press(go);
    expect(go).toHaveAttribute("aria-disabled", "true");
    expect(go).toHaveFocus();
    expect(screen.getByText("Esperando a Windows…")).toBeInTheDocument();
    await userEvent.keyboard("{Enter}");
    expect(calls("system_open_default_apps")).toBe(1);

    await act(async () => answer.give(null));
    expect(go).toHaveAttribute("aria-disabled", "false");
    expect(go).toHaveFocus();
    expect(screen.getByText("Esperando a Windows…")).toBeInTheDocument();
    expect(screen.getByText("Al volver a esta ventana se comprueba solo.")).toBeInTheDocument();

    act(() => {
      window.dispatchEvent(new Event("focus"));
    });
    expect(screen.getByText("Esperando a Windows…")).toBeInTheDocument();
    await act(async () => back.give(BASE));
    expect(onState).toHaveBeenLastCalledWith(BASE);
    expect(screen.queryByText("Esperando a Windows…")).toBeNull();
  });

  it.each([
    ["mac", "Usar TaBear para todo", "Esperando a macOS…"],
    ["linux", "Fijar todo ahora", "Esperando al sistema…"],
  ] as const)("waits only for the answer on %s", async (system, name, waiting) => {
    on(system);
    const answer = deferred<SystemState>();
    answers({ system_set_registered: () => answer.promise });
    live(MISSING);
    const go = button(name);
    await press(go);
    expect(go).toHaveAttribute("aria-disabled", "true");
    expect(screen.getByText(waiting)).toBeInTheDocument();
    await userEvent.keyboard("{Enter}");
    expect(calls("system_set_registered")).toBe(1);
    await act(async () => answer.give(BASE));
    expect(screen.queryByText(waiting)).toBeNull();
    expect(screen.getByText("TaBear recibe todos tus enlaces")).toBeInTheDocument();
    expect(button("Comprobar ahora")).toHaveFocus();
  });

  describe("on a Mac", () => {
    beforeEach(() => on("mac"));

    it("asks macOS for the default, which confirms with its own prompt", async () => {
      view(MISSING);
      expect(screen.getByText(/macOS tiene que enviarle los enlaces/)).toBeInTheDocument();
      await userEvent.click(screen.getByRole("button", { name: "Usar TaBear para todo" }));
      expect(invoke).toHaveBeenCalledWith("system_set_registered", { enabled: true });
      expect(invoke).not.toHaveBeenCalledWith("system_open_default_apps");
      expect(screen.queryByRole("button", { name: "Abrir Ajustes del Sistema" })).toBeNull();
    });

    it("says the prompt was declined in the reader's words, then offers the second way", async () => {
      answers({ system_set_registered: () => Promise.reject("defaultDeclined") });
      const { run } = view(MISSING);
      await userEvent.click(screen.getByRole("button", { name: "Usar TaBear para todo" }));
      expect(await screen.findByText(/Rechazaste el cambio/)).toBeInTheDocument();
      await userEvent.click(screen.getByRole("button", { name: "Abrir Ajustes del Sistema" }));
      expect(run).toHaveBeenCalledWith("system_open_default_apps");
    });

    it("offers nothing to press once the links already arrive here", () => {
      view(BASE);
      expect(screen.queryByRole("button", { name: "Usar TaBear para todo" })).toBeNull();
      expect(screen.queryByRole("button", { name: "Abrir Ajustes del Sistema" })).toBeNull();
    });
  });

  describe("on Linux", () => {
    beforeEach(() => on("linux"));

    it("writes the choice itself, without opening any panel", async () => {
      view(MISSING);
      await userEvent.click(screen.getByRole("button", { name: "Fijar todo ahora" }));
      expect(invoke).toHaveBeenCalledWith("system_set_registered", { enabled: true });
      expect(invoke).not.toHaveBeenCalledWith("system_open_default_apps");
    });

    it("opens the panel only when the desktop did not answer", async () => {
      answers({ system_set_registered: () => Promise.reject("defaultNoAnswer") });
      view(MISSING);
      await userEvent.click(screen.getByRole("button", { name: "Fijar todo ahora" }));
      await waitFor(() => expect(invoke).toHaveBeenCalledWith("system_open_default_apps"));
      expect(await screen.findByRole("alert")).toHaveTextContent(/no confirmó el cambio/);
      expect(screen.queryByRole("button", { name: "Abrir Configuración" })).toBeNull();
    });

    it("does not open the panel for any other refusal", async () => {
      answers({ system_set_registered: () => Promise.reject("boom") });
      view(MISSING);
      await press(button("Fijar todo ahora"));
      expect(await screen.findByRole("alert")).toHaveTextContent("boom");
      expect(button("Fijar todo ahora")).toHaveFocus();
      expect(screen.queryByText("Esperando al sistema…")).toBeNull();
      expect(invoke).not.toHaveBeenCalledWith("system_open_default_apps");
    });
  });
});

describe("Teams and Outlook", () => {
  it("says nothing on a machine without Edge", async () => {
    view(BASE);
    expect(screen.queryByText("Teams y Outlook abren Edge por su cuenta")).toBeNull();
    expect(invoke).not.toHaveBeenCalledWith("prefs_get");
  });

  it("explains the channel only to whoever asks how", async () => {
    view({ ...BASE, edge_installed: true });
    expect(await screen.findByText("Teams y Outlook abren Edge por su cuenta")).toBeInTheDocument();
    expect(screen.queryByText(/saltándose el navegador/)).toBeNull();
    const how = screen.getByRole("button", { name: "Cómo" });
    await userEvent.click(how);
    expect(how).toHaveAttribute("aria-expanded", "true");
    expect(screen.getByText(/saltándose el navegador/)).toBeInTheDocument();
    expect(screen.getByText(/TaBear lo desenvuelve/)).toBeInTheDocument();
  });

  it("stops explaining once the person says they understood", async () => {
    view({ ...BASE, edge_installed: true });
    await userEvent.click(await screen.findByRole("button", { name: "Cómo" }));
    await userEvent.click(screen.getByRole("button", { name: /Entendido/ }));
    expect(invoke).toHaveBeenCalledWith("prefs_set", {
      prefs: { ...PREFS.prefs, edge_warning_dismissed: true },
    });
    expect(screen.queryByText("Teams y Outlook abren Edge por su cuenta")).toBeNull();
  });

  it("keeps focus on the page after Entendido takes the notice away", async () => {
    view({ ...BASE, edge_installed: true });
    await press(await screen.findByRole("button", { name: "Cómo" }));
    await press(button("Entendido, no volver a mostrarlo"));
    expect(screen.queryByRole("button", { name: "Cómo" })).toBeNull();
    expect(title()).toHaveFocus();
  });

  it("does not come back once dismissed", async () => {
    answers({
      prefs_get: () =>
        Promise.resolve({ ...PREFS, prefs: { ...PREFS.prefs, edge_warning_dismissed: true } }),
    });
    view({ ...BASE, edge_installed: true });
    await waitFor(() => expect(invoke).toHaveBeenCalledWith("prefs_get"));
    expect(screen.queryByText("Teams y Outlook abren Edge por su cuenta")).toBeNull();
  });
});

describe("giving the links back", () => {
  it("is not offered on Windows, which takes them back in its own panel", () => {
    view(BASE);
    expect(screen.queryByRole("button", { name: /Quitar TaBear de Windows/ })).toBeNull();
    expect(screen.queryByRole("button", { name: /Dejar de ser el navegador/ })).toBeNull();
  });

  it.each(["mac", "linux"] as const)(
    "asks first, then turns the registration off on %s",
    async (system) => {
      on(system);
      const { change } = view(BASE);
      await userEvent.click(
        screen.getByRole("button", { name: "Dejar de ser el navegador predeterminado" }),
      );
      expect(change).not.toHaveBeenCalled();
      const dialog = screen.getByRole("alertdialog");
      await userEvent.click(within(dialog).getByRole("button", { name: "Quitar" }));
      expect(change).toHaveBeenCalledWith("system_set_registered", false, expect.any(Function));
      expect(screen.queryByRole("alertdialog")).toBeNull();
    },
  );

  it.each(["mac", "linux"] as const)(
    "keeps focus on the page once what was given back is gone on %s",
    async (system) => {
      on(system);
      const given = {
        ...MISSING,
        registered: false,
        associations: MISSING.associations.map((a) => ({ ...a, held: false })),
      };
      const answer = deferred<SystemState>();
      answers({ system_set_registered: () => answer.promise });
      live(BASE);
      const leave = "Dejar de ser el navegador predeterminado";
      await press(button(leave));
      expect(button("Cancelar")).toHaveFocus();
      await userEvent.tab();
      await userEvent.keyboard("{Enter}");
      expect(button(leave)).toHaveFocus();
      await act(async () => answer.give(given));
      expect(screen.queryByRole("button", { name: leave })).toBeNull();
      expect(title()).toHaveFocus();
    },
  );

  it("says under the button why the links could not be given back", async () => {
    on("mac");
    const { change } = view(BASE);
    const leave = button("Dejar de ser el navegador predeterminado");
    await press(leave);
    await userEvent.tab();
    await userEvent.keyboard("{Enter}");
    act(() => change.mock.lastCall?.[2]("the system said no"));
    const alert = screen.getByRole("alert");
    expect(alert).toHaveTextContent("the system said no");
    expect(leave.compareDocumentPosition(alert)).toBe(Node.DOCUMENT_POSITION_FOLLOWING);
    expect(leave).toHaveFocus();
  });

  it("leaves things as they were when the question is cancelled", async () => {
    on("mac");
    const { change } = view(BASE);
    await userEvent.click(
      screen.getByRole("button", { name: "Dejar de ser el navegador predeterminado" }),
    );
    await userEvent.keyboard("{Escape}");
    expect(change).not.toHaveBeenCalled();
    expect(screen.queryByRole("alertdialog")).toBeNull();
  });

  it("is offered when only a type is held, but not for a registration alone", () => {
    on("linux");
    view({ ...MISSING, registered: false });
    expect(
      screen.getByRole("button", { name: "Dejar de ser el navegador predeterminado" }),
    ).toBeInTheDocument();
    cleanup();
    // An installed Linux package is always registered: that alone is not being the default.
    view({
      ...MISSING,
      registered: true,
      associations: MISSING.associations.map((a) => ({ ...a, held: false })),
    });
    expect(
      screen.queryByRole("button", { name: "Dejar de ser el navegador predeterminado" }),
    ).toBeNull();
  });

  it("is still offered when the system reports no type but sends the links here", () => {
    on("mac");
    view({ ...BASE, associations: [] });
    expect(
      screen.getByRole("button", { name: "Dejar de ser el navegador predeterminado" }),
    ).toBeInTheDocument();
  });

  it("is not offered when nothing is registered or held", () => {
    on("mac");
    view({
      ...MISSING,
      registered: false,
      associations: MISSING.associations.map((a) => ({ ...a, held: false })),
    });
    expect(
      screen.queryByRole("button", { name: "Dejar de ser el navegador predeterminado" }),
    ).toBeNull();
  });
});

describe("what 1.x left behind", () => {
  const OLD = { path: "/Applications/LinkUnbound.app", version: "1.4.0" };

  it("offers to remove a 1.x still installed on a Mac, and says where it is", async () => {
    on("mac");
    answers({ system_legacy: () => Promise.resolve(OLD) });
    const { run } = view(BASE);
    expect(await screen.findByText(/LinkUnbound 1\.4\.0 instalado/)).toBeInTheDocument();
    expect(screen.getByText(/Applications/)).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "Quitar la versión anterior" }));
    await waitFor(() => expect(invoke).toHaveBeenCalledWith("system_retire_legacy"));
    expect(await screen.findByText(/está en la papelera/)).toBeInTheDocument();
    expect(run).toHaveBeenCalledWith("system_state");
  });

  it("sends to Finder when the trash refuses the old copy", async () => {
    on("mac");
    answers({
      system_legacy: () => Promise.resolve(OLD),
      system_retire_legacy: () => Promise.reject("no permission"),
    });
    view(BASE);
    await userEvent.click(
      await screen.findByRole("button", { name: "Quitar la versión anterior" }),
    );
    await userEvent.click(await screen.findByRole("button", { name: "Mostrarla en el Finder" }));
    expect(invoke).toHaveBeenCalledWith("system_reveal_legacy");
  });

  it("keeps focus on the page after the old copy is retired", async () => {
    on("mac");
    answers({ system_legacy: () => Promise.resolve(OLD) });
    view(BASE);
    await press(await screen.findByRole("button", { name: "Quitar la versión anterior" }));
    expect(await screen.findByText(/está en la papelera/)).toBeInTheDocument();
    expect(title()).toHaveFocus();
  });

  it("puts the notice away on Ahora no, and keeps focus on the page", async () => {
    on("mac");
    answers({ system_legacy: () => Promise.resolve(OLD) });
    view(BASE);
    await press(await screen.findByRole("button", { name: "Ahora no" }));
    expect(screen.queryByText(/LinkUnbound 1\.4\.0 instalado/)).toBeNull();
    expect(invoke).not.toHaveBeenCalledWith("system_retire_legacy");
    expect(title()).toHaveFocus();
  });

  it("says nothing about 1.x when there is none installed", async () => {
    on("mac");
    view(BASE);
    await waitFor(() => expect(invoke).toHaveBeenCalledWith("system_legacy"));
    expect(screen.queryByText(/instalado/)).toBeNull();
  });

  it("is shown before the state has arrived, too", async () => {
    on("mac");
    answers({ system_legacy: () => Promise.resolve(OLD) });
    view(null);
    expect(await screen.findByText(/LinkUnbound 1\.4\.0 instalado/)).toBeInTheDocument();
  });

  it("never looks for it on Windows", async () => {
    answers({ system_legacy: () => Promise.resolve(OLD) });
    view(BASE);
    expect(invoke).not.toHaveBeenCalledWith("system_legacy");
  });
});

describe("apps offered in the picker", () => {
  const photos = (chosen: boolean) => ({ key: "Photos", name: "Photos", icon: null, chosen });
  const PAINT = { key: "paintapp/mspaint.exe", name: "Paint", icon: null, chosen: false };
  const FILES: SystemState = {
    ...BASE,
    associations: [
      { scheme: "http", ...HELD },
      { scheme: ".webp", held: false, owner: null, optional: true },
      { scheme: ".pdf", held: false, owner: null, optional: true },
    ],
  };
  const LISTED = [
    { kind: "webp", apps: [photos(true), PAINT] },
    { kind: "pdf", apps: [photos(false)] },
  ];
  const ALSO = "En el selector, también:";

  it("shows each type's apps under its own row, marked by what is chosen", async () => {
    answers({ apps_list: () => Promise.resolve(LISTED) });
    view(FILES);
    await open("Opcionales");
    const webp = await screen.findByRole("group", { name: `${ALSO} · .webp` });
    const pdf = screen.getByRole("group", { name: `${ALSO} · .pdf` });
    expect(within(webp).getByRole("button", { name: /Photos/ })).toHaveAttribute(
      "aria-pressed",
      "true",
    );
    expect(within(webp).getByRole("button", { name: /Paint/ })).toHaveAttribute(
      "aria-pressed",
      "false",
    );
    expect(within(pdf).getByRole("button", { name: /Photos/ })).toHaveAttribute(
      "aria-pressed",
      "false",
    );
    expect(rowOf(".webp")).toContainElement(webp);
    expect(screen.getByText(/Las apps que marques debajo/)).toBeInTheDocument();
  });

  it("chooses an app for that type alone, with the kind sin punto", async () => {
    answers({
      apps_list: () => Promise.resolve(LISTED),
      apps_set_chosen: () => Promise.resolve(LISTED),
    });
    view(FILES);
    await open("Opcionales");
    const webp = await screen.findByRole("group", { name: `${ALSO} · .webp` });
    await userEvent.click(within(webp).getByRole("button", { name: /Paint/ }));
    expect(invoke).toHaveBeenCalledWith("apps_set_chosen", {
      kind: "webp",
      key: "paintapp/mspaint.exe",
      chosen: true,
    });
  });

  it("says under a type's apps why the choice was refused", async () => {
    answers({
      apps_list: () => Promise.resolve(LISTED),
      apps_set_chosen: () => Promise.reject("the disk is full"),
    });
    view(FILES);
    await open("Opcionales");
    const webp = await screen.findByRole("group", { name: `${ALSO} · .webp` });
    await userEvent.click(within(webp).getByRole("button", { name: /Paint/ }));
    expect(await within(webp).findByRole("alert")).toHaveTextContent("the disk is full");
    expect(screen.getAllByText(/the disk is full/)).toHaveLength(1);
    expect(within(webp).getByRole("button", { name: /Paint/ })).toHaveFocus();
  });

  it("says over the list when it could not be read", async () => {
    answers({ apps_list: () => Promise.reject("the disk is full") });
    view(FILES);
    expect(await screen.findByText(/the disk is full/)).toBeInTheDocument();
  });

  it("shows neither the apps nor their note where the system offers none", async () => {
    answers();
    view(FILES);
    await waitFor(() => expect(invoke).toHaveBeenCalledWith("apps_list", {}));
    await open("Opcionales");
    expect(screen.queryByText(ALSO)).toBeNull();
    expect(screen.queryByRole("group", { name: new RegExp(ALSO) })).toBeNull();
    expect(screen.queryByText(/Las apps que marques debajo/)).toBeNull();
  });
});
