import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import Settings from "./Settings";
import { focusTitle } from "./settings/focus";

const invoke = vi.fn();
vi.mock("@tauri-apps/api/core", () => ({ invoke: (...a: unknown[]) => invoke(...a) }));
// Without this the window's update listener reaches for a Tauri runtime that is not there, and
// the suite reports every test passing while the run itself fails.
const heard = new Map<string, () => void>();
vi.mock("@tauri-apps/api/event", () => ({
  listen: (name: string, told: () => void) => {
    heard.set(name, told);
    return Promise.resolve(() => {});
  },
}));

const BASE = {
  registered: true,
  is_default: true,
  associations: [
    { scheme: "http", held: true, owner: null, optional: false },
    { scheme: "https", held: true, owner: null, optional: false },
  ],
  starts_with_system: true,
  startup_is_ours: true,
  health: "fine",
  edge_installed: false,
};

const BUILD = {
  version: "2.0.0",
  license: "GPL-3.0-only",
  repository: "https://github.com/rgment-dev/LinkUnbound",
  candidates: false,
  candidatesApply: true,
};

const PREFS = {
  prefs: {
    schema_version: 1,
    theme: "system",
    locale: "system",
    shortcut: "Alt+Shift+L",
    notify_on_rule: true,
    picker_style: "classic",
    looks_for_updates: true,
  },
  shortcut_held: "Alt+Shift+L",
  language: "es",
};

const LOOK = {
  theme: "system",
  high_contrast: false,
  text_size: "normal",
  picker_style: "bear",
  density: "normal",
  picker_position: "pointer",
};

const ENGLISH: Record<string, string> = {
  Predeterminadas: "Defaults",
  Reglas: "Rules",
  Navegadores: "Browsers",
  Apariencia: "Appearance",
  Aplicación: "Application",
  Mantenimiento: "Maintenance",
  "Acerca de": "About",
};

function answers(
  state: Record<string, unknown>,
  overrides: Record<string, () => Promise<unknown>> = {},
) {
  invoke.mockImplementation((cmd: string) => {
    if (cmd in overrides) return overrides[cmd]();
    if (cmd === "rules_list" || cmd === "browsers_list") return Promise.resolve([]);
    if (cmd === "prefs_get" || cmd === "prefs_set") return Promise.resolve(PREFS);
    if (cmd === "appearance_get") return Promise.resolve(LOOK);
    if (cmd === "fonts_list") return Promise.resolve({ system: "Segoe UI", families: [] });
    if (cmd === "apps_list") return Promise.resolve([]);
    if (cmd === "update_ready") return Promise.resolve(null);
    if (cmd === "system_legacy") return Promise.resolve(null);
    if (cmd === "bundle_reinstall") return Promise.resolve(null);
    if (cmd === "about") return Promise.resolve(BUILD);
    return Promise.resolve(state);
  });
}

async function go(section: string) {
  await userEvent.click(await screen.findByRole("button", { name: section }));
}

/// Settings opens on the browsers page; most of these are about the defaults one.
async function opened() {
  render(<Settings />);
  await userEvent.click(
    await screen.findByRole("button", { name: /^(Predeterminadas|Defaults)$/ }),
  );
}

describe("settings", () => {
  /// The picker sends people here to add a browser, by naming the page after a hash.
  it("opens on the browsers when the picker asks for them", async () => {
    answers(BASE);
    const otherwise = invoke.getMockImplementation();
    invoke.mockImplementation((cmd: string, ...rest: unknown[]) =>
      cmd === "browsers_list" ? Promise.resolve([]) : otherwise?.(cmd, ...rest),
    );
    window.location.hash = "browsers";
    try {
      render(<Settings />);
      expect(await screen.findByRole("heading", { name: "Navegadores" })).toBeInTheDocument();
    } finally {
      window.location.hash = "";
    }
  });

  it("opens the appearance page from its own entry in the bar", async () => {
    answers(BASE);
    render(<Settings />);
    await go("Apariencia");
    expect(await screen.findByRole("heading", { name: "Apariencia" })).toBeInTheDocument();
    expect(await screen.findByRole("switch", { name: "Contraste alto" })).toBeInTheDocument();
    expect(invoke).toHaveBeenCalledWith("appearance_get");
  });

  /// The cards clip their content, so in the flex column they would shrink to nothing without this.
  it("keeps the cards of the page from shrinking in its column", async () => {
    answers(BASE);
    await opened();
    await screen.findByRole("heading", { name: "Predeterminadas" });
    expect(document.querySelector("main")).toHaveClass("[&>*]:shrink-0");
  });

  it("asks for the window once it has painted", async () => {
    answers(BASE);
    await opened();
    await screen.findByRole("heading", { name: "Predeterminadas" });
    await waitFor(() => expect(invoke).toHaveBeenCalledWith("settings_painted"));
  });

  /// The sidebar's corner said "Versión {}" for two different facts: the one you run and the one
  /// waiting, and with an offer in hand it showed the new number where the installed one had been.
  /// The corner is gone and About carries the number, so the bar must stay quiet with nothing new.
  it("says nothing in the bar when there is no newer version", async () => {
    answers(BASE);
    await opened();
    await go("Acerca de");
    expect(await screen.findByText("2.0.0")).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: /hay una versión nueva/ })).toBeNull();
  });

  it("offers a way in when a newer one is waiting, without claiming to be it", async () => {
    answers(BASE, {
      update_ready: () =>
        Promise.resolve({ version: "2.1.0", route: "download", package: null, installs: true }),
    });
    await opened();

    const go = await screen.findByRole("button", {
      name: "Acerca de · hay una versión nueva",
    });
    expect(go).toHaveTextContent("Ver la 2.1.0 disponible");
    expect(go).not.toHaveClass("whitespace-nowrap");
    expect(screen.queryByText("Versión 2.1.0")).toBeNull();

    await userEvent.click(go);
    expect(await screen.findByText("GPL-3.0-only")).toBeInTheDocument();
  });

  beforeEach(() => {
    invoke.mockReset();
    answers(BASE);
  });

  it("speaks whatever language the backend resolved", async () => {
    answers(BASE, { prefs_get: () => Promise.resolve({ ...PREFS, language: "en" }) });
    await opened();
    expect(await screen.findByRole("button", { name: "Defaults" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Maintenance" })).toBeInTheDocument();
  });

  it("changes language without a restart when the choice is made", async () => {
    answers(BASE, {
      prefs_get: () => Promise.resolve({ ...PREFS, language: "es" }),
      prefs_set: () =>
        Promise.resolve({
          ...PREFS,
          prefs: { ...PREFS.prefs, locale: "english", language: "en" },
          language: "en",
        }),
    });
    await opened();
    await go("Aplicación");
    await userEvent.selectOptions(
      await screen.findByRole("combobox", { name: "Idioma de la aplicación" }),
      "en",
    );
    expect(await screen.findByRole("button", { name: "Application" })).toBeInTheDocument();
  });

  /// A screen reader picks its voice from this attribute, so it has to follow
  /// the language actually being shown.
  it("tells the document which language it is speaking", async () => {
    answers(BASE, { prefs_get: () => Promise.resolve({ ...PREFS, language: "en" }) });
    await opened();
    await screen.findByRole("button", { name: "Defaults" });
    await waitFor(() => expect(document.documentElement.lang).toBe("en"));
  });

  /// The default browser is chosen in Windows, not here, so the answer changes while this window
  /// sits in the background. Asked once at startup, it went on saying the links do not arrive
  /// after the person had just made them arrive.
  it("asks again when it comes back from the Windows panel", async () => {
    answers({ ...BASE, is_default: false, associations: [] });
    await opened();
    expect(await screen.findByText(/todavía no recibe/)).toBeInTheDocument();

    answers(BASE);
    window.dispatchEvent(new Event("focus"));

    expect(await screen.findByText("TaBear recibe todos tus enlaces")).toBeInTheDocument();
  });

  /// Back through the macOS Dock, the page hears no focus until it is clicked.
  it("asks again when only the window tells that it came back", async () => {
    answers({ ...BASE, is_default: false, associations: [] });
    await opened();
    expect(await screen.findByText(/todavía no recibe/)).toBeInTheDocument();

    answers(BASE);
    act(() => heard.get("tauri://focus")?.());

    expect(await screen.findByText("TaBear recibe todos tus enlaces")).toBeInTheDocument();
  });

  /// Installed and opened, the one thing missing is on the Defaults page, so that is where it starts.
  it("opens on the links while they still go elsewhere", async () => {
    answers({
      ...BASE,
      is_default: false,
      associations: [{ scheme: "http", held: false, owner: null, optional: false }],
    });
    render(<Settings />);
    expect(await screen.findByRole("heading", { name: "Predeterminadas" })).toBeInTheDocument();
    expect(await screen.findByText("TaBear recibe 0 de 1 tipos")).toBeInTheDocument();
  });

  /// Windows can call tabear the default while Edge still holds a web page: the page counts types,
  /// so the tab and the first page have to count them too, or they disagree with what it says.
  it("flags the defaults and opens on them while a type it should carry goes to Edge", async () => {
    answers({
      ...BASE,
      is_default: true,
      associations: [
        { scheme: "http", held: true, owner: null, optional: false },
        { scheme: "https", held: true, owner: null, optional: false },
        {
          scheme: ".html",
          held: false,
          owner: { name: "Microsoft Edge", icon: null },
          optional: false,
        },
        {
          scheme: ".pdf",
          held: false,
          owner: { name: "Microsoft Edge", icon: null },
          optional: true,
        },
      ],
    });
    render(<Settings />);
    expect(await screen.findByRole("heading", { name: "Predeterminadas" })).toBeInTheDocument();
    expect(await screen.findByText("TaBear recibe 2 de 3 tipos")).toBeInTheDocument();
    const tab = screen.getByRole("button", { name: "Predeterminadas" });
    expect(tab.querySelector(".bg-caution")).not.toBeNull();
  });

  it("leaves the defaults unflagged once every type it should carry is held", async () => {
    answers({
      ...BASE,
      associations: [
        ...BASE.associations,
        {
          scheme: ".pdf",
          held: false,
          owner: { name: "Microsoft Edge", icon: null },
          optional: true,
        },
      ],
    });
    render(<Settings />);
    expect(await screen.findByRole("heading", { name: "Navegadores" })).toBeInTheDocument();
    await waitFor(() => expect(invoke).toHaveBeenCalledWith("system_state"));
    const tab = screen.getByRole("button", { name: "Predeterminadas" });
    expect(tab.querySelector(".bg-caution")).toBeNull();
  });

  it("opens on the browsers once the links arrive here", async () => {
    answers(BASE);
    render(<Settings />);
    expect(await screen.findByRole("heading", { name: "Navegadores" })).toBeInTheDocument();
    await waitFor(() => expect(invoke).toHaveBeenCalledWith("system_state"));
    expect(screen.getByRole("heading", { name: "Navegadores" })).toBeInTheDocument();
  });

  it("keeps the page the person picked before the system answered", async () => {
    let answer: (state: unknown) => void = () => {};
    const away = {
      ...BASE,
      is_default: false,
      associations: [{ scheme: "http", held: false, owner: null, optional: false }],
    };
    answers(away, {
      system_state: () =>
        new Promise((resolve) => {
          answer = resolve;
        }),
    });
    render(<Settings />);
    await go("Reglas");
    await act(async () => answer(away));
    expect(screen.getByRole("heading", { name: "Reglas" })).toBeInTheDocument();
  });

  /// Turning it back on from here would not work, so the switch has to say so
  /// rather than pretend the order was accepted.
  it("blocks startup when something outside disabled it, and explains why", async () => {
    answers({ ...BASE, starts_with_system: false, startup_is_ours: false });
    await opened();
    await go("Aplicación");
    expect(await screen.findByText(/Aplicaciones de inicio/)).toBeInTheDocument();
    expect(screen.getByRole("switch", { name: "Iniciar con el sistema" })).toBeDisabled();
  });

  it("says beside the startup switch why it was refused, and not over the page", async () => {
    answers(BASE, { system_set_startup: () => Promise.reject("the registry is busy") });
    await opened();
    await go("Aplicación");
    const startup = await screen.findByRole("switch", { name: "Iniciar con el sistema" });
    await userEvent.click(startup);
    expect(await screen.findByRole("alert")).toHaveTextContent("the registry is busy");
    expect(screen.getAllByText(/the registry is busy/)).toHaveLength(1);
    expect(startup).toHaveAccessibleDescription(/the registry is busy/);
  });

  describe("on a Mac", () => {
    beforeEach(() => {
      Object.defineProperty(navigator, "platform", { value: "MacIntel", configurable: true });
    });
    afterEach(() => {
      Object.defineProperty(navigator, "platform", { value: "", configurable: true });
    });

    it("names the login items pane rather than a Windows one", async () => {
      answers({ ...BASE, starts_with_system: false, startup_is_ours: false });
      await opened();
      await go("Aplicación");
      expect(await screen.findByText(/Ítems de inicio/)).toBeInTheDocument();
    });

    it("asks a Homebrew copy under the old name to reinstall the cask", async () => {
      answers(BASE, { bundle_reinstall: () => Promise.resolve("tabear") });
      await opened();
      expect(
        await screen.findByText("TaBear sigue con su nombre anterior en Aplicaciones"),
      ).toBeInTheDocument();
      expect(screen.getByText(/brew reinstall --cask tabear/)).toBeInTheDocument();
    });

    it("names the beta cask for a beta copy", async () => {
      answers(BASE, { bundle_reinstall: () => Promise.resolve("tabear-beta") });
      await opened();
      expect(await screen.findByText(/brew reinstall --cask tabear-beta/)).toBeInTheDocument();
    });

    it("shows no reinstall notice for a copy already named TaBear", async () => {
      answers(BASE);
      await opened();
      await waitFor(() => expect(invoke).toHaveBeenCalledWith("bundle_reinstall"));
      expect(screen.queryByText(/brew reinstall/)).toBeNull();
    });

    it("hides the reinstall notice on Ahora no", async () => {
      answers(BASE, { bundle_reinstall: () => Promise.resolve("tabear") });
      await opened();
      await screen.findByText(/brew reinstall --cask tabear/);
      await userEvent.click(screen.getByRole("button", { name: "Ahora no" }));
      expect(screen.queryByText(/brew reinstall/)).toBeNull();
    });
  });

  it("never asks about the Homebrew name off macOS", async () => {
    answers(BASE, { bundle_reinstall: () => Promise.resolve("tabear") });
    await opened();
    await screen.findByRole("heading", { name: "Predeterminadas" });
    expect(invoke).not.toHaveBeenCalledWith("bundle_reinstall");
    expect(screen.queryByText(/brew reinstall/)).toBeNull();
  });

  it("says nothing about the links while the backend has not answered", async () => {
    answers(BASE, { system_state: () => new Promise(() => {}) });
    await opened();
    expect(await screen.findByRole("heading", { name: "Predeterminadas" })).toBeInTheDocument();
    expect(screen.queryByText(/TaBear recibe/)).toBeNull();
    expect(screen.queryByText(/todavía no recibe/)).toBeNull();
    expect(screen.queryByText(/no está recibiendo/)).toBeNull();
  });

  it("keeps what it knew when an action answers with nothing", async () => {
    answers(
      {
        ...BASE,
        is_default: false,
        associations: [{ scheme: "http", held: false, owner: null, optional: false }],
      },
      { system_open_default_apps: () => Promise.resolve(null) },
    );
    await opened();
    await userEvent.click(
      await screen.findByRole("button", { name: "Abrir Configuración de Windows" }),
    );
    await waitFor(() => expect(invoke).toHaveBeenCalledWith("system_open_default_apps"));
    expect(await screen.findByText("Esperando a Windows…")).toBeInTheDocument();
    act(() => {
      window.dispatchEvent(new Event("focus"));
    });
    expect(await screen.findByText("TaBear recibe 0 de 1 tipos")).toBeInTheDocument();
    expect(screen.queryByText(/Algo salió mal/)).toBeNull();
  });

  it("clears the last complaint the moment another action is tried", async () => {
    let refuse = true;
    answers(
      {
        ...BASE,
        is_default: false,
        associations: [{ scheme: "http", held: false, owner: null, optional: false }],
      },
      {
        system_open_default_apps: () =>
          refuse ? Promise.reject("the panel refused to open") : Promise.resolve(null),
      },
    );
    await opened();
    const choose = await screen.findByRole("button", {
      name: "Abrir Configuración de Windows",
    });
    await userEvent.click(choose);
    expect(await screen.findByText(/panel refused/)).toBeInTheDocument();
    refuse = false;
    await userEvent.click(choose);
    await waitFor(() => expect(screen.queryByText(/panel refused/)).toBeNull());
  });

  /// Browsers come before the rules that point at them, and both before the default-browser page.
  it("lists the sections in the order they are set up", async () => {
    answers(BASE, { browsers_list: () => Promise.resolve([]) });
    await opened();
    const order = [
      "Navegadores",
      "Reglas",
      "Predeterminadas",
      "Apariencia",
      "Aplicación",
      "Mantenimiento",
    ];
    const names = screen
      .getAllByRole("button")
      .map((b) => b.textContent?.trim() ?? "")
      .filter((name) => order.includes(name) || name === "Acerca de");
    expect(names).toEqual([...order, "Acerca de"]);
    const nav = within(screen.getByRole("navigation")).getAllByRole("button");
    expect(nav[nav.length - 1]).toHaveTextContent("Acerca de");
  });

  it("walks every section and marks the one it is on", async () => {
    answers(BASE, { browsers_list: () => Promise.resolve([]) });
    await opened();
    for (const [name, heading] of [
      ["Reglas", "Reglas"],
      ["Navegadores", "Navegadores"],
      ["Aplicación", "Aplicación"],
      ["Mantenimiento", "Mantenimiento"],
      ["Acerca de", "TaBear"],
      ["Predeterminadas", "Predeterminadas"],
    ]) {
      await go(name);
      expect(await screen.findByRole("heading", { name: heading })).toBeInTheDocument();
      expect(screen.getByRole("button", { name })).toHaveAttribute("aria-current", "page");
      expect(screen.getAllByRole("button", { current: "page" })).toHaveLength(1);
    }
  });

  /// Each page draws its own title, and there it is before the page has anything to show.
  it.each([
    ["Predeterminadas", "system_state"],
    ["Reglas", "rules_list"],
    ["Navegadores", "browsers_list"],
    ["Apariencia", "appearance_get"],
    ["Aplicación", "prefs_get"],
    ["Mantenimiento", "none"],
    ["Acerca de", "about"],
  ])("heads %s with one title, loading and loaded", async (name, reads) => {
    let arrive = () => {};
    const waiting = new Promise<void>((done) => {
      arrive = done;
    });
    const replies: Record<string, unknown> = {
      system_state: BASE,
      prefs_get: PREFS,
      appearance_get: LOOK,
      about: BUILD,
    };
    answers(BASE, { [reads]: () => waiting.then(() => replies[reads] ?? []) });
    const headed = () => {
      const titles = within(screen.getByRole("main")).getAllByRole("heading", { level: 1 });
      expect(titles.map((one) => one.textContent)).toEqual([name]);
    };
    render(<Settings />);
    // Until the preferences arrive the window speaks English.
    await userEvent.click(
      screen
        .getAllByRole("button")
        .find((b) => [name, ENGLISH[name]].includes(b.textContent ?? "")) as HTMLElement,
    );
    if (reads !== "prefs_get") {
      await screen.findByRole("heading", { level: 1, name });
      headed();
    } else {
      expect(screen.getByRole("heading", { level: 1 })).toHaveTextContent("Application");
    }
    arrive();
    await act(() => waiting);
    await screen.findByRole("heading", { level: 1, name });
    headed();
    // The focus lands here when whatever held it is gone.
    act(() => {
      focusTitle();
    });
    expect(screen.getByRole("heading", { level: 1 })).toHaveFocus();
  });

  /// Anchored outside the pane, a hidden radio stretched the window past its content on Windows.
  it("keeps everything placed absolutely inside the pane that scrolls, on every page", async () => {
    answers(BASE, { browsers_list: () => Promise.resolve([]) });
    await opened();
    const positioned = (el: Element) =>
      ["relative", "absolute", "fixed", "sticky"].some(
        (p) => el.classList.contains(p) || (el as HTMLElement).style.position === p,
      );
    for (const [name, heading] of [
      ["Predeterminadas", "Predeterminadas"],
      ["Reglas", "Reglas"],
      ["Navegadores", "Navegadores"],
      ["Apariencia", "Apariencia"],
      ["Aplicación", "Aplicación"],
      ["Mantenimiento", "Mantenimiento"],
      ["Acerca de", "TaBear"],
    ]) {
      await go(name);
      await screen.findByRole("heading", { name: heading });
      if (name === "Apariencia") await screen.findByRole("switch", { name: "Contraste alto" });
      if (name === "Reglas") {
        await userEvent.click(await screen.findByRole("button", { name: "Agregar regla" }));
        await screen.findByRole("button", { name: "Cuándo: Todo el sitio" });
      }
      const main = document.querySelector("main") as HTMLElement;
      const placed = [...main.querySelectorAll(".sr-only, .absolute, [style*='absolute']")];
      for (const el of placed) {
        let up = el.parentElement;
        while (up && up !== main && !positioned(up)) up = up.parentElement;
        expect(up === main ? positioned(main) : up !== null, `${name}: ${el.outerHTML}`).toBe(true);
      }
    }
  });

  it("shows one section at a time", async () => {
    answers(BASE, { browsers_list: () => Promise.resolve([]) });
    await opened();
    expect(await screen.findByText("Qué abre cada tipo hoy")).toBeInTheDocument();
    expect(screen.queryByText(/Todavía no hay ninguna regla/)).toBeNull();
    await go("Reglas");
    expect(await screen.findByText(/Todavía no hay ninguna regla/)).toBeInTheDocument();
    expect(screen.queryByText("Qué abre cada tipo hoy")).toBeNull();
    await go("Acerca de");
    expect(await screen.findByText(/Estás en la última versión/)).toBeInTheDocument();
    expect(screen.queryByText(/Todavía no hay ninguna regla/)).toBeNull();
  });

  it("takes the startup toggle as off and ours while nothing is known", async () => {
    answers(BASE, { system_state: () => new Promise(() => {}) });
    await opened();
    await go("Aplicación");
    const toggle = await screen.findByRole("switch", { name: "Iniciar con el sistema" });
    expect(toggle).toBeEnabled();
    expect(toggle).toHaveAttribute("aria-checked", "false");
  });

  it("opens on the defaults section, not on a blank pane", async () => {
    await opened();
    expect(await screen.findByRole("heading", { name: "Predeterminadas" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Predeterminadas" })).toHaveAttribute(
      "aria-current",
      "page",
    );
  });
});

describe("the sections, by keyboard", () => {
  it("are one stop of Tab, walked with the arrows and opened with Enter", async () => {
    answers(BASE);
    render(<Settings />);
    const user = userEvent.setup();
    const section = (name: string) => screen.getByRole("button", { name });
    await screen.findByRole("button", { name: "Navegadores" });
    await user.tab();
    expect(section("Navegadores")).toHaveFocus();
    await user.keyboard("{ArrowDown}");
    expect(section("Reglas")).toHaveFocus();
    expect(section("Navegadores")).toHaveAttribute("aria-current", "page");
    await user.keyboard("{Enter}");
    expect(section("Reglas")).toHaveAttribute("aria-current", "page");
    await user.keyboard("{End}");
    expect(section("Acerca de")).toHaveFocus();
    await user.tab();
    expect(screen.getByRole("navigation")).not.toContainElement(
      document.activeElement as HTMLElement,
    );
  });

  it("have one region that reads out what changes, there from the start", () => {
    answers(BASE);
    render(<Settings />);
    expect(
      screen.getAllByRole("status").filter((it) => it.className.includes("sr-only")),
    ).toHaveLength(1);
  });
});
