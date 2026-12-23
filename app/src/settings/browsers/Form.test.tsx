import { act, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { CHROME, EDGE, MINE, ODD } from "../../tests/browsers";
import { page } from "../../tests/page";
import Form from "./Form";
import { BLANK, type BrowserView, type Edit, rowsOf } from "./types";

const ALL = [CHROME, EDGE, ODD, MINE] as BrowserView[];

function editOf(b: BrowserView): Edit {
  return {
    name: b.name,
    exe: b.exe,
    args: b.args,
    private_flag: b.private_flag,
    icon_path: b.icon_path,
    keys: b.keys,
  };
}

/// Opens the form on a browser the way the screen does, or blank to add one.
function open(browser?: BrowserView, all: BrowserView[] = ALL) {
  const onSave = vi.fn();
  const onCancel = vi.fn();
  render(
    page(
      <Form
        initial={browser ? editOf(browser) : BLANK}
        rows={rowsOf(browser)}
        shown={browser?.shown_keys}
        others={all.filter((b) => b.id !== browser?.id)}
        detected={browser ? !browser.custom : false}
        onSave={onSave}
        onCancel={onCancel}
      />,
    ),
  );
  return { onSave, onCancel };
}

describe("browser form", () => {
  /// Only the path is off limits: a rescan would undo anything typed over it.
  it("edits a detected browser, with its path locked and its private flag out of reach", async () => {
    const { onSave } = open({ ...CHROME, private_flag: "--incognito" });
    expect(screen.getByLabelText("Ruta del ejecutable")).toHaveAttribute("readonly");
    expect(screen.queryByLabelText("Argumento de ventana privada")).toBeNull();

    const name = screen.getByLabelText("Nombre");
    await userEvent.clear(name);
    await userEvent.type(name, "Chrome del trabajo");
    await userEvent.click(screen.getByRole("button", { name: "Guardar" }));

    expect(onSave).toHaveBeenCalledWith(expect.objectContaining({ name: "Chrome del trabajo" }));
  });

  it("offers the path of an added browser for editing", () => {
    open(MINE);
    const path = screen.getByLabelText("Ruta del ejecutable");
    expect(path).not.toHaveAttribute("readonly");
    expect(path).toHaveValue(MINE.exe);
  });

  /// The line travels whole. Splitting it here is what broke a profile whose name has a space
  /// in it — the most ordinary argument Chrome and Firefox take — so what an argument is gets
  /// decided in one place, and that place has tests of its own.
  it("sends a new browser with the arguments exactly as they were typed", async () => {
    const { onSave } = open();
    await userEvent.type(screen.getByLabelText("Nombre"), "Chrome limpio");
    await userEvent.type(screen.getByLabelText("Ruta del ejecutable"), "C:/x/chrome.exe");
    await userEvent.type(
      screen.getByLabelText("Argumentos adicionales"),
      '--profile-directory="Profile 1"',
    );
    await userEvent.click(screen.getByRole("button", { name: "Guardar" }));
    expect(onSave).toHaveBeenCalledWith({
      name: "Chrome limpio",
      exe: "C:/x/chrome.exe",
      args: '--profile-directory="Profile 1"',
      private_flag: null,
      icon_path: null,
      keys: { "": "" },
    });
  });

  /// Without this argument the browser can never open a private window, which
  /// is why the form asks for it instead of guessing.
  it("carries the private argument so a custom browser can open incognito", async () => {
    const { onSave } = open();
    await userEvent.type(screen.getByLabelText("Nombre"), "Brave");
    await userEvent.type(screen.getByLabelText("Ruta del ejecutable"), "C:/b.exe");
    await userEvent.type(screen.getByLabelText("Argumento de ventana privada"), "--incognito");
    await userEvent.click(screen.getByRole("button", { name: "Guardar" }));
    expect(onSave).toHaveBeenCalledWith(expect.objectContaining({ private_flag: "--incognito" }));
  });

  it("opens an editable form filled with what the browser already had", () => {
    open(MINE);
    expect(screen.getByLabelText("Nombre")).toHaveValue("Chrome sin extensiones");
    expect(screen.getByLabelText("Argumentos adicionales")).toHaveValue("--disable-extensions");
  });

  it("saves an edit with what was changed", async () => {
    const { onSave } = open(MINE);
    await userEvent.clear(screen.getByLabelText("Nombre"));
    await userEvent.type(screen.getByLabelText("Nombre"), "Otro nombre");
    await userEvent.click(screen.getByRole("button", { name: "Guardar" }));
    expect(onSave).toHaveBeenCalledWith(expect.objectContaining({ name: "Otro nombre" }));
  });

  /// A key another row holds is named before saving, and the form will not save it.
  it("warns when the key is already another browser's", async () => {
    const { onSave } = open(MINE);
    await userEvent.type(screen.getByLabelText("Tecla en el selector"), "w");
    expect(screen.getByRole("alert")).toHaveTextContent(
      "Esa tecla ya la usa Google Chrome · Trabajo",
    );
    expect(screen.getByRole("button", { name: "Guardar" })).toBeDisabled();

    await userEvent.type(screen.getByLabelText("Tecla en el selector"), "p");
    expect(screen.queryByRole("alert")).not.toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "Guardar" }));
    expect(onSave).toHaveBeenCalledWith(expect.objectContaining({ keys: { "": "P" } }));
  });

  /// Each profile is a row of its own in the picker, so each gets its own key.
  it("offers a key for every profile and keeps the one already given", async () => {
    open(CHROME);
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
    open();
    await userEvent.click(
      screen.getByRole("button", { name: "¿Cómo creo un perfil o un navegador personalizado?" }),
    );
    expect(screen.getByText('--profile-directory="Profile 1"')).toBeVisible();
    expect(screen.getByText('--user-data-dir="C:/Navegadores/Trabajo"')).toBeVisible();
  });

  /// The box holds one key, so the new one is whatever was typed, wherever the caret was; and a
  /// hidden browser is not in the picker, so its key is free.
  it("takes the key just typed and ignores the ones hidden browsers kept", async () => {
    open(MINE, [CHROME, { ...EDGE, keys: { Default: "E" } }, ODD, MINE] as BrowserView[]);
    const box = screen.getByLabelText("Tecla en el selector");
    await userEvent.type(box, "e");
    expect(screen.queryByRole("alert")).not.toBeInTheDocument();
    await userEvent.type(box, "k", { initialSelectionStart: 0, initialSelectionEnd: 0 });
    expect(box).toHaveValue("K");
    await userEvent.type(box, " ");
    expect(box).toHaveValue("");
    expect(screen.queryByRole("alert")).not.toBeInTheDocument();
  });

  it("opens on the name", () => {
    open();
    expect(screen.getByLabelText("Nombre")).toHaveFocus();
  });

  it("saves once however many times Enter is pressed before the answer", async () => {
    let answer: () => void = () => {};
    const { onSave } = open(MINE);
    onSave.mockReturnValue(new Promise<void>((done) => (answer = done)));
    await userEvent.keyboard("{Enter}{Enter}");
    expect(onSave).toHaveBeenCalledTimes(1);
    expect(screen.getByRole("button", { name: "Guardar" })).toHaveAttribute(
      "aria-disabled",
      "true",
    );
    await act(async () => answer());
    await userEvent.keyboard("{Enter}");
    expect(onSave).toHaveBeenCalledTimes(2);
  });

  it("cancels on Escape without saving", async () => {
    const { onSave, onCancel } = open(MINE);
    await userEvent.keyboard("zz{Escape}");
    expect(onCancel).toHaveBeenCalledTimes(1);
    expect(onSave).not.toHaveBeenCalled();
  });

  it("lets Tab go through the key box without giving it a key", async () => {
    const { onSave } = open(MINE);
    await userEvent.tab();
    await userEvent.tab();
    expect(screen.getByLabelText("Tecla en el selector")).toHaveFocus();
    await userEvent.tab();
    await userEvent.keyboard("{Shift>}{Tab}{Tab}{/Shift}{Enter}");
    expect(onSave).toHaveBeenCalledWith(expect.objectContaining({ keys: { "": "" } }));
  });
});
