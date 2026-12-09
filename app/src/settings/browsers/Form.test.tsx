import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { answers, CHROME, EDGE, invoke, MINE, ODD } from "../../tests/browsers";
import Browsers from "./List";

vi.mock("@tauri-apps/api/core", async () => (await import("../../tests/browsers")).core);

describe("browser form", () => {
  beforeEach(() => {
    invoke.mockReset();
    answers([CHROME, EDGE, ODD, MINE]);
  });

  /// Only the path is off limits: a rescan would undo anything typed over it.
  it("edits a detected browser, with its path locked and its private flag out of reach", async () => {
    render(<Browsers />);
    await userEvent.click(await screen.findByRole("button", { name: "Editar Google Chrome" }));
    expect(await screen.findByLabelText("Ruta del ejecutable")).toHaveAttribute("readonly");
    expect(screen.queryByLabelText("Argumento de ventana privada")).toBeNull();

    const name = screen.getByLabelText("Nombre");
    await userEvent.clear(name);
    await userEvent.type(name, "Chrome del trabajo");
    await userEvent.click(screen.getByRole("button", { name: "Guardar" }));

    expect(invoke).toHaveBeenCalledWith(
      "browsers_update",
      expect.objectContaining({ id: "google-chrome" }),
    );
  });

  it("offers the path of an added browser for editing", async () => {
    render(<Browsers />);
    await userEvent.click(
      await screen.findByRole("button", { name: "Editar Chrome sin extensiones" }),
    );
    const path = await screen.findByLabelText("Ruta del ejecutable");
    expect(path).not.toHaveAttribute("readonly");
    expect(path).toHaveValue(MINE.exe);
  });

  /// The line travels whole. Splitting it here is what broke a profile whose name has a space
  /// in it — the most ordinary argument Chrome and Firefox take — so what an argument is gets
  /// decided in one place, and that place has tests of its own.
  it("sends a new browser with the arguments exactly as they were typed", async () => {
    render(<Browsers />);
    await userEvent.click(await screen.findByRole("button", { name: "Agregar un navegador" }));
    await userEvent.type(screen.getByLabelText("Nombre"), "Chrome limpio");
    await userEvent.type(screen.getByLabelText("Ruta del ejecutable"), "C:/x/chrome.exe");
    await userEvent.type(
      screen.getByLabelText("Argumentos adicionales"),
      '--profile-directory="Profile 1"',
    );
    await userEvent.click(screen.getByRole("button", { name: "Guardar" }));
    expect(invoke).toHaveBeenCalledWith("browsers_add", {
      edit: {
        name: "Chrome limpio",
        exe: "C:/x/chrome.exe",
        args: '--profile-directory="Profile 1"',
        private_flag: null,
        icon_path: null,
        keys: { "": "" },
      },
    });
  });

  /// Without this argument the browser can never open a private window, which
  /// is why the form asks for it instead of guessing.
  it("carries the private argument so a custom browser can open incognito", async () => {
    render(<Browsers />);
    await userEvent.click(await screen.findByRole("button", { name: "Agregar un navegador" }));
    await userEvent.type(screen.getByLabelText("Nombre"), "Brave");
    await userEvent.type(screen.getByLabelText("Ruta del ejecutable"), "C:/b.exe");
    await userEvent.type(screen.getByLabelText("Argumento de ventana privada"), "--incognito");
    await userEvent.click(screen.getByRole("button", { name: "Guardar" }));
    expect(invoke).toHaveBeenCalledWith("browsers_add", {
      edit: expect.objectContaining({ private_flag: "--incognito" }),
    });
  });

  it("opens an editable form filled with what the browser already had", async () => {
    render(<Browsers />);
    await userEvent.click(
      await screen.findByRole("button", { name: "Editar Chrome sin extensiones" }),
    );
    expect(screen.getByLabelText("Nombre")).toHaveValue("Chrome sin extensiones");
    expect(screen.getByLabelText("Argumentos adicionales")).toHaveValue("--disable-extensions");
  });

  it("saves an edit against the browser being edited", async () => {
    render(<Browsers />);
    await userEvent.click(
      await screen.findByRole("button", { name: "Editar Chrome sin extensiones" }),
    );
    await userEvent.clear(screen.getByLabelText("Nombre"));
    await userEvent.type(screen.getByLabelText("Nombre"), "Otro nombre");
    await userEvent.click(screen.getByRole("button", { name: "Guardar" }));
    expect(invoke).toHaveBeenCalledWith("browsers_update", {
      id: "custom-1",
      edit: expect.objectContaining({ name: "Otro nombre" }),
    });
  });

  /// A key another row holds is named before saving, and the form will not save it.
  it("warns when the key is already another browser's", async () => {
    render(<Browsers />);
    await userEvent.click(
      await screen.findByRole("button", { name: "Editar Chrome sin extensiones" }),
    );
    await userEvent.type(screen.getByLabelText("Tecla en el selector"), "w");
    expect(screen.getByRole("alert")).toHaveTextContent(
      "Esa tecla ya la usa Google Chrome · Trabajo",
    );
    expect(screen.getByRole("button", { name: "Guardar" })).toBeDisabled();

    await userEvent.type(screen.getByLabelText("Tecla en el selector"), "p");
    expect(screen.queryByRole("alert")).not.toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "Guardar" }));
    expect(invoke).toHaveBeenCalledWith("browsers_update", {
      id: "custom-1",
      edit: expect.objectContaining({ keys: { "": "P" } }),
    });
  });

  /// Each profile is a row of its own in the picker, so each gets its own key.
  it("offers a key for every profile and keeps the one already given", async () => {
    render(<Browsers />);
    await userEvent.click(await screen.findByRole("button", { name: "Editar Google Chrome" }));
    expect(screen.getByLabelText("Tecla de Trabajo")).toHaveValue("W");
    expect(screen.getByLabelText("Tecla de Personal")).toHaveValue("");
    expect(screen.getByLabelText("Tecla de Personal")).toHaveAttribute("placeholder", "1");
    await userEvent.type(screen.getByLabelText("Tecla de Personal"), "w");
    for (const said of screen.getAllByRole("alert")) {
      expect(said).toHaveTextContent("Dos perfiles no pueden compartir tecla");
    }
    await userEvent.type(screen.getByLabelText("Tecla de Personal"), "1");
    expect(screen.queryByRole("alert")).not.toBeInTheDocument();
  });

  /// The advanced options carry examples, since few people know these switches exist.
  it("shows how to make a profile or a separate browser", async () => {
    render(<Browsers />);
    await userEvent.click(await screen.findByRole("button", { name: "Agregar un navegador" }));
    await userEvent.click(
      screen.getByRole("button", { name: "¿Cómo creo un perfil o un navegador personalizado?" }),
    );
    expect(screen.getByText('--profile-directory="Profile 1"')).toBeVisible();
    expect(screen.getByText('--user-data-dir="C:/Navegadores/Trabajo"')).toBeVisible();
  });

  /// The box holds one key, so the new one is whatever was typed, wherever the caret was; and a
  /// hidden browser is not in the picker, so its key is free.
  it("takes the key just typed and ignores the ones hidden browsers kept", async () => {
    answers([CHROME, { ...EDGE, keys: { Default: "E" } }, ODD, MINE]);
    render(<Browsers />);
    await userEvent.click(
      await screen.findByRole("button", { name: "Editar Chrome sin extensiones" }),
    );
    const box = screen.getByLabelText("Tecla en el selector");
    await userEvent.type(box, "e");
    expect(screen.queryByRole("alert")).not.toBeInTheDocument();
    await userEvent.type(box, "k", { initialSelectionStart: 0, initialSelectionEnd: 0 });
    expect(box).toHaveValue("K");
    await userEvent.type(box, " ");
    expect(box).toHaveValue("");
    expect(screen.queryByRole("alert")).not.toBeInTheDocument();
  });

  it("keeps the form open and says why when the path is wrong", async () => {
    answers([CHROME], { browsers_add: () => Promise.reject("browserNoProgram") });
    render(<Browsers />);
    await userEvent.click(await screen.findByRole("button", { name: "Agregar un navegador" }));
    await userEvent.type(screen.getByLabelText("Nombre"), "Roto");
    await userEvent.type(screen.getByLabelText("Ruta del ejecutable"), "C:/nope.exe");
    await userEvent.click(screen.getByRole("button", { name: "Guardar" }));
    expect(
      await screen.findByText("No hay ningún programa en esa ruta"),
      "the key has to arrive as a sentence, not as the key",
    ).toBeInTheDocument();
    expect(screen.getByLabelText("Nombre")).toBeInTheDocument();
  });
});
