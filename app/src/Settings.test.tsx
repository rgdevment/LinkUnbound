import { act, cleanup, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import Settings from "./Settings";

const invoke = vi.fn();
vi.mock("@tauri-apps/api/core", () => ({ invoke: (...a: unknown[]) => invoke(...a) }));
// Without this the window's update listener reaches for a Tauri runtime that is not there, and
// the suite reports every test passing while the run itself fails.
vi.mock("@tauri-apps/api/event", () => ({ listen: () => Promise.resolve(() => {}) }));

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
  repository: "https://github.com/rgdevment/LinkUnbound",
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

  it("names the binary the registration really points at", async () => {
    answers({
      ...BASE,
      health: "wrong_binary",
      registered_path: String.raw`"C:\Program Files\LinkUnbound\linkunbound-settings.exe" "%1"`,
    });
    await opened();
    expect(await screen.findByText(/no sabe abrir un enlace/)).toBeInTheDocument();
    expect(screen.getByText(/Windows ejecutaría/).textContent).toContain(
      "linkunbound-settings.exe",
    );
  });

  it("does not hide a registration left behind by a build tree", async () => {
    answers({
      ...BASE,
      health: "build_tree",
      registered_path: String.raw`"D:\Code\LinkUnbound\target\debug\linkunbound-shell.exe" "%1"`,
    });
    await opened();
    expect((await screen.findByText(/Windows ejecutaría/)).textContent).toContain(
      String.raw`target\debug`,
    );
  });

  it("says the links arrive here when they really do", async () => {
    await opened();
    expect(await screen.findByText(/recibe los enlaces/)).toBeInTheDocument();
  });

  /// The default browser is chosen in Windows, not here, so the answer changes while this window
  /// sits in the background. Asked once at startup, it went on saying the links do not arrive
  /// after the person had just made them arrive.
  it("asks again when it comes back from the Windows panel", async () => {
    answers({ ...BASE, is_default: false, associations: [] });
    await opened();
    expect(await screen.findByText(/todavía no envía/)).toBeInTheDocument();

    answers(BASE);
    window.dispatchEvent(new Event("focus"));

    expect(await screen.findByText(/recibe los enlaces/)).toBeInTheDocument();
  });

  it("opens the Windows panel when another browser holds the links", async () => {
    answers({ ...BASE, is_default: false });
    await opened();
    await userEvent.click(await screen.findByRole("button", { name: "Elegir tabear" }));
    expect(invoke).toHaveBeenCalledWith("system_open_default_apps");
    expect(invoke).not.toHaveBeenCalledWith("system_set_registered", { enabled: true });
  });

  /// Windows lists only what offers itself, so a copy taken out of the list is put back first.
  it("offers itself to Windows before opening the panel when it is not listed", async () => {
    answers({ ...BASE, is_default: false, registered: false });
    await opened();
    await userEvent.click(await screen.findByRole("button", { name: "Elegir tabear" }));
    await waitFor(() => expect(invoke).toHaveBeenCalledWith("system_open_default_apps"));
    expect(invoke).toHaveBeenCalledWith("system_set_registered", { enabled: true });
  });

  it("offers no Windows button once the links already arrive here", async () => {
    await opened();
    await screen.findByText(/recibe los enlaces/);
    expect(screen.queryByRole("button", { name: "Abrir Configuración" })).toBeNull();
    expect(screen.queryByRole("button", { name: "Elegir tabear" })).toBeNull();
  });

  /// Installed and opened, the one thing missing is on the Defaults page, so that is where it starts.
  it("opens on the links while they still go elsewhere", async () => {
    answers({ ...BASE, is_default: false });
    render(<Settings />);
    expect(await screen.findByRole("heading", { name: "Predeterminadas" })).toBeInTheDocument();
    expect(screen.getByText("Tabear todavía no recibe tus enlaces")).toBeInTheDocument();
  });

  it("opens on the browsers once the links arrive here", async () => {
    answers(BASE);
    render(<Settings />);
    expect(await screen.findByRole("heading", { name: "Navegadores" })).toBeInTheDocument();
    await waitFor(() => expect(invoke).toHaveBeenCalledWith("system_state"));
    expect(screen.getByRole("heading", { name: "Navegadores" })).toBeInTheDocument();
  });

  it("registers first when the choose card opens Windows and it is not listed", async () => {
    answers({ ...BASE, is_default: false, health: "stale", registered: false });
    await opened();
    await userEvent.click(await screen.findByRole("button", { name: "Abrir Configuración" }));
    await waitFor(() => expect(invoke).toHaveBeenCalledWith("system_open_default_apps"));
    expect(invoke).toHaveBeenCalledWith("system_set_registered", { enabled: true });
    const calls = invoke.mock.calls.map((c) => c[0]);
    expect(calls.indexOf("system_set_registered")).toBeLessThan(
      calls.indexOf("system_open_default_apps"),
    );
  });

  it("opens Windows straight from the choose card when it is already listed", async () => {
    answers({ ...BASE, is_default: false, health: "stale", registered: true });
    await opened();
    await userEvent.click(await screen.findByRole("button", { name: "Abrir Configuración" }));
    await waitFor(() => expect(invoke).toHaveBeenCalledWith("system_open_default_apps"));
    expect(invoke).not.toHaveBeenCalledWith("system_set_registered", { enabled: true });
  });

  it("says plainly why the choose card could not open Windows", async () => {
    answers(
      { ...BASE, is_default: false, health: "stale", registered: true },
      { system_open_default_apps: () => Promise.reject("boom") },
    );
    await opened();
    await userEvent.click(await screen.findByRole("button", { name: "Abrir Configuración" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("boom");
  });

  it("keeps the page the person picked before the system answered", async () => {
    let answer: (state: unknown) => void = () => {};
    answers(
      { ...BASE, is_default: false },
      {
        system_state: () =>
          new Promise((resolve) => {
            answer = resolve;
          }),
      },
    );
    render(<Settings />);
    await go("Reglas");
    await act(async () => answer({ ...BASE, is_default: false }));
    expect(screen.getByRole("heading", { name: "Reglas" })).toBeInTheDocument();
  });

  it("brings the welcome back from the links", async () => {
    answers({ ...BASE, is_default: false });
    await opened();
    await userEvent.click(await screen.findByRole("button", { name: "Ver la guía paso a paso" }));
    expect(invoke).toHaveBeenCalledWith("welcome_show");
  });

  /// A broken registration has its own remedy; choosing a copy that cannot take links misleads.
  it("leaves the choice out while the registration is broken", async () => {
    answers({ ...BASE, is_default: false, health: "stale" });
    await opened();
    await screen.findByRole("button", { name: "Reparar" });
    expect(screen.queryByRole("button", { name: "Elegir tabear" })).toBeNull();
  });

  /// Looking registered is not the same as working: the command can point at a
  /// path this executable no longer occupies.
  it("warns and offers to repair a registration pointing somewhere else", async () => {
    answers({ ...BASE, health: "stale" });
    await opened();
    expect(await screen.findByText(/no está recibiendo los enlaces/)).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "Reparar" }));
    expect(invoke).toHaveBeenCalledWith("system_repair");
  });

  /// A build tree is refused by the reconcile on purpose, so the only way in is a button that
  /// says what it costs; «Reparar» would lie, since the next reconcile would not keep it.
  it("lets a build tree register itself on purpose, and says what that costs", async () => {
    answers({ ...BASE, health: "build_tree" });
    await opened();
    expect(await screen.findByText(/recién compilada/)).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Reparar" })).toBeNull();
    expect(screen.getByText(/si mueves o limpias la carpeta/)).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "Registrar esta copia igualmente" }));
    expect(invoke).toHaveBeenCalledWith("system_register_anyway");
  });

  /// Launch Services registers bundles: on a Mac the build-tree notice has nothing to offer.
  it("offers a build tree no registration on a Mac", async () => {
    Object.defineProperty(navigator, "platform", { value: "MacIntel", configurable: true });
    try {
      answers({ ...BASE, health: "build_tree" });
      await opened();
      expect(await screen.findByText(/fuera de un paquete/)).toBeInTheDocument();
      expect(screen.queryByRole("button", { name: "Registrar esta copia igualmente" })).toBeNull();
    } finally {
      Object.defineProperty(navigator, "platform", { value: "", configurable: true });
    }
  });

  /// A path that has to wrap does so after a separator, never in the middle of a file name.
  it("wraps the registered path at its separators, not inside a name", async () => {
    answers({
      ...BASE,
      health: "stale",
      registered_path: String.raw`C:\Users\Mario\AppData\Local\Programs\LinkUnbound\linkunbound-shell.exe`,
    });
    await opened();
    const shown = await screen.findByText(/Windows ejecutaría/);
    expect(shown.textContent).toBe(
      String.raw`Windows ejecutaría: C:\Users\Mario\AppData\Local\Programs\LinkUnbound\linkunbound-shell.exe`,
    );
    const pieces = Array.from(shown.querySelectorAll("span")).map((span) => span.textContent ?? "");
    expect(pieces.at(-1)).toBe("linkunbound-shell.exe");
    expect(pieces.every((piece) => !/[\\/]/.test(piece.slice(0, -1)))).toBe(true);
    expect(shown.querySelectorAll("wbr")).toHaveLength(pieces.length - 1);
  });

  it("says nothing about the handler when it is healthy", async () => {
    await opened();
    await screen.findByText(/recibe los enlaces/);
    expect(screen.queryByText(/no está recibiendo los enlaces/)).toBeNull();
  });

  /// The complaint that started the project: explaining it was portable even
  /// though intercepting the channel is not.
  it("explains the Edge channel only on a machine that has Edge", async () => {
    answers({ ...BASE, edge_installed: true });
    await opened();
    expect(await screen.findByText(/saltándose el navegador/)).toBeInTheDocument();
  });

  /// Read once, as in 1.x: the button writes the flag back with the rest of the preferences
  /// untouched, and the section does not come back on the next visit.
  it("stops explaining Edge once the person says they understood", async () => {
    answers({ ...BASE, edge_installed: true });
    await opened();
    await userEvent.click(await screen.findByRole("button", { name: /Entendido/ }));
    expect(invoke).toHaveBeenCalledWith("prefs_set", {
      prefs: { ...PREFS.prefs, edge_warning_dismissed: true },
    });
    expect(screen.queryByText(/saltándose el navegador/)).toBeNull();

    cleanup();
    answers(
      { ...BASE, edge_installed: true },
      {
        prefs_get: () =>
          Promise.resolve({ ...PREFS, prefs: { ...PREFS.prefs, edge_warning_dismissed: true } }),
      },
    );
    await opened();
    await screen.findByText(/recibe los enlaces/);
    expect(screen.queryByText(/saltándose el navegador/)).toBeNull();
  });

  it("says nothing about Edge when Edge is not installed", async () => {
    await opened();
    await screen.findByText(/recibe los enlaces/);
    expect(screen.queryByText(/saltándose el navegador/)).toBeNull();
  });

  it("lets the registration be turned off", async () => {
    await opened();
    await userEvent.click(await screen.findByRole("switch", { name: "Ofrecerse como navegador" }));
    expect(invoke).toHaveBeenCalledWith("system_set_registered", { enabled: false });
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

  it("shows the reason when the system refuses the change", async () => {
    answers(BASE, {
      system_set_registered: () => Promise.reject("the registry refused the write"),
    });
    await opened();
    await userEvent.click(await screen.findByRole("switch", { name: "Ofrecerse como navegador" }));
    expect(await screen.findByText(/registry refused/)).toBeInTheDocument();
  });

  describe("on a Mac", () => {
    beforeEach(() => {
      Object.defineProperty(navigator, "platform", { value: "MacIntel", configurable: true });
    });
    afterEach(() => {
      Object.defineProperty(navigator, "platform", { value: "", configurable: true });
    });

    it("offers to become the default, which macOS confirms with its own prompt", async () => {
      answers({ ...BASE, is_default: false });
      await opened();
      expect(await screen.findByText(/macOS todavía no envía/)).toBeInTheDocument();
      await userEvent.click(screen.getByRole("button", { name: "Elegir tabear" }));
      expect(invoke).toHaveBeenCalledWith("system_set_registered", { enabled: true });
      expect(screen.queryByRole("switch", { name: "Ofrecerse como navegador" })).toBeNull();
    });

    it("sends to System Settings as the second way, never as the first", async () => {
      answers({ ...BASE, is_default: false });
      await opened();
      await userEvent.click(
        await screen.findByRole("button", { name: "Abrir Ajustes del Sistema" }),
      );
      expect(invoke).toHaveBeenCalledWith("system_open_default_apps");
    });

    it("offers nothing to press once the links already arrive here", async () => {
      await opened();
      await screen.findByText(/recibe los enlaces/);
      expect(screen.queryByRole("button", { name: "Elegir tabear" })).toBeNull();
      expect(screen.queryByRole("button", { name: "Abrir Ajustes del Sistema" })).toBeNull();
    });

    it("says the prompt was declined in the reader's words", async () => {
      answers(
        { ...BASE, is_default: false },
        {
          system_set_registered: () => Promise.reject("defaultDeclined"),
        },
      );
      await opened();
      await userEvent.click(await screen.findByRole("button", { name: "Elegir tabear" }));
      expect(await screen.findByText(/Rechazaste el cambio/)).toBeInTheDocument();
    });

    it("names the login items pane rather than a Windows one", async () => {
      answers({ ...BASE, starts_with_system: false, startup_is_ours: false });
      await opened();
      await go("Aplicación");
      expect(await screen.findByText(/Ítems de inicio/)).toBeInTheDocument();
    });

    it("offers to remove a 1.x still installed, and says where it is", async () => {
      answers(BASE, {
        system_legacy: () =>
          Promise.resolve({ path: "/Applications/LinkUnbound.app", version: "1.4.0" }),
      });
      await opened();
      expect(await screen.findByText(/LinkUnbound 1\.4\.0 instalado/)).toBeInTheDocument();
      expect(screen.getByText(/Applications/)).toBeInTheDocument();
      await userEvent.click(screen.getByRole("button", { name: "Quitar la versión anterior" }));
      await waitFor(() => expect(invoke).toHaveBeenCalledWith("system_retire_legacy"));
      expect(await screen.findByText(/está en la papelera/)).toBeInTheDocument();
    });

    it("sends to Finder when the trash refuses the old copy", async () => {
      answers(BASE, {
        system_legacy: () =>
          Promise.resolve({ path: "/Applications/LinkUnbound.app", version: "1.4.0" }),
        system_retire_legacy: () => Promise.reject("no permission"),
      });
      await opened();
      await userEvent.click(
        await screen.findByRole("button", { name: "Quitar la versión anterior" }),
      );
      await userEvent.click(await screen.findByRole("button", { name: "Mostrarla en el Finder" }));
      expect(invoke).toHaveBeenCalledWith("system_reveal_legacy");
    });

    it("asks a Homebrew copy under the old name to reinstall the cask", async () => {
      answers(BASE, { bundle_reinstall: () => Promise.resolve("tabear") });
      await opened();
      expect(
        await screen.findByText("Tabear sigue con su nombre anterior en Aplicaciones"),
      ).toBeInTheDocument();
      expect(screen.getByText(/brew reinstall --cask tabear/)).toBeInTheDocument();
    });

    it("names the beta cask for a beta copy", async () => {
      answers(BASE, { bundle_reinstall: () => Promise.resolve("tabear-beta") });
      await opened();
      expect(await screen.findByText(/brew reinstall --cask tabear-beta/)).toBeInTheDocument();
    });

    it("shows no reinstall notice for a copy already named tabear", async () => {
      answers(BASE);
      await opened();
      await screen.findByText(/recibe los enlaces/);
      expect(invoke).toHaveBeenCalledWith("bundle_reinstall");
      expect(screen.queryByText(/brew reinstall/)).toBeNull();
    });

    it("hides the reinstall notice on Ahora no", async () => {
      answers(BASE, { bundle_reinstall: () => Promise.resolve("tabear") });
      await opened();
      await screen.findByText(/brew reinstall --cask tabear/);
      await userEvent.click(screen.getByRole("button", { name: "Ahora no" }));
      expect(screen.queryByText(/brew reinstall/)).toBeNull();
    });

    it("says nothing about 1.x when there is none installed", async () => {
      answers(BASE);
      await opened();
      await screen.findByText(/recibe los enlaces/);
      expect(screen.queryByText(/instalado/)).toBeNull();
    });
  });

  it("never asks about the Homebrew name off macOS", async () => {
    answers(BASE, { bundle_reinstall: () => Promise.resolve("tabear") });
    await opened();
    await screen.findByRole("heading", { name: "Predeterminadas" });
    expect(invoke).not.toHaveBeenCalledWith("bundle_reinstall");
    expect(screen.queryByText(/brew reinstall/)).toBeNull();
  });

  it("never offers to remove 1.x on Windows", async () => {
    answers(BASE, {
      system_legacy: () => Promise.resolve({ path: "C:/x/LinkUnbound.exe", version: "1.4.0" }),
    });
    await opened();
    await screen.findByRole("heading", { name: "Predeterminadas" });
    expect(invoke).not.toHaveBeenCalledWith("system_legacy");
  });

  it("counts the associations it holds against the ones a browser is asked to carry", async () => {
    answers({
      ...BASE,
      is_default: false,
      associations: [
        { scheme: "http", held: true, owner: null, optional: false },
        { scheme: "https", held: false, owner: null, optional: false },
        { scheme: ".htm", held: false, owner: null, optional: false },
      ],
    });
    await opened();
    expect(await screen.findByText("1 de 3 asociaciones")).toBeInTheDocument();
    expect(screen.getByText(/todavía no envía/)).toBeInTheDocument();
  });

  it("leaves the optional associations out of both numbers", async () => {
    answers({
      ...BASE,
      is_default: false,
      associations: [
        { scheme: "http", held: true, owner: null, optional: false },
        { scheme: "https", held: false, owner: null, optional: false },
        { scheme: ".pdf", held: true, owner: null, optional: true },
        { scheme: ".svg", held: true, owner: null, optional: true },
        { scheme: ".xml", held: false, owner: null, optional: true },
        { scheme: ".webp", held: false, owner: null, optional: true },
      ],
    });
    await opened();
    expect(await screen.findByText("1 de 2 asociaciones")).toBeInTheDocument();
  });

  it("says nothing about the links while the backend has not answered", async () => {
    answers(BASE, { system_state: () => new Promise(() => {}) });
    await opened();
    expect(await screen.findByRole("heading", { name: "Predeterminadas" })).toBeInTheDocument();
    expect(screen.getByText("0 de 0 asociaciones")).toBeInTheDocument();
    expect(screen.getByText(/todavía no envía/)).toBeInTheDocument();
    expect(screen.queryByText(/no está recibiendo/)).toBeNull();
  });

  it("keeps what it knew when an action answers with nothing", async () => {
    answers(
      { ...BASE, is_default: false },
      { system_open_default_apps: () => Promise.resolve(null) },
    );
    await opened();
    await userEvent.click(await screen.findByRole("button", { name: "Elegir tabear" }));
    await waitFor(() => expect(invoke).toHaveBeenCalledWith("system_open_default_apps"));
    expect(screen.getByText(/todavía no envía/)).toBeInTheDocument();
    expect(screen.queryByText(/Algo salió mal/)).toBeNull();
  });

  it("clears the last complaint the moment another action is tried", async () => {
    let refuse = true;
    answers(BASE, {
      system_set_registered: () =>
        refuse ? Promise.reject("the registry refused the write") : Promise.resolve(BASE),
    });
    await opened();
    await userEvent.click(await screen.findByRole("switch", { name: "Ofrecerse como navegador" }));
    expect(await screen.findByText(/registry refused/)).toBeInTheDocument();
    refuse = false;
    await userEvent.click(screen.getByRole("switch", { name: "Ofrecerse como navegador" }));
    await waitFor(() => expect(screen.queryByText(/registry refused/)).toBeNull());
  });

  it("repairs a registration that points at another copy", async () => {
    answers({
      ...BASE,
      health: "stale",
      registered_path: String.raw`C:\Other\linkunbound-shell.exe`,
    });
    await opened();
    await userEvent.click(await screen.findByRole("button", { name: "Reparar" }));
    expect(invoke).toHaveBeenCalledWith("system_repair");
  });

  /// Nothing here can bring back a binary the install left out; the release page can — opened in
  /// some other browser, since the default one is the resident that is missing.
  it("sends a copy without its resident to the download, not to a repair", async () => {
    answers({ ...BASE, health: "no_resident" });
    await opened();
    expect(await screen.findByText(/Falta el programa/)).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Reparar" })).toBeNull();
    await userEvent.click(screen.getByRole("button", { name: "Descargar de nuevo" }));
    expect(invoke).toHaveBeenCalledWith("system_open_elsewhere", {
      url: "https://github.com/rgdevment/LinkUnbound/releases/latest",
    });
    expect(invoke).not.toHaveBeenCalledWith("system_repair", expect.anything());
  });

  it("warns a copy running from the disk image, and offers no repair", async () => {
    answers({ ...BASE, health: "mounted" });
    await opened();
    expect(await screen.findByText(/imagen de disco/)).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Reparar" })).toBeNull();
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
      ["Acerca de", "Tabear"],
      ["Predeterminadas", "Predeterminadas"],
    ]) {
      await go(name);
      expect(await screen.findByRole("heading", { name: heading })).toBeInTheDocument();
      expect(screen.getByRole("button", { name })).toHaveAttribute("aria-current", "page");
      expect(screen.getAllByRole("button", { current: "page" })).toHaveLength(1);
    }
  });

  it("shows one section at a time", async () => {
    answers(BASE, { browsers_list: () => Promise.resolve([]) });
    await opened();
    expect(await screen.findByText("Navegador predeterminado")).toBeInTheDocument();
    expect(screen.queryByText(/Todavía no hay ninguna regla/)).toBeNull();
    await go("Reglas");
    expect(await screen.findByText(/Todavía no hay ninguna regla/)).toBeInTheDocument();
    expect(screen.queryByText("Navegador predeterminado")).toBeNull();
    await go("Acerca de");
    expect(await screen.findByText(/Estás en la última versión/)).toBeInTheDocument();
    expect(screen.queryByText(/Todavía no hay ninguna regla/)).toBeNull();
  });

  it("names no path when the registration names none", async () => {
    answers({ ...BASE, health: "stale", registered_path: null });
    await opened();
    expect(await screen.findByText(/apunta a otra copia/)).toBeInTheDocument();
    expect(screen.queryByText(/ejecutaría/)).toBeNull();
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
