import { createEvent, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import Browsers from "./Browsers";

const invoke = vi.fn();

function dragOver(row: Element, clientY: number) {
  const over = createEvent.dragOver(row);
  Object.defineProperty(over, "clientY", { value: clientY });
  fireEvent(row, over);
}
// The apps section below the browsers asks for its own list; these tests are about the browsers.
vi.mock("@tauri-apps/api/core", () => ({
  invoke: (command: string, ...a: unknown[]) =>
    command === "apps_list" ? Promise.resolve([]) : invoke(command, ...a),
}));

const CHROME = {
  id: "google-chrome",
  name: "Google Chrome",
  exe: "C:/Program Files/Google/Chrome/chrome.exe",
  profiles: 2,
  private: true,
  custom: false,
  hidden: false,
  icon: "data:image/png;base64,iVBORw0KGgo=",
  args: "",
  private_flag: "--incognito",
  icon_path: null,
  profile_names: [
    ["Default", "Personal"],
    ["Profile 1", "Trabajo"],
  ] as [string, string][],
  keys: { "Profile 1": "W" } as Record<string, string>,
  shown_keys: { Default: "1", "Profile 1": "W" } as Record<string, string>,
  hidden_profiles: ["Profile 1"] as string[],
};

const EDGE = {
  ...CHROME,
  id: "microsoft-edge",
  name: "Microsoft Edge",
  profiles: 1,
  hidden: true,
  profile_names: [["Default", "Personal"]] as [string, string][],
  keys: {},
  shown_keys: {},
};

const ODD = {
  ...CHROME,
  id: "odd-browser",
  name: "Navegador raro",
  profiles: 0,
  private: false,
  private_flag: null,
  hidden: false,
  profile_names: [],
  keys: {},
  shown_keys: { "": "2" },
};

const MINE = {
  id: "custom-1",
  name: "Chrome sin extensiones",
  exe: "C:/Program Files/Google/Chrome/chrome.exe",
  profiles: 0,
  private: false,
  custom: true,
  hidden: false,
  icon: null,
  args: "--disable-extensions",
  private_flag: null,
  icon_path: null,
  profile_names: [] as [string, string][],
  keys: {} as Record<string, string>,
  shown_keys: { "": "3" } as Record<string, string>,
  hidden_profiles: [] as string[],
};

const MINE2 = {
  ...MINE,
  id: "custom-2",
  name: "Firefox limpio",
  exe: "C:/Program Files/Mozilla Firefox/firefox.exe",
  args: "-no-remote",
  shown_keys: { "": "4" } as Record<string, string>,
};

function answers(list: unknown[], overrides: Record<string, () => Promise<unknown>> = {}) {
  invoke.mockImplementation((cmd: string) => {
    if (cmd in overrides) return overrides[cmd]();
    return Promise.resolve(list);
  });
}

describe("browsers", () => {
  it("asks before removing a browser, and says what is lost", async () => {
    render(<Browsers />);
    await userEvent.click(
      await screen.findByRole("button", { name: "Eliminar Chrome sin extensiones" }),
    );
    expect(invoke).not.toHaveBeenCalledWith("browsers_remove", expect.anything());
    expect(await screen.findByText(/sin destino/)).toBeInTheDocument();

    const ask = screen.getByRole("alertdialog", { name: "Eliminar Chrome sin extensiones" });
    await userEvent.click(within(ask).getByRole("button", { name: "Eliminar" }));
    expect(invoke).toHaveBeenCalledWith("browsers_remove", { id: MINE.id });
  });

  it("shows each profile with its own switch, and sends the one flipped", async () => {
    answers([CHROME, EDGE, ODD]);
    render(<Browsers />);
    const work = await screen.findByRole("switch", {
      name: "Mostrar Google Chrome · Trabajo en el selector",
    });
    const personal = screen.getByRole("switch", {
      name: "Mostrar Google Chrome · Personal en el selector",
    });
    expect(work).toHaveAttribute("aria-checked", "false");
    expect(personal).toHaveAttribute("aria-checked", "true");
    expect(screen.queryByRole("list", { name: "Microsoft Edge" })).not.toBeInTheDocument();
    await userEvent.click(work);
    expect(invoke).toHaveBeenCalledWith("browsers_set_profile_hidden", {
      id: CHROME.id,
      profile: "Profile 1",
      hidden: false,
    });
  });

  it("moves a profile down with its arrow and sends the whole list swapped", async () => {
    answers([CHROME, EDGE, ODD]);
    render(<Browsers />);
    await userEvent.click(
      await screen.findByRole("button", { name: "Bajar Google Chrome · Personal" }),
    );
    expect(invoke).toHaveBeenCalledWith("browsers_reorder_profiles", {
      id: CHROME.id,
      profiles: ["Profile 1", "Default"],
    });
  });

  it("has no arrow up for the first profile nor down for the last", async () => {
    answers([CHROME, EDGE, ODD]);
    render(<Browsers />);
    expect(
      await screen.findByRole("button", { name: "Subir Google Chrome · Personal" }),
    ).toBeDisabled();
    expect(screen.getByRole("button", { name: "Bajar Google Chrome · Trabajo" })).toBeDisabled();
    expect(screen.getByRole("button", { name: "Bajar Google Chrome · Personal" })).toBeEnabled();
    expect(screen.getByRole("button", { name: "Subir Google Chrome · Trabajo" })).toBeEnabled();
  });

  /// Detected and added browsers share one list, so an arrow crosses from one kind to the other.
  it("moves an added browser above a detected one with its arrow up", async () => {
    answers([CHROME, EDGE, ODD, MINE]);
    render(<Browsers />);
    await userEvent.click(
      await screen.findByRole("button", { name: "Subir Chrome sin extensiones" }),
    );
    expect(invoke).toHaveBeenCalledWith("browsers_reorder", {
      ids: [CHROME.id, EDGE.id, MINE.id, ODD.id],
    });
  });

  it("moves the last detected browser below the added one that follows it", async () => {
    answers([CHROME, EDGE, ODD, MINE]);
    render(<Browsers />);
    await userEvent.click(await screen.findByRole("button", { name: "Bajar Navegador raro" }));
    expect(invoke).toHaveBeenCalledWith("browsers_reorder", {
      ids: [CHROME.id, EDGE.id, MINE.id, ODD.id],
    });
  });

  it("lets an added browser reach the first place", async () => {
    answers([CHROME, MINE, ODD]);
    render(<Browsers />);
    await userEvent.click(
      await screen.findByRole("button", { name: "Subir Chrome sin extensiones" }),
    );
    expect(invoke).toHaveBeenCalledWith("browsers_reorder", {
      ids: [MINE.id, CHROME.id, ODD.id],
    });
  });

  it("drops a dragged browser above the one it lands on", async () => {
    answers([MINE, CHROME, EDGE, ODD]);
    render(<Browsers />);
    const odd = (await screen.findByText("Navegador raro")).closest("[draggable]") as Element;
    const chrome = screen.getByText("Google Chrome").closest("[draggable]") as Element;
    fireEvent.dragStart(odd);
    dragOver(chrome, 0);
    fireEvent.drop(chrome);
    expect(invoke).toHaveBeenCalledWith("browsers_reorder", {
      ids: [MINE.id, ODD.id, CHROME.id, EDGE.id],
    });
  });

  it("drops below the one it lands on when let go over its lower half", async () => {
    answers([MINE, CHROME, EDGE, ODD]);
    render(<Browsers />);
    const chrome = (await screen.findByText("Google Chrome")).closest("[draggable]") as Element;
    const edge = screen.getByText("Microsoft Edge").closest("[draggable]") as Element;
    vi.spyOn(edge, "getBoundingClientRect").mockReturnValue(new DOMRect(0, -40, 300, 40));
    fireEvent.dragStart(chrome);
    dragOver(edge, 0);
    fireEvent.drop(edge);
    expect(invoke).toHaveBeenCalledWith("browsers_reorder", {
      ids: [MINE.id, EDGE.id, CHROME.id, ODD.id],
    });
  });

  it("drops an added browser above the detected one it lands on", async () => {
    answers([CHROME, EDGE, ODD, MINE]);
    render(<Browsers />);
    const mine = (await screen.findByText(/Agregado por ti/)).closest("[draggable]") as Element;
    const edge = screen.getByText("Microsoft Edge").closest("[draggable]") as Element;
    fireEvent.dragStart(mine);
    dragOver(edge, 0);
    fireEvent.drop(edge);
    expect(invoke).toHaveBeenCalledWith("browsers_reorder", {
      ids: [CHROME.id, MINE.id, EDGE.id, ODD.id],
    });
  });

  it("drops a detected browser below the added one it lands on", async () => {
    answers([CHROME, MINE, EDGE, ODD]);
    render(<Browsers />);
    const chrome = (await screen.findByText("Google Chrome")).closest("[draggable]") as Element;
    const mine = screen.getByText(/Agregado por ti/).closest("[draggable]") as Element;
    vi.spyOn(mine, "getBoundingClientRect").mockReturnValue(new DOMRect(0, -40, 300, 40));
    fireEvent.dragStart(chrome);
    dragOver(mine, 0);
    fireEvent.drop(mine);
    expect(invoke).toHaveBeenCalledWith("browsers_reorder", {
      ids: [MINE.id, CHROME.id, EDGE.id, ODD.id],
    });
  });

  it("keeps the focus on the arrow that was pressed once the list comes back", async () => {
    answers([CHROME, EDGE, ODD, MINE], {
      browsers_reorder: () => Promise.resolve([EDGE, CHROME, ODD, MINE]),
    });
    render(<Browsers />);
    await userEvent.click(await screen.findByRole("button", { name: "Bajar Google Chrome" }));
    await waitFor(() =>
      expect(document.activeElement).toBe(
        screen.getByRole("button", { name: "Bajar Google Chrome" }),
      ),
    );
  });

  /// The arrow pressed turns off when its row reaches an end, so focus moves to the other one.
  it("moves the focus to the other arrow when the row reaches the first place", async () => {
    answers([CHROME, EDGE, ODD, MINE], {
      browsers_reorder: () => Promise.resolve([EDGE, CHROME, ODD, MINE]),
    });
    render(<Browsers />);
    await userEvent.click(await screen.findByRole("button", { name: "Subir Microsoft Edge" }));
    await waitFor(() =>
      expect(screen.getByRole("button", { name: "Subir Microsoft Edge" })).toBeDisabled(),
    );
    await waitFor(() =>
      expect(document.activeElement).toBe(
        screen.getByRole("button", { name: "Bajar Microsoft Edge" }),
      ),
    );
  });

  it("does not take the focus to an arrow when the move failed and a later list arrives", async () => {
    answers([CHROME, EDGE, ODD, MINE], {
      browsers_reorder: () => Promise.reject("browserNoProgram"),
    });
    render(<Browsers />);
    await userEvent.click(await screen.findByRole("button", { name: "Subir Microsoft Edge" }));
    await screen.findByText("No hay ningún programa en esa ruta");
    answers([CHROME, EDGE, ODD, MINE], {
      browsers_set_hidden: () => Promise.resolve([CHROME, EDGE, ODD, MINE]),
    });
    const toggle = screen.getByRole("switch", { name: "Mostrar Google Chrome en el selector" });
    await userEvent.click(toggle);
    await waitFor(() =>
      expect(invoke).toHaveBeenCalledWith("browsers_set_hidden", expect.anything()),
    );
    await waitFor(() => expect(document.activeElement).toBe(toggle));
  });

  /// Only the two ends of the whole list stop an arrow, wherever the added browsers sit.
  it("disables only the first row's arrow up and the last row's arrow down", async () => {
    answers([CHROME, EDGE, ODD, MINE, MINE2]);
    render(<Browsers />);
    expect(await screen.findByRole("button", { name: "Subir Google Chrome" })).toBeDisabled();
    expect(screen.getByRole("button", { name: "Bajar Google Chrome" })).toBeEnabled();
    expect(screen.getByRole("button", { name: "Bajar Navegador raro" })).toBeEnabled();
    expect(screen.getByRole("button", { name: "Subir Chrome sin extensiones" })).toBeEnabled();
    expect(screen.getByRole("button", { name: "Bajar Chrome sin extensiones" })).toBeEnabled();
    expect(screen.getByRole("button", { name: "Subir Firefox limpio" })).toBeEnabled();
    expect(screen.getByRole("button", { name: "Bajar Firefox limpio" })).toBeDisabled();
  });

  it("lets a detected browser go up when an added one is first", async () => {
    answers([MINE, CHROME, EDGE, MINE2]);
    render(<Browsers />);
    expect(
      await screen.findByRole("button", { name: "Subir Chrome sin extensiones" }),
    ).toBeDisabled();
    expect(screen.getByRole("button", { name: "Subir Google Chrome" })).toBeEnabled();
    expect(screen.getByRole("button", { name: "Bajar Microsoft Edge" })).toBeEnabled();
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

  beforeEach(() => {
    invoke.mockReset();
    answers([CHROME, EDGE, ODD, MINE]);
  });

  it("marks the browsers the user added, and only those, in one list", async () => {
    answers([CHROME, EDGE, ODD, MINE, MINE2]);
    render(<Browsers />);
    expect(await screen.findByText("En el selector, en este orden")).toBeInTheDocument();
    expect(screen.queryByText("Detectados en el equipo")).toBeNull();
    expect(screen.queryByText("Agregados por ti")).toBeNull();
    expect(screen.getAllByText(/Agregado por ti/)).toHaveLength(2);
    expect(screen.getByText(`Agregado por ti · ${MINE.exe}`)).toBeInTheDocument();
    expect(screen.getByText(`Agregado por ti · ${MINE2.exe}`)).toBeInTheDocument();
    expect(screen.getByText("2 perfiles · admite ventana privada")).toBeInTheDocument();
  });

  it("shows the notice of no detected browser only when there is none", async () => {
    render(<Browsers />);
    await screen.findByText("Google Chrome");
    expect(screen.queryByText(/no reporta ningún navegador instalado/)).toBeNull();
  });

  it("says no browser was reported when only added ones exist", async () => {
    answers([MINE, MINE2]);
    render(<Browsers />);
    expect(await screen.findByText(/no reporta ningún navegador instalado/)).toBeInTheDocument();
  });

  /// Neither of these two has a second profile, so only the browsers themselves can be reordered.
  it("says rows can be reordered when there are two browsers", async () => {
    answers([ODD, MINE]);
    render(<Browsers />);
    expect(await screen.findByText(/Arrastra para reordenar/)).toBeInTheDocument();
  });

  it("says rows can be reordered when a single browser has two profiles", async () => {
    answers([CHROME]);
    render(<Browsers />);
    expect(await screen.findByText(/Arrastra para reordenar/)).toBeInTheDocument();
  });

  it("says nothing about reordering a single browser without profiles", async () => {
    answers([ODD]);
    render(<Browsers />);
    await screen.findByText("Navegador raro");
    expect(screen.queryByText(/Arrastra para reordenar/)).toBeNull();
  });

  it("says nothing about reordering a single browser with one profile", async () => {
    answers([EDGE]);
    render(<Browsers />);
    await screen.findByText("Microsoft Edge");
    expect(screen.queryByText(/Arrastra para reordenar/)).toBeNull();
  });

  it("says nothing about reordering an empty list", async () => {
    answers([]);
    render(<Browsers />);
    await screen.findByRole("button", { name: "Agregar un navegador" });
    expect(screen.queryByText(/Arrastra para reordenar/)).toBeNull();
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

  it("offers a delete button for each added browser and for no detected one", async () => {
    answers([CHROME, EDGE, ODD, MINE, MINE2]);
    render(<Browsers />);
    await screen.findByText("Google Chrome");
    expect(screen.getAllByRole("button", { name: /^Eliminar / })).toHaveLength(2);
    expect(screen.getByRole("button", { name: "Eliminar Firefox limpio" })).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Eliminar Navegador raro" })).toBeNull();
  });

  it("says how many profiles a browser has and whether it opens private windows", async () => {
    render(<Browsers />);
    expect(await screen.findByText("2 perfiles · admite ventana privada")).toBeInTheDocument();
    expect(
      screen.getByText("1 perfil · admite ventana privada · oculto del selector"),
    ).toBeInTheDocument();
  });

  it("hides a browser from the picker without forgetting it", async () => {
    render(<Browsers />);
    await userEvent.click(
      await screen.findByRole("switch", { name: "Mostrar Google Chrome en el selector" }),
    );
    expect(invoke).toHaveBeenCalledWith("browsers_set_hidden", {
      id: "google-chrome",
      hidden: true,
    });
  });

  it("shows a hidden browser as still listed, only turned off", async () => {
    render(<Browsers />);
    const toggle = await screen.findByRole("switch", {
      name: "Mostrar Microsoft Edge en el selector",
    });
    expect(toggle).toHaveAttribute("aria-checked", "false");
  });

  /// A detected browser has no delete button at all: removing it would only
  /// last until the next scan.
  it("only offers to delete the browsers the user added", async () => {
    render(<Browsers />);
    await screen.findByText("Google Chrome");
    expect(screen.queryByRole("button", { name: "Eliminar Google Chrome" })).toBeNull();
    expect(
      screen.getByRole("button", { name: "Eliminar Chrome sin extensiones" }),
    ).toBeInTheDocument();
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

  it("says which browsers cannot open a private window at all", async () => {
    render(<Browsers />);
    expect(await screen.findByText("Sin perfiles · sin ventana privada")).toBeInTheDocument();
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

  /// Duplicating a detected browser is how one binary becomes two entries with
  /// different arguments, so it cannot be limited to the custom ones.
  it("can duplicate a detected browser, not only a custom one", async () => {
    render(<Browsers />);
    await userEvent.click(await screen.findByRole("button", { name: "Duplicar Google Chrome" }));
    expect(invoke).toHaveBeenCalledWith("browsers_duplicate", { id: "google-chrome" });
  });

  it("sends the whole order when a browser moves, since that is the picker order", async () => {
    render(<Browsers />);
    await userEvent.click(await screen.findByRole("button", { name: "Bajar Google Chrome" }));
    expect(invoke).toHaveBeenCalledWith("browsers_reorder", {
      ids: ["microsoft-edge", "google-chrome", "odd-browser", "custom-1"],
    });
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

  /// The confirmation promises the hand-added browsers survive, and that was
  /// asserted as text and never as the command that runs.
  it("looks for browsers without wiping anything", async () => {
    render(<Browsers />);
    await userEvent.click(await screen.findByRole("button", { name: "Buscar" }));
    const ask = await screen.findByRole("alertdialog", { name: "Volver a buscar navegadores" });
    await userEvent.click(within(ask).getByRole("button", { name: "Buscar" }));

    expect(invoke).toHaveBeenCalledWith("maintenance_rescan");
    expect(invoke).not.toHaveBeenCalledWith("maintenance_reset", expect.anything());
  });

  it("explains that a rescan keeps what the user set and shows what was hidden", async () => {
    render(<Browsers />);
    await userEvent.click(await screen.findByRole("button", { name: "Buscar" }));
    expect(
      await screen.findByText(/Se conservan los nombres, argumentos, iconos/),
    ).toBeInTheDocument();
    expect(screen.getByText(/agregaste a mano/)).toBeInTheDocument();
  });

  /// «Done» alone reads the same whether a browser appeared or nothing changed.
  it("counts what the rescan found and what it lost, and shows the new list", async () => {
    answers([CHROME, EDGE, ODD, MINE], {
      maintenance_rescan: () => Promise.resolve({ added: 2, removed: 1 }),
    });
    render(<Browsers />);
    await userEvent.click(await screen.findByRole("button", { name: "Buscar" }));
    const ask = await screen.findByRole("alertdialog", { name: "Volver a buscar navegadores" });
    await userEvent.click(within(ask).getByRole("button", { name: "Buscar" }));

    expect(await screen.findByText(/2 nuevos, 1 que ya no están/)).toBeInTheDocument();
    expect(invoke).toHaveBeenCalledWith("browsers_list", {});
  });
});
