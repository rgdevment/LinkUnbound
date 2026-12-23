import { act, fireEvent, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import Application from "./Application";

const invoke = vi.fn();
vi.mock("@tauri-apps/api/core", () => ({
  invoke: (...a: unknown[]) => invoke(...a),
}));

/// As if `locales/pt-BR/` had been dropped in: the selector learns of it from the files alone.
vi.mock("../i18n", async (original) => {
  const real = await original<typeof import("../i18n")>();
  const samples = real.cataloguesFrom(
    import.meta.glob(["../tests/locales/pt-BR/meta.json", "../tests/locales/pt-BR/app/*.json"], {
      import: "default",
      eager: true,
    }),
  );
  return { ...real, CATALOGUES: { ...real.CATALOGUES, ...samples } };
});

const PREFS = {
  schema_version: 1,
  locale: "system" as "system" | "spanish" | "english",
  language: undefined as string | undefined,
  shortcut: "Alt+Shift+L" as string | null,
  notify_on_rule: true,
  looks_for_updates: true,
};

function answers(
  prefs = PREFS,
  held: string | null = "Alt+Shift+L",
  fail?: string,
  installsHere = true,
  waits: string | null = null,
) {
  invoke.mockImplementation((cmd: string) => {
    if (cmd === "prefs_set" && fail) return Promise.reject(fail);
    return Promise.resolve({
      prefs,
      shortcut_held: held,
      shortcut_waits: waits,
      installs_here: installsHere,
    });
  });
}

function waiting(waits: string, held: string | null = null) {
  answers(PREFS, held, undefined, true, waits);
}

function mount() {
  render(<Application startsWithSystem startupIsOurs onSystem={() => {}} onLanguage={() => {}} />);
}

describe("on a Mac", () => {
  beforeEach(() => {
    invoke.mockReset();
    answers();
    Object.defineProperty(navigator, "platform", {
      value: "MacIntel",
      configurable: true,
    });
  });
  afterEach(() => {
    Object.defineProperty(navigator, "platform", {
      value: "",
      configurable: true,
    });
  });

  /// The menu bar icon is the only way back to the picker once the Dock icon is gone with it,
  /// so a Mac never offers to hide it.
  it("never offers to hide the menu bar icon", async () => {
    mount();
    await screen.findByRole("combobox", { name: "Idioma de la aplicación" });
    expect(screen.queryByRole("switch", { name: "Ocultar el icono de la bandeja" })).toBeNull();
  });
});

describe("application settings", () => {
  beforeEach(() => {
    invoke.mockReset();
    answers();
  });

  /// The other tests assert the payload, not what the control ends up showing.
  it("marks the option that is actually in force", async () => {
    answers({ ...PREFS, language: "pt-BR" });
    mount();
    const language = await screen.findByRole("combobox", {
      name: "Idioma de la aplicación",
    });
    expect(language).toHaveValue("pt-BR");
  });

  it("lists every language file by its own name, after the system's", async () => {
    mount();
    const language = await screen.findByRole("combobox", {
      name: "Idioma de la aplicación",
    });
    const options = within(language).getAllByRole("option");
    expect(options.map((o) => o.textContent)).toEqual([
      "Automático",
      "English",
      "Español",
      "Português (Brasil)",
    ]);
    expect(options.map((o) => o.getAttribute("value"))).toEqual(["system", "en", "es", "pt-BR"]);
    expect(options[3]).toHaveAttribute("lang", "pt-BR");
  });

  it.each([
    [{ locale: "english" as const }, "en"],
    [{ locale: "spanish" as const }, "es"],
    [{ locale: "spanish" as const, language: "fr" }, "system"],
    [{ locale: "english" as const, language: "system" }, "system"],
  ])("reads %j as %s", async (stored, expected) => {
    answers({ ...PREFS, ...stored });
    mount();
    expect(await screen.findByRole("combobox", { name: "Idioma de la aplicación" })).toHaveValue(
      expected,
    );
  });

  it("saves the code of the language picked, and leaves locale to the backend", async () => {
    mount();
    const language = await screen.findByRole("combobox", {
      name: "Idioma de la aplicación",
    });
    await userEvent.selectOptions(language, "pt-BR");
    expect(invoke).toHaveBeenLastCalledWith("prefs_set", {
      prefs: { ...PREFS, language: "pt-BR" },
    });
  });

  /// Said out loud, or an old `locale` would still decide.
  it("saves the system's language as system", async () => {
    answers({ ...PREFS, locale: "english" });
    mount();
    await userEvent.selectOptions(
      await screen.findByRole("combobox", { name: "Idioma de la aplicación" }),
      "system",
    );
    expect(invoke).toHaveBeenLastCalledWith("prefs_set", {
      prefs: { ...PREFS, locale: "english", language: "system" },
    });
  });

  it("keeps what was saved when something else changes", async () => {
    answers({ ...PREFS, locale: "english", language: "en" });
    mount();
    await userEvent.click(
      await screen.findByRole("switch", {
        name: "Buscar versiones nuevas en segundo plano",
      }),
    );
    expect(invoke).toHaveBeenCalledWith("prefs_set", {
      prefs: {
        ...PREFS,
        locale: "english",
        language: "en",
        looks_for_updates: false,
      },
    });
  });

  /// The resident asks the feed on its own; the switch is the one way to say not to, and it has
  /// to read back what is in force.
  it("lets the background look for releases be turned off", async () => {
    mount();
    const look = await screen.findByRole("switch", {
      name: "Buscar versiones nuevas en segundo plano",
    });
    expect(look).toBeChecked();
    await userEvent.click(look);
    expect(invoke).toHaveBeenCalledWith("prefs_set", {
      prefs: { ...PREFS, looks_for_updates: false },
    });
  });

  it("lets updates install on their own, and says so to the backend", async () => {
    mount();
    const automatic = await screen.findByRole("switch", {
      name: "Instalar las actualizaciones solas",
    });
    expect(automatic).not.toBeChecked();
    await userEvent.click(automatic);
    expect(invoke).toHaveBeenCalledWith("updates_automatically_set", {
      on: true,
    });
  });

  it("does not offer to install on its own where the copy cannot replace itself", async () => {
    answers(PREFS, "Alt+Shift+L", undefined, false);
    mount();
    await screen.findByRole("switch", {
      name: "Buscar versiones nuevas en segundo plano",
    });
    expect(
      screen.queryByRole("switch", {
        name: "Instalar las actualizaciones solas",
      }),
    ).toBeNull();
  });

  it("disables installing on its own while the look for releases is off", async () => {
    answers({ ...PREFS, looks_for_updates: false });
    mount();
    expect(
      await screen.findByRole("switch", {
        name: "Instalar las actualizaciones solas",
      }),
    ).toBeDisabled();
  });

  it("captures a combination from the physical keys, not the printed ones", async () => {
    mount();
    const button = await screen.findByRole("button", { name: "Alt+Shift+L" });
    await userEvent.click(button);
    fireEvent.keyDown(button, { code: "KeyB", ctrlKey: true, altKey: true });
    expect(invoke).toHaveBeenCalledWith("prefs_set", {
      prefs: { ...PREFS, shortcut: "Control+Alt+B" },
    });
  });

  /// A lone letter would swallow every B the user types anywhere else.
  it.each([
    ["{Tab}", "Quitar"],
    ["{Shift>}{Tab}{/Shift}", "Iniciar con el sistema"],
    ["{Escape}", "Alt+Shift+L"],
  ])("leaves the capture with %s, changing nothing", async (keys, next) => {
    const user = userEvent.setup();
    mount();
    const button = await screen.findByRole("button", { name: "Alt+Shift+L" });
    button.focus();
    await user.keyboard("{Enter}");
    expect(button).not.toHaveTextContent("Alt+Shift+L");
    await user.keyboard(keys);
    expect(button).toHaveTextContent("Alt+Shift+L");
    expect(document.activeElement).toHaveAccessibleName(next);
    expect(invoke).not.toHaveBeenCalledWith("prefs_set", expect.anything());
  });

  it("still takes a combination that has Tab in it", async () => {
    mount();
    const button = await screen.findByRole("button", { name: "Alt+Shift+L" });
    fireEvent.click(button);
    fireEvent.keyDown(button, { key: "Tab", code: "Tab", ctrlKey: true, altKey: true });
    expect(invoke).toHaveBeenCalledWith("prefs_set", {
      prefs: { ...PREFS, shortcut: "Control+Alt+Tab" },
    });
  });

  it("refuses a capture that carries no modifier", async () => {
    mount();
    const button = await screen.findByRole("button", { name: "Alt+Shift+L" });
    await userEvent.click(button);
    fireEvent.keyDown(button, { code: "KeyB" });
    expect(invoke).not.toHaveBeenCalledWith("prefs_set", expect.anything());
  });

  it("takes a function key on its own", async () => {
    mount();
    const button = await screen.findByRole("button", { name: "Alt+Shift+L" });
    await userEvent.click(button);
    fireEvent.keyDown(button, { code: "F9" });
    expect(invoke).toHaveBeenCalledWith("prefs_set", {
      prefs: { ...PREFS, shortcut: "F9" },
    });
  });

  it("says when another application already holds the combination", async () => {
    answers(PREFS, null);
    mount();
    expect(await screen.findByText(/Otra aplicación ya usa/)).toBeInTheDocument();
  });

  it("surfaces the backend refusal rather than looking like it worked", async () => {
    answers(PREFS, "Alt+Shift+L", "the file could not be written");
    mount();
    await userEvent.selectOptions(
      await screen.findByRole("combobox", { name: "Idioma de la aplicación" }),
      "en",
    );
    expect(await screen.findByText(/could not be written/)).toBeInTheDocument();
  });

  it("turns the shortcut off when it is removed", async () => {
    mount();
    await userEvent.click(await screen.findByRole("button", { name: "Quitar" }));
    expect(invoke).toHaveBeenCalledWith("prefs_set", {
      prefs: { ...PREFS, shortcut: null },
    });
  });

  it("asks again after a change of combination, once the resident has claimed it", async () => {
    vi.useFakeTimers();
    try {
      answers(PREFS, "Alt+Shift+L");
      mount();
      const button = await vi.waitFor(() => screen.getByRole("button", { name: "Alt+Shift+L" }));

      answers({ ...PREFS, shortcut: "Control+Alt+B" }, null);
      fireEvent.click(button);
      fireEvent.keyDown(button, { code: "KeyB", ctrlKey: true, altKey: true });
      await vi.waitFor(() =>
        expect(invoke).toHaveBeenCalledWith("prefs_set", {
          prefs: { ...PREFS, shortcut: "Control+Alt+B" },
        }),
      );
      invoke.mockClear();

      await vi.advanceTimersByTimeAsync(1500);
      expect(invoke).toHaveBeenCalledWith("prefs_get");
      await vi.waitFor(() => expect(screen.getByText(/Otra aplicación ya usa/)).toBeTruthy());
    } finally {
      vi.useRealTimers();
    }
  });

  /// Until the resident catches up, the file still names the old combination: it is not news.
  it("shows the new combination while the resident has not claimed it yet", async () => {
    vi.useFakeTimers();
    try {
      mount();
      const button = await vi.waitFor(() => screen.getByRole("button", { name: "Alt+Shift+L" }));
      answers({ ...PREFS, shortcut: "Control+Alt+B" }, "Alt+Shift+L");
      fireEvent.click(button);
      fireEvent.keyDown(button, { code: "KeyB", ctrlKey: true, altKey: true });
      await vi.waitFor(() => screen.getByRole("button", { name: "Control+Alt+B" }));
      expect(screen.queryByText(/lo dejó como/)).toBeNull();
      answers({ ...PREFS, shortcut: "Control+Alt+B" }, "Control+Alt+B");
      await vi.advanceTimersByTimeAsync(1500);
      expect(screen.getByRole("button", { name: "Control+Alt+B" })).toBeTruthy();
      expect(screen.queryByText(/lo dejó como/)).toBeNull();
    } finally {
      vi.useRealTimers();
    }
  });

  it("shows what the desktop holds when it took another key", async () => {
    answers(PREFS, "ALT+SHIFT+l");
    mount();
    expect(await screen.findByRole("button", { name: "ALT+SHIFT+l" })).toBeInTheDocument();
    expect(screen.getByText("Tu escritorio lo dejó como ALT+SHIFT+l")).toBeInTheDocument();
  });

  it("offers to confirm a shortcut the desktop has not confirmed yet", async () => {
    waiting("needsConfirmation");
    mount();
    expect(await screen.findByText(/Falta confirmar el atajo/)).toBeInTheDocument();
    expect(screen.queryByText(/Otra aplicación ya usa/)).toBeNull();
    await userEvent.click(screen.getByRole("button", { name: "Confirmar" }));
    expect(invoke).toHaveBeenCalledWith("prefs_shortcut_confirm");
  });

  it("offers to try again once the person said no", async () => {
    waiting("refused");
    mount();
    expect(await screen.findByText("No se activó el atajo")).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "Intentar de nuevo" }));
    expect(invoke).toHaveBeenCalledWith("prefs_shortcut_confirm");
  });

  it("says the shortcut got disconnected and offers to reconnect it", async () => {
    waiting("lost");
    mount();
    expect(
      await screen.findByText("El atajo se desconectó y ya no abre TaBear"),
    ).toBeInTheDocument();
    expect(screen.queryByText(/Presiona el botón/)).toBeNull();
    await userEvent.click(screen.getByRole("button", { name: "Reconectar" }));
    expect(invoke).toHaveBeenCalledWith("prefs_shortcut_confirm");
  });

  it("drops the lost note once the resident answers held after a reconnect", async () => {
    vi.useFakeTimers();
    try {
      waiting("lost");
      mount();
      const reconnect = await vi.waitFor(() => screen.getByRole("button", { name: "Reconectar" }));
      expect(screen.getByText("El atajo se desconectó y ya no abre TaBear")).toBeTruthy();
      await act(async () => {
        fireEvent.click(reconnect);
      });
      expect(invoke).toHaveBeenCalledWith("prefs_shortcut_confirm");

      answers(PREFS, "Alt+Shift+L");
      await act(() => vi.advanceTimersByTimeAsync(1500));
      expect(screen.queryByText("El atajo se desconectó y ya no abre TaBear")).toBeNull();
      expect(screen.getByText(/Presiona el botón/)).toBeTruthy();
    } finally {
      vi.useRealTimers();
    }
  });

  it("reads the shortcut again when the window comes back to the front", async () => {
    mount();
    expect(await screen.findByText(/Presiona el botón/)).toBeInTheDocument();
    waiting("lost");
    await act(async () => {
      window.dispatchEvent(new Event("focus"));
    });
    expect(
      await screen.findByText("El atajo se desconectó y ya no abre TaBear"),
    ).toBeInTheDocument();
  });

  it("tells how to make the shortcut by hand where the desktop offers none", async () => {
    const writeText = vi.fn(() => Promise.resolve());
    Object.defineProperty(navigator, "clipboard", {
      value: { writeText },
      configurable: true,
    });
    waiting("unsupported");
    mount();
    expect(await screen.findByText(/no ofrece atajos globales.*linkunbound-shell/)).toBeTruthy();
    expect(screen.getByRole("button", { name: "Alt+Shift+L" })).toBeDisabled();
    await userEvent.click(screen.getByRole("button", { name: "Copiar el comando" }));
    expect(writeText).toHaveBeenCalledWith("linkunbound-shell");
  });

  it("keeps looking for the desktop's answer after asking it, and stops once it holds", async () => {
    vi.useFakeTimers();
    try {
      waiting("needsConfirmation");
      mount();
      const confirm = await vi.waitFor(() => screen.getByRole("button", { name: "Confirmar" }));
      await act(async () => {
        fireEvent.click(confirm);
      });
      await act(() => vi.advanceTimersByTimeAsync(10_000));
      expect(invoke.mock.calls.filter(([cmd]) => cmd === "prefs_get").length).toBeGreaterThan(3);

      answers(PREFS, "Alt+Shift+L");
      await act(() => vi.advanceTimersByTimeAsync(1500));
      expect(screen.getByText(/Presiona el botón/)).toBeTruthy();
      invoke.mockClear();
      await act(() => vi.advanceTimersByTimeAsync(10_000));
      expect(invoke).not.toHaveBeenCalled();
    } finally {
      vi.useRealTimers();
    }
  });
});

describe("what moved to the appearance page", () => {
  beforeEach(() => {
    invoke.mockReset();
    answers();
  });

  it("no longer offers the theme or the picker, but keeps the language", async () => {
    mount();
    await screen.findByRole("combobox", { name: "Idioma de la aplicación" });
    for (const gone of ["Tema", "Estilo", "Dónde aparece"]) {
      expect(screen.queryByRole("group", { name: gone })).toBeNull();
    }
    expect(screen.queryByRole("button", { name: "Vista previa" })).toBeNull();
  });
});

describe("on Linux", () => {
  beforeEach(() => {
    invoke.mockReset();
    answers();
    Object.defineProperty(navigator, "platform", {
      value: "Linux x86_64",
      configurable: true,
    });
  });
  afterEach(() => {
    Object.defineProperty(navigator, "platform", {
      value: "",
      configurable: true,
    });
  });

  it("offers the look for updates but not installing them alone", async () => {
    invoke.mockReset();
    answers(PREFS, "Alt+Shift+L", undefined, false);
    mount();
    await screen.findByRole("combobox", { name: "Idioma de la aplicación" });
    expect(screen.getByText("Actualizaciones")).toBeInTheDocument();
    expect(screen.queryByText("Instalar las actualizaciones solas")).toBeNull();
  });
});

describe("the own update source", () => {
  const settingsOf = (update_source?: string | null) => ({
    prefs: { ...PREFS, update_source },
    shortcut_held: "Alt+Shift+L",
    shortcut_waits: null,
    installs_here: true,
  });

  beforeEach(() => {
    invoke.mockReset();
  });

  it("starts empty with the save button disabled", async () => {
    answers();
    mount();
    const box = await screen.findByRole("textbox", {
      name: "Fuente propia de actualizaciones",
    });
    expect(box).toHaveValue("");
    expect(screen.getByRole("button", { name: "Guardar" })).toBeDisabled();
  });

  it("shows the address already kept", async () => {
    invoke.mockImplementation(() => Promise.resolve(settingsOf("https://mirror.example.org/u/")));
    mount();
    const box = await screen.findByRole("textbox", {
      name: "Fuente propia de actualizaciones",
    });
    expect(box).toHaveValue("https://mirror.example.org/u/");
    expect(screen.getByRole("button", { name: "Guardar" })).toBeDisabled();
  });

  it("saves the trimmed address through update_source_set", async () => {
    invoke.mockImplementation((cmd: string, args?: { source: string | null }) =>
      Promise.resolve(settingsOf(cmd === "update_source_set" ? args?.source : undefined)),
    );
    mount();
    const box = await screen.findByRole("textbox", {
      name: "Fuente propia de actualizaciones",
    });
    await userEvent.type(box, "  https://mirror.example.org/u  ");
    await userEvent.click(screen.getByRole("button", { name: "Guardar" }));
    expect(invoke).toHaveBeenCalledWith("update_source_set", {
      source: "https://mirror.example.org/u",
    });
    expect(screen.getByRole("button", { name: "Guardar" })).toBeDisabled();
  });

  it("sends null when the address is emptied", async () => {
    invoke.mockImplementation((cmd: string, args?: { source: string | null }) =>
      Promise.resolve(
        settingsOf(cmd === "update_source_set" ? args?.source : "https://a.example.org/"),
      ),
    );
    mount();
    const box = await screen.findByRole("textbox", {
      name: "Fuente propia de actualizaciones",
    });
    await userEvent.clear(box);
    await userEvent.click(screen.getByRole("button", { name: "Guardar" }));
    expect(invoke).toHaveBeenCalledWith("update_source_set", { source: null });
  });

  it("does not save a draft made only of blanks", async () => {
    answers();
    mount();
    const box = await screen.findByRole("textbox", {
      name: "Fuente propia de actualizaciones",
    });
    await userEvent.type(box, "   ");
    expect(screen.getByRole("button", { name: "Guardar" })).toBeDisabled();
    expect(invoke).not.toHaveBeenCalledWith("update_source_set", expect.anything());
  });

  it("says plainly why an invalid address was refused", async () => {
    invoke.mockImplementation((cmd: string) =>
      cmd === "update_source_set"
        ? Promise.reject("updateSourceInvalid")
        : Promise.resolve(settingsOf()),
    );
    mount();
    const box = await screen.findByRole("textbox", {
      name: "Fuente propia de actualizaciones",
    });
    await userEvent.type(box, "http://nope");
    await userEvent.click(screen.getByRole("button", { name: "Guardar" }));
    expect(await screen.findByText(/Esa dirección no sirve/)).toBeInTheDocument();
  });
});
