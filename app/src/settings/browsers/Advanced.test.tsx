import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { aBrowser, invoke, KEYED, TWO } from "../../tests/browsers";
import { page, said } from "../../tests/page";
import Detail from "./Detail";
import type { BrowserView } from "./types";

vi.mock("@tauri-apps/api/core", async () => (await import("../../tests/browsers")).core);

const CUSTOM = aBrowser({ id: "custom-1", name: "Chrome sin extensiones", custom: true });

function screenOf(browser: BrowserView, done = true) {
  const run = vi.fn().mockResolvedValue(done);
  const drawn = (next: BrowserView) =>
    page(<Detail browser={next} run={run} onBack={vi.fn()} others={[]} problem={null} />);
  const view = render(drawn(browser));
  return { run, again: (next: BrowserView) => view.rerender(drawn(next)) };
}

const details = () => document.querySelector("details") as HTMLDetailsElement;
const unfold = () => userEvent.click(screen.getByText("Opciones avanzadas"));
const args = () => screen.getByLabelText("Argumentos adicionales");
const save = () => screen.queryByRole("button", { name: "Guardar" });
const cancel = () => screen.queryByRole("button", { name: "Cancelar" });
async function typeArgs(text: string) {
  await userEvent.click(args());
  await userEvent.keyboard(text);
}

describe("advanced options of a browser", () => {
  beforeEach(() => {
    invoke.mockReset();
  });

  it("is folded at first, with no Save or Cancel until something changes", async () => {
    screenOf(KEYED);
    expect(details().open).toBe(false);
    expect(args()).not.toBeVisible();
    await unfold();
    expect(details().open).toBe(true);
    expect(args()).toHaveValue("--x");
    expect(save()).not.toBeInTheDocument();
    expect(cancel()).not.toBeInTheDocument();
  });

  it("keeps the detected path read-only and hides the private flag of a browser that has one", async () => {
    screenOf(KEYED);
    await unfold();
    expect(screen.getByLabelText("Ruta del ejecutable")).toHaveAttribute("readonly");
    expect(screen.queryByLabelText("Argumento de ventana privada")).not.toBeInTheDocument();
  });

  it("lets a browser added by hand edit its path and private flag", async () => {
    screenOf({ ...CUSTOM, private_flag: "-p" });
    await unfold();
    expect(screen.getByLabelText("Ruta del ejecutable")).not.toHaveAttribute("readonly");
    expect(screen.getByLabelText("Argumento de ventana privada")).toHaveValue("-p");
  });

  it("shows the private flag of a detected browser that has none", async () => {
    screenOf(aBrowser());
    await unfold();
    expect(screen.getByLabelText("Argumento de ventana privada")).toBeInTheDocument();
  });

  it("saves the whole edit with the four fields replaced", async () => {
    const { run } = screenOf({ ...KEYED, custom: true });
    await unfold();
    await userEvent.clear(args());
    await userEvent.keyboard("--new");
    await userEvent.clear(screen.getByLabelText("Ruta de icono personalizado"));
    await userEvent.click(save() as HTMLElement);
    expect(run).toHaveBeenCalledWith("browsers_update", {
      id: "google-chrome",
      edit: {
        name: "Google Chrome",
        exe: KEYED.exe,
        args: "--new",
        private_flag: "--incognito",
        icon_path: null,
        keys: { Default: "", "Profile 1": "W" },
      },
    });
    expect(screen.getByLabelText("Ruta de icono personalizado")).toHaveFocus();
  });

  it("saves on Enter and stays on the field once Save is gone", async () => {
    const { run, again } = screenOf(KEYED);
    await unfold();
    await typeArgs("zz{Enter}");
    expect(run).toHaveBeenCalledTimes(1);
    expect(run).toHaveBeenCalledWith("browsers_update", {
      id: "google-chrome",
      edit: expect.objectContaining({ args: "--xzz" }),
    });
    again({ ...KEYED, args: "--xzz" });
    expect(save()).not.toBeInTheDocument();
    expect(args()).toHaveFocus();
  });

  it("undoes on Escape, back on the field", async () => {
    const { run } = screenOf(KEYED);
    await unfold();
    await typeArgs("zz{Escape}");
    expect(args()).toHaveValue("--x");
    expect(args()).toHaveFocus();
    expect(save()).not.toBeInTheDocument();
    expect(run).not.toHaveBeenCalled();
  });

  it("restores the fields on Cancel, with the focus back on the field", async () => {
    const { run } = screenOf(KEYED);
    await unfold();
    await typeArgs("zz");
    expect(save()).toBeInTheDocument();
    await userEvent.click(cancel() as HTMLElement);
    expect(args()).toHaveValue("--x");
    expect(args()).toHaveFocus();
    expect(save()).not.toBeInTheDocument();
    expect(run).not.toHaveBeenCalled();
  });

  it("shows the examples from the help button", async () => {
    screenOf(KEYED);
    await unfold();
    const help = screen.getByRole("button", {
      name: "¿Cómo creo un perfil o un navegador personalizado?",
    });
    await userEvent.click(help);
    expect(help).toHaveAttribute("aria-expanded", "true");
    expect(screen.getByText('--profile-directory="Profile 1"')).toBeVisible();
  });

  describe("duplicate and remove", () => {
    const duplicate = () => screen.getByRole("button", { name: "Duplicar Google Chrome" });
    const made = "Se creó una copia de Google Chrome";

    it("duplicates the browser and says so in a notice, staying on the button", async () => {
      const { run } = screenOf(TWO);
      await unfold();
      await userEvent.click(duplicate());
      expect(run).toHaveBeenCalledWith("browsers_duplicate", { id: "google-chrome" });
      const notice = await screen.findByRole("region", { name: made });
      expect(notice).toHaveTextContent("Está en la lista de navegadores.");
      expect(said()).toBe(`${made}. Está en la lista de navegadores`);
      expect(duplicate()).toHaveFocus();
    });

    it("says nothing when it was not duplicated", async () => {
      screenOf(TWO, false);
      await unfold();
      await userEvent.click(duplicate());
      expect(screen.queryByRole("region", { name: made })).not.toBeInTheDocument();
    });

    it("offers to remove only a browser added by hand, with named buttons", async () => {
      screenOf(CUSTOM);
      await unfold();
      const name = "Chrome sin extensiones";
      expect(screen.getByRole("button", { name: `Duplicar ${name}` })).toHaveTextContent(
        "Duplicar",
      );
      expect(screen.getByRole("button", { name: `Eliminar ${name}` })).toHaveTextContent(
        "Eliminar",
      );
      expect(screen.queryByRole("button", { name: /^Editar/ })).not.toBeInTheDocument();
    });

    it("leaves a detected browser without the remove button", async () => {
      screenOf(TWO);
      await unfold();
      expect(screen.queryByRole("button", { name: /^Eliminar/ })).not.toBeInTheDocument();
    });
  });
});
