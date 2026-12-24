import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import Live from "./Live";
import Maintenance from "./Maintenance";
import Toasts from "./Toasts";

const opened: string[] = [];
const invoke = vi.fn();
vi.mock("@tauri-apps/plugin-opener", () => ({
  openUrl: (url: string) => {
    opened.push(url);
    return Promise.resolve();
  },
}));
vi.mock("@tauri-apps/api/core", () => ({ invoke: (...a: unknown[]) => invoke(...a) }));

const REPORT = "TaBear report, format 1\napp: 2.0.0";
const SYSTEMS = { windows: "", mac: "MacIntel", linux: "Linux x86_64" } as const;
function on(system: keyof typeof SYSTEMS) {
  Object.defineProperty(navigator, "platform", { value: SYSTEMS[system], configurable: true });
}

function answers(overrides: Record<string, () => Promise<unknown>> = {}) {
  invoke.mockImplementation((cmd: string) => {
    if (cmd in overrides) return overrides[cmd]();
    if (cmd === "report_text") return Promise.resolve(REPORT);
    return Promise.resolve(null);
  });
}

function show() {
  render(
    <Live>
      <Toasts>
        <main>
          <Maintenance />
        </main>
      </Toasts>
    </Live>,
  );
}

function deferred() {
  let give: () => void = () => {};
  const promise = new Promise<null>((resolve) => {
    give = () => resolve(null);
  });
  return { promise, give };
}

const button = (name: string) => screen.getByRole("button", { name });
const notice = (name: string) => screen.queryByRole("region", { name });

async function press(target: HTMLElement) {
  for (let pressed = 0; pressed < 20 && document.activeElement !== target; pressed++) {
    await userEvent.tab();
  }
  expect(target).toHaveFocus();
  await userEvent.keyboard("{Enter}");
}

async function confirm(name: "Restablecer" | "Quitar") {
  await press(button(name));
  await userEvent.tab();
  expect(within(screen.getByRole("alertdialog")).getByRole("button", { name })).toHaveFocus();
  await userEvent.keyboard("{Enter}");
}

beforeEach(() => {
  opened.length = 0;
  invoke.mockReset();
  answers();
  on("windows");
});
afterEach(() => on("windows"));

describe("maintenance", () => {
  /// Everything on this screen destroys something, so no button may act on the
  /// first click.
  it("asks before wiping the configuration, and says what is lost", async () => {
    show();
    await userEvent.click(button("Restablecer"));
    expect(invoke).not.toHaveBeenCalled();
    expect(await screen.findByText(/No se puede deshacer/)).toBeInTheDocument();
  });

  it("does nothing when the question is dismissed", async () => {
    show();
    await userEvent.click(button("Restablecer"));
    await userEvent.click(button("Cancelar"));
    expect(invoke).not.toHaveBeenCalled();
  });

  it("wipes the configuration once confirmed", async () => {
    show();
    await userEvent.click(button("Restablecer"));
    const ask = await screen.findByRole("alertdialog", { name: "Restablecer la configuración" });
    await userEvent.click(within(ask).getByRole("button", { name: "Restablecer" }));
    expect(invoke).toHaveBeenCalledWith("maintenance_reset", {});
  });

  it("unregisters through the same command the links screen uses", async () => {
    show();
    await userEvent.click(button("Quitar"));
    const ask = await screen.findByRole("alertdialog");
    await userEvent.click(within(ask).getByRole("button", { name: "Quitar" }));
    expect(invoke).toHaveBeenCalledWith("system_set_registered", { enabled: false });
  });

  it("surfaces a refusal instead of claiming it worked", async () => {
    answers({ maintenance_reset: () => Promise.reject("the registry refused the write") });
    show();
    await confirm("Restablecer");
    expect(await screen.findByRole("alert")).toHaveTextContent("registry refused");
    expect(notice("Hecho: restablecer la configuración.")).toBeNull();
    expect(button("Restablecer")).toHaveAttribute("aria-disabled", "false");
    expect(button("Restablecer")).toHaveFocus();
    expect(button("Restablecer")).toHaveAccessibleDescription(/registry refused/);
    expect(button("Quitar")).not.toHaveAccessibleDescription();
  });

  it("says the reset was done in a notice", async () => {
    show();
    await confirm("Restablecer");
    await waitFor(() => expect(notice("Hecho: restablecer la configuración.")).not.toBeNull());
    expect(button("Restablecer")).toHaveFocus();
  });

  it.each(["mac", "linux"] as const)("says the links were given back on %s", async (system) => {
    on(system);
    show();
    await confirm("Quitar");
    await waitFor(() =>
      expect(notice("Hecho: dejar de ser el navegador predeterminado.")).not.toBeNull(),
    );
    expect(button("Quitar")).toHaveFocus();
  });

  it("says the unregistering was done on Windows", async () => {
    show();
    await confirm("Quitar");
    await waitFor(() =>
      expect(
        screen.queryByRole("region", { name: /^Hecho: quitar tabear de windows\.$/i }),
      ).not.toBeNull(),
    );
    expect(button("Quitar")).toHaveFocus();
  });

  it("keeps the names' capitals in the notice after leaving Windows", async () => {
    show();
    await confirm("Quitar");
    await waitFor(() => expect(notice("Hecho: quitar TaBear de Windows.")).not.toBeNull());
  });

  it("holds both buttons while it works, and keeps the focus", async () => {
    const work = deferred();
    answers({ maintenance_reset: () => work.promise });
    show();
    await confirm("Restablecer");
    expect(button("Restablecer")).toHaveAttribute("aria-disabled", "true");
    expect(button("Quitar")).toHaveAttribute("aria-disabled", "true");
    expect(button("Restablecer")).toHaveFocus();
    await userEvent.keyboard("{Enter}");
    expect(screen.queryByRole("alertdialog")).toBeNull();
    await act(async () => work.give());
    expect(button("Restablecer")).toHaveAttribute("aria-disabled", "false");
    expect(button("Quitar")).toHaveAttribute("aria-disabled", "false");
    expect(button("Restablecer")).toHaveFocus();
  });

  it("paints only Restablecer red", () => {
    show();
    const red = screen
      .getAllByRole("button")
      .filter((one) => /(^|\s)(text|bg|border)-danger/.test(one.className));
    expect(red).toEqual([button("Restablecer")]);
  });
});

describe("the question before destroying", () => {
  it.each(["Restablecer", "Quitar"] as const)(
    "opens on Cancelar, so an Enter too many after %s does nothing",
    async (name) => {
      show();
      await press(button(name));
      expect(button("Cancelar")).toHaveFocus();
      await userEvent.keyboard("{Enter}");
      expect(screen.queryByRole("alertdialog")).toBeNull();
      expect(invoke).not.toHaveBeenCalled();
      expect(button(name)).toHaveFocus();
    },
  );

  it("keeps Tab inside, both ways", async () => {
    show();
    await press(button("Restablecer"));
    const ask = screen.getByRole("alertdialog");
    const go = within(ask).getByRole("button", { name: "Restablecer" });
    await userEvent.tab();
    expect(go).toHaveFocus();
    await userEvent.tab();
    expect(button("Cancelar")).toHaveFocus();
    await userEvent.tab({ shift: true });
    expect(go).toHaveFocus();
  });

  it("closes on Escape and gives the focus back", async () => {
    show();
    await press(button("Quitar"));
    await userEvent.tab();
    await userEvent.keyboard("{Escape}");
    expect(screen.queryByRole("alertdialog")).toBeNull();
    expect(invoke).not.toHaveBeenCalled();
    expect(button("Quitar")).toHaveFocus();
  });
});

describe("the report", () => {
  const preview = () => screen.queryByRole("region", { name: "Informe para pedir ayuda" });

  async function expand() {
    await press(button("Ver informe"));
    await screen.findByText(/TaBear report, format 1/);
  }

  it("shows the report as text, and hides it when pressed again", async () => {
    show();
    const toggle = button("Ver informe");
    expect(toggle).toHaveAttribute("aria-expanded", "false");
    expect(screen.queryByRole("button", { name: "Guardar informe…" })).toBeNull();

    await expand();
    expect(invoke).toHaveBeenCalledWith("report_text");
    const pre = screen.getByText(/TaBear report, format 1/);
    expect(pre.tagName).toBe("PRE");
    expect(pre).toHaveTextContent("app: 2.0.0");
    expect(toggle).toHaveAttribute("aria-expanded", "true");
    expect(preview()?.id).toBe(toggle.getAttribute("aria-controls"));
    expect(preview()).toContainElement(button("Guardar informe…"));
    expect(toggle).toHaveFocus();

    await userEvent.keyboard("{Enter}");
    expect(toggle).toHaveTextContent("Ver informe");
    expect(screen.queryByText(/TaBear report, format 1/)).toBeNull();
    expect(screen.queryByRole("button", { name: "Guardar informe…" })).toBeNull();
    expect(toggle).toHaveFocus();
  });

  it("says a refusal when the report cannot be shown", async () => {
    answers({ report_text: () => Promise.reject("the log is unreadable") });
    show();
    await press(button("Ver informe"));
    expect(await screen.findByRole("alert")).toHaveTextContent("log is unreadable");
    expect(preview()).toBeNull();
    expect(button("Ver informe")).toHaveFocus();
  });

  /// The report is meant to be pasted into a public issue, so the screen has to
  /// promise what the core actually redacts.
  it("saves a report and says where it landed", async () => {
    const path = "C:/Users/x/Desktop/tabear-report-2026-12-08.txt";
    answers({ report_save: () => Promise.resolve(path) });
    show();
    await expand();
    await press(button("Guardar informe…"));
    expect(invoke).toHaveBeenCalledWith("report_save");
    const said = await screen.findAllByText(`Guardado en ${path}`);
    // Once on the page, once read out loud.
    expect(said).toHaveLength(2);
    expect(button("Guardar informe…")).toHaveFocus();
  });

  it("saves the report without asking, since it destroys nothing", async () => {
    show();
    await expand();
    await press(button("Guardar informe…"));
    expect(screen.queryByRole("alertdialog")).toBeNull();
  });

  it("says a refusal instead of leaving the report looking saved", async () => {
    answers({ report_save: () => Promise.reject("the folder refused the write") });
    show();
    await expand();
    await press(button("Guardar informe…"));
    expect(await screen.findByRole("alert")).toHaveTextContent("folder refused");
    expect(screen.queryByText(/Guardado en/)).toBeNull();
    const report = screen.getByRole("region", { name: "Informe para pedir ayuda" });
    expect(within(report).getByRole("alert")).toBeInTheDocument();
  });

  it("copies the report through the app and says it was copied", async () => {
    show();
    expect(notice("Informe copiado")).toBeNull();
    await press(button("Copiar informe"));
    expect(invoke).toHaveBeenCalledWith("report_copy");
    await waitFor(() => expect(notice("Informe copiado")).not.toBeNull());
    expect(notice("Informe copiado")).toHaveTextContent("Pégalo en el issue.");
    expect(button("Copiar informe")).toHaveFocus();
  });

  it("says a refusal instead of claiming the report was copied", async () => {
    answers({ report_copy: () => Promise.reject("the clipboard is busy") });
    show();
    await press(button("Copiar informe"));
    expect(await screen.findByRole("alert")).toHaveTextContent("clipboard is busy");
    expect(notice("Informe copiado")).toBeNull();
  });

  it("hands the issues page to the system browser", async () => {
    show();
    await press(button("Abrir GitHub"));
    expect(opened).toEqual(["https://github.com/rgment-dev/LinkUnbound/issues"]);
  });
});
