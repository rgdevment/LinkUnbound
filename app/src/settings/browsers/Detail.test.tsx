import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { aBrowser, answers, CHROME, invoke, KEYED, MINE, MINE2, TWO } from "../../tests/browsers";
import { page, said } from "../../tests/page";
import Detail from "./Detail";
import Browsers from "./List";
import type { BrowserView } from "./types";

vi.mock("@tauri-apps/api/core", async () => (await import("../../tests/browsers")).core);

function screenOf(browser: BrowserView, others: BrowserView[] = [], problem: string | null = null) {
  const run = vi.fn().mockResolvedValue(true);
  const back = vi.fn();
  const drawn = (next: BrowserView) =>
    page(<Detail browser={next} run={run} onBack={back} others={others} problem={problem} />);
  const view = render(drawn(browser));
  return { run, back, again: (next: BrowserView) => view.rerender(drawn(next)) };
}

const backArrow = () => screen.getByRole("button", { name: "Volver a Navegadores" });
const heading = (name: string) => screen.getByRole("heading", { level: 1, name });
const shown = (name: string) =>
  screen.getByRole("switch", { name: `Mostrar ${name} en el selector` });
const opener = (name: string) =>
  screen.getByRole("button", { name: `Perfiles y opciones de ${name}` });

beforeEach(() => {
  invoke.mockReset();
});

describe("browser detail", () => {
  it("titles the screen with the browser's name, with the focus on the way back", () => {
    screenOf(TWO);
    expect(heading("Google Chrome")).toBeInTheDocument();
    expect(screen.getAllByRole("heading", { level: 1 })).toHaveLength(1);
    expect(backArrow()).toHaveFocus();
  });

  it("goes back with the arrow and hides the browser with its switch", async () => {
    const { run, back } = screenOf(TWO);
    await userEvent.keyboard("{Enter}");
    expect(back).toHaveBeenCalledTimes(1);
    await userEvent.click(shown("Google Chrome"));
    expect(run).toHaveBeenCalledWith("browsers_set_hidden", { id: "google-chrome", hidden: true });
    expect(shown("Google Chrome")).toHaveFocus();
  });

  it("says what the last change refused, since the list is not drawn", () => {
    screenOf(TWO, [], "No hay un programa en esa ruta");
    expect(screen.getByRole("alert")).toHaveTextContent("No hay un programa en esa ruta");
  });

  describe("picker name", () => {
    const input = () => screen.getByLabelText(/^Nombre en el selector/);
    const EDIT = {
      name: "Chrome del trabajo",
      exe: KEYED.exe,
      args: "--x",
      private_flag: "--incognito",
      icon_path: "C:/i.png",
      keys: { Default: "", "Profile 1": "W" },
    };
    async function retype(then = "") {
      await userEvent.clear(input());
      await userEvent.keyboard(`Chrome del trabajo${then}`);
    }

    it("starts with the short name", () => {
      screenOf(KEYED);
      expect(input()).toHaveValue("Chrome");
    });

    it("follows the short name when the same browser comes back changed", () => {
      const { again } = screenOf(KEYED);
      again({ ...KEYED, short: "Cromo" });
      expect(input()).toHaveValue("Cromo");
    });

    it("saves on Enter with the whole edit kept and only the name replaced", async () => {
      const { run } = screenOf(KEYED);
      await retype("{Enter}");
      expect(run).toHaveBeenCalledTimes(1);
      expect(run).toHaveBeenCalledWith("browsers_update", { id: "google-chrome", edit: EDIT });
      expect(input()).toHaveFocus();
    });

    it("does not send the name again when the box is left after Enter", async () => {
      const { run } = screenOf(KEYED);
      await retype("{Enter}");
      await userEvent.tab();
      expect(run).toHaveBeenCalledTimes(1);
    });

    it("saves on leaving the box", async () => {
      const { run } = screenOf(KEYED);
      await retype();
      await userEvent.tab();
      expect(run).toHaveBeenCalledWith("browsers_update", { id: "google-chrome", edit: EDIT });
    });

    it("does not save when it is unchanged or empty, and goes back to the short name", async () => {
      const { run } = screenOf(KEYED);
      await userEvent.click(input());
      await userEvent.keyboard("{Enter}");
      await userEvent.tab();
      expect(run).not.toHaveBeenCalled();
      await userEvent.clear(input());
      await userEvent.tab();
      expect(run).not.toHaveBeenCalled();
      expect(input()).toHaveValue("Chrome");
    });

    it("restores the name on Escape", async () => {
      const { run } = screenOf(KEYED);
      await userEvent.click(input());
      await userEvent.keyboard("zzz{Escape}");
      expect(input()).toHaveValue("Chrome");
      expect(input()).toHaveFocus();
      await userEvent.tab();
      expect(run).not.toHaveBeenCalled();
    });
  });

  describe("the key of a browser without profiles", () => {
    const ODD = aBrowser({ id: "odd", name: "Raro", exe: "C:/raro.exe" });
    const OTHER = aBrowser({ id: "edge", name: "Edge", keys: { "": "7" } });
    const box = () => screen.getByLabelText("Tecla en el selector");

    it("gives it one key box that saves", async () => {
      const { run } = screenOf(ODD);
      expect(screen.queryByRole("list", { name: "Perfiles" })).not.toBeInTheDocument();
      await userEvent.click(box());
      await userEvent.keyboard("9");
      expect(run).toHaveBeenCalledWith("browsers_update", {
        id: "odd",
        edit: expect.objectContaining({ keys: { "": "9" } }),
      });
    });

    it("says a taken key as an alert and does not save it", async () => {
      const { run } = screenOf(ODD, [OTHER]);
      await userEvent.click(box());
      await userEvent.keyboard("7");
      expect(screen.getByRole("alert")).toHaveTextContent("Esa tecla ya la usa Edge");
      expect(box()).toHaveAttribute("aria-invalid", "true");
      expect(box()).toHaveFocus();
      expect(run).not.toHaveBeenCalled();
    });

    it("lets Tab go through it without saving anything", async () => {
      const { run } = screenOf(ODD);
      await userEvent.tab();
      await userEvent.tab();
      await userEvent.tab();
      expect(box()).toHaveFocus();
      await userEvent.tab();
      expect(box()).not.toHaveFocus();
      expect(document.body).not.toHaveFocus();
      expect(run).not.toHaveBeenCalled();
    });

    it("turns the box off while the browser is hidden", () => {
      screenOf({ ...ODD, hidden: true });
      expect(box()).toBeDisabled();
    });
  });
});

describe("a browser's screen, from the list and back", () => {
  const LIST = [CHROME, MINE, MINE2];
  const show = async (list: unknown[] = LIST, over: Parameters<typeof answers>[1] = {}) => {
    answers(list, over);
    render(page(<Browsers />));
    await screen.findByText("En este equipo");
  };
  async function enter(name: string) {
    opener(name).focus();
    await userEvent.keyboard("{Enter}");
  }

  it("opens on the way back and returns to the button of that row", async () => {
    await show();
    await enter(MINE.name);
    expect(backArrow()).toHaveFocus();
    await userEvent.keyboard("{Enter}");
    expect(opener(MINE.name)).toHaveFocus();
  });

  it("starts fresh on each browser opened", async () => {
    await show();
    await enter(MINE.name);
    await userEvent.click(screen.getByText("Opciones avanzadas"));
    await userEvent.keyboard("{Tab}{Tab}{Tab}zz");
    expect(screen.getByRole("button", { name: "Guardar" })).toBeInTheDocument();
    await userEvent.click(backArrow());
    await enter(MINE2.name);
    expect(document.querySelector("details")?.open).toBe(false);
    expect(screen.queryByRole("button", { name: "Guardar" })).toBeNull();
  });

  it("says who the default is once the backend answers, with the focus on the handle", async () => {
    const work = { ...CHROME.profiles[1], hidden: false };
    const two = { ...CHROME, profiles: [CHROME.profiles[0], work] };
    const after = {
      ...two,
      profiles: [
        { ...CHROME.profiles[0], is_default: false },
        { ...work, is_default: true },
      ],
    };
    await show([two], { browsers_make_profile_default: () => Promise.resolve([after]) });
    await enter(CHROME.name);
    const grip = screen.getByRole("button", { name: /^Ordenar Trabajo\./ });
    grip.focus();
    await userEvent.keyboard("{Enter}{End}{Enter}");
    expect(said()).toBe("Trabajo es el predeterminado");
    expect(grip).toHaveFocus();
    expect(within(screen.getAllByRole("listitem")[1]).getByText("Predeterminado")).toBeVisible();
  });

  it.each([
    ["system refused", "refused" as const],
    ["profiles were read", null],
  ])("keeps the focus on the screen after «Leer perfiles»: the %s", async (_, after) => {
    const guarded = { ...CHROME, profiles: [], profiles_guarded: "unasked" as const };
    const read = { ...CHROME, profiles_guarded: after };
    await show([guarded], { browsers_read_profiles: () => Promise.resolve([read]) });
    await enter(CHROME.name);
    const button = screen.getByRole("button", { name: "Leer perfiles" });
    button.focus();
    await userEvent.keyboard("{Enter}");
    await waitFor(() => expect(screen.queryByRole("button", { name: "Leer perfiles" })).toBeNull());
    const landed =
      after === null
        ? heading("Google Chrome")
        : screen.getByRole("button", { name: "Abrir Ajustes del Sistema" });
    expect(landed).toHaveFocus();
  });

  describe("removing", () => {
    const remove = (name: string) => screen.getByRole("button", { name: `Eliminar ${name}` });
    const dialog = () => screen.getByRole("alertdialog");
    const cancel = () => within(dialog()).getByRole("button", { name: "Cancelar" });
    async function ask(name: string) {
      await enter(name);
      await userEvent.click(screen.getByText("Opciones avanzadas"));
      remove(name).focus();
      await userEvent.keyboard("{Enter}");
    }

    it("asks first, on Cancel, and Escape or Cancel return to the button", async () => {
      await show();
      await ask(MINE.name);
      expect(cancel()).toHaveFocus();
      await userEvent.keyboard("{Escape}");
      expect(screen.queryByRole("alertdialog")).toBeNull();
      expect(remove(MINE.name)).toHaveFocus();
      await userEvent.keyboard("{Enter}");
      await userEvent.keyboard("{Enter}");
      expect(screen.queryByRole("alertdialog")).toBeNull();
      expect(remove(MINE.name)).toHaveFocus();
      expect(invoke).not.toHaveBeenCalledWith("browsers_remove", expect.anything());
    });

    it.each([
      ["the row below", MINE.name, "custom-1", [CHROME, MINE2], MINE2.name],
      ["the row above, when it was last", MINE2.name, "custom-2", [CHROME, MINE], MINE.name],
    ])("goes to %s once confirmed", async (_, name, id, rest, near) => {
      await show(LIST, { browsers_remove: () => Promise.resolve(rest) });
      await ask(name);
      await userEvent.tab();
      await userEvent.keyboard("{Enter}");
      expect(invoke).toHaveBeenCalledWith("browsers_remove", { id });
      await waitFor(() => expect(opener(near)).toHaveFocus());
      expect(screen.queryByRole("alertdialog")).toBeNull();
      expect(screen.queryByText(name)).toBeNull();
    });

    it("stays on the screen, says why and keeps the focus when it is refused", async () => {
      await show(LIST, { browsers_remove: () => Promise.reject("browserNotYours") });
      await ask(MINE.name);
      await userEvent.tab();
      await act(async () => {
        await userEvent.keyboard("{Enter}");
      });
      expect(screen.getByRole("alert")).toHaveTextContent(
        "Solo puedes quitar un navegador que hayas agregado tú",
      );
      expect(heading(MINE.name)).toBeInTheDocument();
      expect(remove(MINE.name)).toHaveFocus();
    });
  });
});
