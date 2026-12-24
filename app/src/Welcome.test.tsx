import { act, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { comeBackByTheDock } from "./tests/window";
import Welcome from "./Welcome";

const invoke = vi.fn();
vi.mock("@tauri-apps/api/event", async () => (await import("./tests/window")).events);
vi.mock("@tauri-apps/api/core", () => ({ invoke: (...a: unknown[]) => invoke(...a) }));

const ELSEWHERE = {
  registered: true,
  is_default: false,
  associations: [],
  starts_with_system: true,
  startup_is_ours: true,
  health: "not_registered",
  registered_path: null,
  edge_installed: false,
};
const PREFS = { language: "es", prefs: { shortcut: "Alt+Shift+L" } };

function answers(overrides: Record<string, () => Promise<unknown>> = {}) {
  invoke.mockImplementation((cmd: string) => {
    if (cmd in overrides) return overrides[cmd]();
    if (cmd === "prefs_get") return Promise.resolve(PREFS);
    if (cmd === "system_state") return Promise.resolve(ELSEWHERE);
    if (cmd === "system_is_default") return Promise.resolve(false);
    if (cmd === "welcome_tried") return Promise.resolve(false);
    return Promise.resolve(null);
  });
}

async function press(name: string | RegExp) {
  await userEvent.click(await screen.findByRole("button", { name }));
}

describe("welcome", () => {
  beforeEach(() => {
    invoke.mockReset();
    answers();
  });
  afterEach(() => {
    vi.useRealTimers();
  });

  it("reads the language again on coming back by the Dock", async () => {
    render(<Welcome />);
    expect(await screen.findByRole("button", { name: "Comenzar" })).toBeInTheDocument();
    answers({ prefs_get: () => Promise.resolve({ ...PREFS, language: "en" }) });
    await comeBackByTheDock();
    expect(await screen.findByRole("button", { name: "Get started" })).toBeInTheDocument();
  });

  /// The language is picked in the Settings window, which tells this one nothing.
  it("speaks the language picked elsewhere once it is looked at again", async () => {
    render(<Welcome />);
    expect(await screen.findByRole("button", { name: "Comenzar" })).toBeInTheDocument();

    answers({ prefs_get: () => Promise.resolve({ ...PREFS, language: "en" }) });
    act(() => {
      window.dispatchEvent(new Event("focus"));
    });

    expect(await screen.findByRole("button", { name: "Get started" })).toBeInTheDocument();
    await waitFor(() => expect(document.documentElement.lang).toBe("en"));
  });

  it("greets, then asks for the links, then lets the picker be tried", async () => {
    render(<Welcome />);
    expect(
      await screen.findByRole("heading", { name: "Tú eliges dónde se abre cada enlace" }),
    ).toBeInTheDocument();
    await press("Comenzar");
    expect(
      screen.getByRole("heading", { name: "Que los enlaces lleguen a TaBear" }),
    ).toBeInTheDocument();
    await press("Ahora no");
    expect(
      screen.getByRole("heading", { name: "Así se ve cada vez que abras un enlace" }),
    ).toBeInTheDocument();
    expect(screen.getByText(/se abrirá en tu navegador de siempre/)).toBeInTheDocument();
  });

  it("leaves out the links step for someone who already chose LinkUnbound", async () => {
    answers({ system_is_default: () => Promise.resolve(true) });
    render(<Welcome />);
    await press("Comenzar");
    expect(
      screen.getByRole("heading", { name: "Así se ve cada vez que abras un enlace" }),
    ).toBeInTheDocument();
    expect(screen.queryByText(/navegador de siempre/)).toBeNull();
  });

  it("closes, and so counts as seen, whether skipped or finished", async () => {
    render(<Welcome />);
    await press("Omitir");
    expect(invoke).toHaveBeenCalledWith("welcome_close");
  });

  /// Windows answers in a window of its own, so the step keeps asking and moves on by itself.
  it("waits for Windows and moves on once the links arrive", async () => {
    render(<Welcome />);
    await press("Comenzar");
    await press("Elegir TaBear");
    expect(await screen.findByText("Esperando a Windows…")).toBeInTheDocument();
    expect(invoke).toHaveBeenCalledWith("system_open_default_apps");

    answers({ system_is_default: () => Promise.resolve(true) });
    expect(
      await screen.findByText("¡Listo! TaBear ya recibe tus enlaces", {}, { timeout: 2000 }),
    ).toBeInTheDocument();
    const steps = screen.getAllByRole("listitem");
    expect(steps).toHaveLength(3);
    for (const step of steps) expect(step.lastElementChild).toHaveClass("text-mut");
    expect(steps[0].parentElement?.className).not.toContain("opacity");
    expect(
      await screen.findByRole(
        "heading",
        { name: "Así se ve cada vez que abras un enlace" },
        { timeout: 3000 },
      ),
    ).toBeInTheDocument();
  });

  it("says in the reader's words why the choice did not go through", async () => {
    answers({
      system_state: () => Promise.resolve({ ...ELSEWHERE, registered: false }),
      system_set_registered: () => Promise.reject("packagedRegistration"),
    });
    render(<Welcome />);
    await press("Comenzar");
    await press("Elegir TaBear");
    expect(await screen.findByRole("alert")).toHaveTextContent(/Microsoft Store/);
    expect(invoke).not.toHaveBeenCalledWith("system_open_default_apps");
  });

  /// The picker runs in another process; only what it leaves behind says it was used.
  it("waits for the picker before saying the test link worked", async () => {
    answers({ system_is_default: () => Promise.resolve(true) });
    render(<Welcome />);
    await press("Comenzar");
    await press(/rgdevment\.dev/);
    expect(invoke).toHaveBeenCalledWith("welcome_try");
    expect(await screen.findByText(/Esperando a que elijas/)).toBeInTheDocument();
    expect(screen.queryByText(/Eso es/)).toBeNull();

    answers({
      system_is_default: () => Promise.resolve(true),
      welcome_tried: () => Promise.resolve(true),
    });
    expect(await screen.findByText(/Eso es/, {}, { timeout: 2000 })).toBeInTheDocument();
    expect(screen.getByText(/Alt\+Shift\+L/)).toBeInTheDocument();
    await press("Terminar");
    expect(invoke).toHaveBeenCalledWith("welcome_close");
  });

  it("does not wait for a picker that a link to the usual browser never reaches", async () => {
    render(<Welcome />);
    await press("Comenzar");
    await press("Ahora no");
    await press(/rgdevment\.dev/);
    await waitFor(() => expect(invoke).toHaveBeenCalledWith("welcome_try"));
    expect(screen.getByText(/se abrirá en tu navegador de siempre/)).toBeInTheDocument();
    expect(screen.queryByText(/Esperando a que elijas/)).toBeNull();
  });

  it("still offers the links step when the system could not be asked", async () => {
    answers({ system_is_default: () => Promise.reject("unreadable") });
    render(<Welcome />);
    await press("Comenzar");
    expect(await screen.findByRole("button", { name: "Elegir TaBear" })).toBeInTheDocument();
  });

  it("closes with Escape", async () => {
    render(<Welcome />);
    await screen.findByRole("button", { name: "Comenzar" });
    await act(async () => {
      await userEvent.keyboard("{Escape}");
    });
    await waitFor(() => expect(invoke).toHaveBeenCalledWith("welcome_close"));
  });

  describe("on Linux", () => {
    let was: string;
    beforeEach(() => {
      was = navigator.platform;
      Object.defineProperty(navigator, "platform", { value: "Linux x86_64", configurable: true });
    });
    afterEach(() => {
      Object.defineProperty(navigator, "platform", { value: was, configurable: true });
    });

    const taken = () => Promise.resolve({ ...ELSEWHERE, is_default: true });

    it.each([
      {
        language: "es",
        start: "Comenzar",
        steps: [
          "Presiona «Elegir TaBear»",
          "Se fija al instante, sin diálogos, y seguimos solos",
          "Si tu escritorio no lo permite, elige TaBear como navegador web en su configuración y presiona el botón otra vez",
        ],
        opens: /Abrimos la configuración/,
      },
      {
        language: "en",
        start: "Get started",
        steps: [
          "Press «Choose TaBear»",
          "It is set at once, with no dialogs, and we carry on by ourselves",
          "If your desktop does not allow it, choose TaBear as the web browser in its settings and press the button again",
        ],
        opens: /We open .*settings/i,
      },
    ])("tells the three steps of choosing by the app in $language", async (said) => {
      answers({ prefs_get: () => Promise.resolve({ ...PREFS, language: said.language }) });
      render(<Welcome />);
      await press(said.start);
      const steps = screen.getAllByRole("listitem");
      expect(steps.map((step) => step.lastElementChild?.textContent)).toEqual(said.steps);
      for (const step of steps) expect(step).not.toHaveTextContent(said.opens);
    });

    it("is done as soon as the choice is written, with no panel to open", async () => {
      answers({ system_set_registered: taken });
      render(<Welcome />);
      await press("Comenzar");
      await press("Elegir TaBear");
      expect(await screen.findByText("¡Listo! TaBear ya recibe tus enlaces")).toBeInTheDocument();
      expect(invoke).toHaveBeenCalledWith("system_set_registered", { enabled: true });
      expect(invoke).not.toHaveBeenCalledWith("system_open_default_apps");
    });

    it("keeps the third step in sight when the desktop does not answer, and tries again", async () => {
      answers({ system_set_registered: () => Promise.reject("defaultNoAnswer") });
      render(<Welcome />);
      await press("Comenzar");
      await press("Elegir TaBear");
      expect(await screen.findByRole("alert")).toHaveTextContent(
        "El sistema no confirmó el cambio; vuelve a intentarlo",
      );
      expect(screen.getByText(/Si tu escritorio no lo permite/)).toBeVisible();

      answers({ system_set_registered: taken });
      await press("Elegir TaBear");
      expect(await screen.findByText("¡Listo! TaBear ya recibe tus enlaces")).toBeInTheDocument();
      expect(screen.queryByRole("alert")).toBeNull();
    });
  });
});
