import { createEvent, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { answers, CHROME, EDGE, invoke, MINE, MINE2, ODD } from "../../tests/browsers";
import Browsers from "./List";

function dragOver(row: Element, clientY: number) {
  const over = createEvent.dragOver(row);
  Object.defineProperty(over, "clientY", { value: clientY });
  fireEvent(row, over);
}

vi.mock("@tauri-apps/api/core", async () => (await import("../../tests/browsers")).core);

// The real detail screen is another suite's business: this stand-in shows what the list hands it.
vi.mock("./Detail", () => ({
  default: ({
    browser,
    others,
    run,
    onBack,
  }: {
    browser: { name: string };
    others: { id: string }[];
    run: (command: string) => void;
    onBack: () => void;
  }) => (
    <div>
      <p>{`Detalle de ${browser.name}`}</p>
      <p>{`Otros: ${others.map((o) => o.id).join(",")}`}</p>
      <button type="button" onClick={onBack}>
        Cerrar detalle
      </button>
      <button type="button" onClick={() => run("browsers_list")}>
        Recargar lista
      </button>
    </div>
  ),
}));

// Both profiles shown, so the keys form a range.
const CHROME_ALL = {
  ...CHROME,
  profiles: CHROME.profiles.map((p) => ({ ...p, hidden: false })),
  hidden_profiles: [] as string[],
};

const WITH_PICTURE = {
  ...CHROME,
  id: "with-picture",
  name: "Con foto",
  short: "Con foto",
  profiles: [
    { ...CHROME.profiles[0], picture: "data:image/png;base64,AAAA" },
    { ...CHROME.profiles[1], hidden: true },
  ],
};

const ALL_PROFILES_HIDDEN = {
  ...CHROME,
  id: "all-hidden",
  name: "Todo oculto",
  short: "Todo oculto",
  profiles: CHROME.profiles.map((p) => ({ ...p, hidden: true })),
};

const VISIBLE = [CHROME_ALL, ODD, MINE];

function rowOf(name: string) {
  return screen.getByText(name, { selector: "p" }).closest("[draggable]") as HTMLElement;
}

describe("browsers", () => {
  beforeEach(() => {
    invoke.mockReset();
    answers([CHROME, EDGE, ODD, MINE]);
  });

  /// Detected and added browsers share one list, so an arrow crosses from one kind to the other.
  it("moves an added browser above a detected one with its arrow up", async () => {
    render(<Browsers />);
    await userEvent.click(
      await screen.findByRole("button", { name: "Subir Chrome sin extensiones" }),
    );
    expect(invoke).toHaveBeenCalledWith("browsers_reorder", {
      ids: [CHROME.id, EDGE.id, MINE.id, ODD.id],
    });
  });

  it("moves the last detected browser below the added one that follows it", async () => {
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

  it("sends the whole order when a browser moves, since that is the picker order", async () => {
    render(<Browsers />);
    await userEvent.click(await screen.findByRole("button", { name: "Bajar Google Chrome" }));
    expect(invoke).toHaveBeenCalledWith("browsers_reorder", {
      ids: ["microsoft-edge", "google-chrome", "odd-browser", "custom-1"],
    });
  });

  it("drops a dragged browser above the one it lands on", async () => {
    answers([MINE, CHROME, EDGE, ODD]);
    render(<Browsers />);
    await screen.findByText("Navegador raro", { selector: "p" });
    const odd = rowOf("Navegador raro");
    const chrome = rowOf("Google Chrome");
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
    await screen.findByText("Google Chrome");
    const chrome = rowOf("Google Chrome");
    const edge = rowOf("Microsoft Edge");
    vi.spyOn(edge, "getBoundingClientRect").mockReturnValue(new DOMRect(0, -40, 300, 40));
    fireEvent.dragStart(chrome);
    dragOver(edge, 0);
    fireEvent.drop(edge);
    expect(invoke).toHaveBeenCalledWith("browsers_reorder", {
      ids: [MINE.id, EDGE.id, CHROME.id, ODD.id],
    });
  });

  it("drops an added browser above the detected one it lands on", async () => {
    render(<Browsers />);
    await screen.findByText("Google Chrome");
    const mine = rowOf("Chrome sin extensiones");
    const edge = rowOf("Microsoft Edge");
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
    await screen.findByText("Google Chrome");
    const chrome = rowOf("Google Chrome");
    const mine = rowOf("Chrome sin extensiones");
    vi.spyOn(mine, "getBoundingClientRect").mockReturnValue(new DOMRect(0, -40, 300, 40));
    fireEvent.dragStart(chrome);
    dragOver(mine, 0);
    fireEvent.drop(mine);
    expect(invoke).toHaveBeenCalledWith("browsers_reorder", {
      ids: [MINE.id, CHROME.id, EDGE.id, ODD.id],
    });
  });

  it("does not reorder when a browser is dropped where it already is", async () => {
    render(<Browsers />);
    await screen.findByText("Google Chrome");
    const chrome = rowOf("Google Chrome");
    const edge = rowOf("Microsoft Edge");
    fireEvent.dragStart(chrome);
    dragOver(edge, 0);
    fireEvent.drop(edge);
    expect(invoke).not.toHaveBeenCalledWith("browsers_reorder", expect.anything());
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

  it("offers a delete button for each added browser and for no detected one", async () => {
    answers([CHROME, EDGE, ODD, MINE, MINE2]);
    render(<Browsers />);
    await screen.findByText("Google Chrome");
    expect(screen.getAllByRole("button", { name: /^Eliminar / })).toHaveLength(2);
    expect(screen.getByRole("button", { name: "Eliminar Firefox limpio" })).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Eliminar Navegador raro" })).toBeNull();
  });

  /// Duplicating a detected browser is how one binary becomes two entries with
  /// different arguments, so it cannot be limited to the custom ones.
  it("can duplicate a detected browser, not only a custom one", async () => {
    render(<Browsers />);
    await userEvent.click(await screen.findByRole("button", { name: "Duplicar Google Chrome" }));
    expect(invoke).toHaveBeenCalledWith("browsers_duplicate", { id: "google-chrome" });
  });

  it("saves an edit against the browser being edited", async () => {
    render(<Browsers />);
    await userEvent.click(
      await screen.findByRole("button", { name: "Editar Chrome sin extensiones" }),
    );
    const name = screen.getByLabelText("Nombre");
    expect(name).toHaveValue("Chrome sin extensiones");
    await userEvent.type(name, " 2");
    await userEvent.click(screen.getByRole("button", { name: "Guardar" }));
    expect(invoke).toHaveBeenCalledWith("browsers_update", {
      id: MINE.id,
      edit: expect.objectContaining({ name: "Chrome sin extensiones 2" }),
    });
  });

  it("describes each row by its profiles shown and its private window", async () => {
    render(<Browsers />);
    expect(
      await screen.findByText("1 de 2 perfiles en el selector · ventana privada"),
    ).toBeInTheDocument();
    expect(screen.getByText("1 de 1 perfil en el selector · ventana privada")).toBeInTheDocument();
    expect(screen.getByText("un solo perfil · sin ventana privada")).toBeInTheDocument();
  });

  it("says an added browser was added by the user, with its program", async () => {
    answers([CHROME, EDGE, ODD, MINE, MINE2]);
    render(<Browsers />);
    expect(await screen.findByText(`Agregado por ti · ${MINE.exe}`)).toBeInTheDocument();
    expect(screen.getByText(`Agregado por ti · ${MINE2.exe}`)).toBeInTheDocument();
    expect(screen.getAllByText(/Agregado por ti/)).toHaveLength(2);
  });

  it("shows the full name and, apart, the short name the picker uses", async () => {
    render(<Browsers />);
    expect(await screen.findByText("Google Chrome")).toBeInTheDocument();
    expect(screen.getByText("Chrome")).toBeInTheDocument();
    expect(screen.getByText("Edge")).toBeInTheDocument();
    expect(screen.getAllByTitle("Nombre que muestra el selector")).toHaveLength(4);
  });

  it("shows each profile as an avatar: a picture, or its initial on its color", async () => {
    answers([WITH_PICTURE]);
    render(<Browsers />);
    const row = (await screen.findByText("Con foto", { selector: "p" })).closest(
      "[draggable]",
    ) as HTMLElement;
    expect(row.querySelector('img[src="data:image/png;base64,AAAA"]')).not.toBeNull();
    const initial = screen.getByText("T");
    expect(initial).toHaveStyle({ background: "#3b74f2" });
    expect(screen.queryByText("P")).toBeNull();
  });

  it("dims the avatar of a hidden profile and not the others", async () => {
    answers([CHROME_ALL, { ...CHROME, id: "two", name: "Dos", profiles: CHROME.profiles }]);
    render(<Browsers />);
    await screen.findByText("Google Chrome");
    const avatars = screen.getAllByText(/^[PT]$/);
    expect(avatars).toHaveLength(4);
    expect(avatars[0].className).not.toContain("opacity-35");
    expect(avatars[1].className).not.toContain("opacity-35");
    expect(avatars[2].className).not.toContain("opacity-35");
    expect(avatars[3].className).toContain("opacity-35");
  });

  it("shows no avatars for a browser without profiles", async () => {
    answers([ODD]);
    render(<Browsers />);
    const row = (await screen.findByText("Navegador raro", { selector: "p" })).closest(
      "[draggable]",
    ) as HTMLElement;
    expect(row.querySelector("[aria-hidden='true']")).toBeNull();
  });

  it("shows the range of keys of the profiles shown, one key, or none", async () => {
    answers([CHROME_ALL, ODD, { ...CHROME, id: "off", name: "Apagado", hidden: true }]);
    render(<Browsers />);
    await screen.findByText("Google Chrome");
    expect(screen.getByText("1–W")).toBeInTheDocument();
    expect(screen.getByText("2")).toBeInTheDocument();
    const off = rowOf("Apagado");
    expect(off.querySelector("kbd")).toBeNull();
  });

  it("lists every key of the range in the title of the key badge", async () => {
    answers([CHROME_ALL]);
    render(<Browsers />);
    expect(await screen.findByText("1–W")).toHaveAttribute("title", "1 W");
  });

  it("leaves a hidden profile's key out of the range", async () => {
    answers([CHROME]);
    render(<Browsers />);
    await screen.findByText("Google Chrome");
    expect(screen.getByText("1")).toBeInTheDocument();
    expect(screen.queryByText(/1–W/)).toBeNull();
  });

  it("shows no keys for a browser whose profiles are all hidden", async () => {
    answers([ALL_PROFILES_HIDDEN]);
    render(<Browsers />);
    await screen.findByText("Todo oculto", { selector: "p" });
    const row = rowOf("Todo oculto");
    expect(row.querySelector("kbd")).toBeNull();
    expect(
      screen.getByText("0 de 2 perfiles en el selector · ventana privada"),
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

  it("shows the intro text and the buttons of the header", async () => {
    render(<Browsers />);
    expect(
      await screen.findByText(/El orden de esta lista es el del selector/),
    ).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Volver a buscar" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Agregar un navegador" })).toBeInTheDocument();
  });

  describe("detail", () => {
    it("opens the browser's screen in place of the list", async () => {
      render(<Browsers />);
      await userEvent.click(
        await screen.findByRole("button", { name: "Perfiles y opciones de Google Chrome" }),
      );
      expect(screen.getByText("Detalle de Google Chrome")).toBeInTheDocument();
      expect(screen.queryByText("Navegador raro", { selector: "p" })).toBeNull();
      expect(screen.queryByRole("button", { name: "Agregar un navegador" })).toBeNull();
    });

    it("hands the screen the other browsers, not the one that is open", async () => {
      render(<Browsers />);
      await userEvent.click(
        await screen.findByRole("button", { name: "Perfiles y opciones de Microsoft Edge" }),
      );
      expect(
        screen.getByText(`Otros: ${[CHROME.id, ODD.id, MINE.id].join(",")}`),
      ).toBeInTheDocument();
    });

    it("goes back to the list with the focus on the button that opened it", async () => {
      render(<Browsers />);
      await userEvent.click(
        await screen.findByRole("button", { name: "Perfiles y opciones de Navegador raro" }),
      );
      await userEvent.click(screen.getByRole("button", { name: "Cerrar detalle" }));
      const again = await screen.findByRole("button", {
        name: "Perfiles y opciones de Navegador raro",
      });
      await waitFor(() => expect(document.activeElement).toBe(again));
    });

    it("goes back to the list when the open browser is no longer in it", async () => {
      render(<Browsers />);
      await userEvent.click(
        await screen.findByRole("button", { name: "Perfiles y opciones de Google Chrome" }),
      );
      answers([EDGE, ODD, MINE]);
      await userEvent.click(screen.getByRole("button", { name: "Recargar lista" }));
      expect(await screen.findByText("Navegador raro", { selector: "p" })).toBeInTheDocument();
      expect(screen.queryByText("Detalle de Google Chrome")).toBeNull();
      expect(screen.queryByText("Google Chrome")).toBeNull();
    });

    it("stays on the screen when the list reloads and the browser is still there", async () => {
      render(<Browsers />);
      await userEvent.click(
        await screen.findByRole("button", { name: "Perfiles y opciones de Google Chrome" }),
      );
      await userEvent.click(screen.getByRole("button", { name: "Recargar lista" }));
      await waitFor(() => expect(invoke).toHaveBeenCalledTimes(3));
      expect(screen.getByText("Detalle de Google Chrome")).toBeInTheDocument();
    });
  });

  describe("rescan", () => {
    it("looks for browsers with no confirmation, counts, and shows the new list", async () => {
      answers([CHROME, EDGE, ODD, MINE], {
        maintenance_rescan: () => Promise.resolve({ added: 2, removed: 1 }),
      });
      render(<Browsers />);
      await userEvent.click(await screen.findByRole("button", { name: "Volver a buscar" }));
      expect(screen.queryByRole("alertdialog")).toBeNull();
      const status = await screen.findByRole("status");
      expect(status).toHaveTextContent(
        "Búsqueda terminada · Nuevos: 2 · Ya no están: 1. Lo que ocultaste sigue oculto.",
      );
      expect(invoke).toHaveBeenCalledWith("maintenance_rescan");
      await waitFor(() =>
        expect(invoke.mock.calls.filter(([c]) => c === "browsers_list")).toHaveLength(2),
      );
    });

    it("shows the notice only once the new list has arrived, after the rescan", async () => {
      let arrive: (list: unknown) => void = () => {};
      const later = new Promise((r) => {
        arrive = r;
      });
      let calls = 0;
      invoke.mockImplementation((cmd: string) => {
        if (cmd === "maintenance_rescan") return Promise.resolve({ added: 1, removed: 0 });
        if (cmd === "browsers_list") return ++calls === 1 ? Promise.resolve([CHROME]) : later;
        return Promise.resolve([CHROME]);
      });
      render(<Browsers />);
      await userEvent.click(await screen.findByRole("button", { name: "Volver a buscar" }));
      await waitFor(() => expect(calls).toBe(2));
      expect(screen.queryByRole("status")).toBeNull();
      arrive([CHROME]);
      expect(await screen.findByRole("status")).toHaveTextContent("Nuevos: 1");
      const names = invoke.mock.calls.map(([c]) => c);
      expect(names.indexOf("maintenance_rescan")).toBeLessThan(names.lastIndexOf("browsers_list"));
    });

    it("drops the notice when another list arrives", async () => {
      answers([CHROME, EDGE, ODD, MINE]);
      render(<Browsers />);
      await userEvent.click(await screen.findByRole("button", { name: "Volver a buscar" }));
      await screen.findByRole("status");
      await userEvent.click(
        screen.getByRole("switch", { name: "Mostrar Google Chrome en el selector" }),
      );
      await waitFor(() => expect(screen.queryByRole("status")).toBeNull());
    });

    it("counts zero when the answer carries no numbers", async () => {
      answers([CHROME, EDGE, ODD, MINE], { maintenance_rescan: () => Promise.resolve(null) });
      render(<Browsers />);
      await userEvent.click(await screen.findByRole("button", { name: "Volver a buscar" }));
      expect(await screen.findByRole("status")).toHaveTextContent("Nuevos: 0 · Ya no están: 0");
    });

    it("never shows what was hidden and never wipes anything", async () => {
      render(<Browsers />);
      await userEvent.click(await screen.findByRole("button", { name: "Volver a buscar" }));
      await screen.findByRole("status");
      expect(invoke).toHaveBeenCalledWith("maintenance_rescan");
      expect(invoke).not.toHaveBeenCalledWith("browsers_show_all");
      expect(invoke).not.toHaveBeenCalledWith("browsers_show_all", expect.anything());
      expect(invoke).not.toHaveBeenCalledWith("maintenance_reset");
      expect(invoke).not.toHaveBeenCalledWith("maintenance_reset", expect.anything());
    });

    it("says why it failed and shows no result", async () => {
      answers([CHROME], { maintenance_rescan: () => Promise.reject("browserNoProgram") });
      render(<Browsers />);
      await userEvent.click(await screen.findByRole("button", { name: "Volver a buscar" }));
      expect(await screen.findByText("No hay ningún programa en esa ruta")).toBeInTheDocument();
      expect(screen.queryByRole("status")).toBeNull();
      expect(screen.getByRole("button", { name: "Volver a buscar" })).toBeEnabled();
    });
  });

  describe("add", () => {
    it("opens the form and sends the new browser", async () => {
      render(<Browsers />);
      await userEvent.click(await screen.findByRole("button", { name: "Agregar un navegador" }));
      await userEvent.type(screen.getByLabelText("Nombre"), "Mío");
      await userEvent.type(screen.getByLabelText("Ruta del ejecutable"), "C:/mio.exe");
      await userEvent.click(screen.getByRole("button", { name: "Guardar" }));
      expect(invoke).toHaveBeenCalledWith("browsers_add", {
        edit: expect.objectContaining({ name: "Mío", exe: "C:/mio.exe" }),
      });
    });

    it("keeps the form open and shows the error when adding fails", async () => {
      answers([CHROME], { browsers_add: () => Promise.reject("browserNoProgram") });
      render(<Browsers />);
      await userEvent.click(await screen.findByRole("button", { name: "Agregar un navegador" }));
      await userEvent.type(screen.getByLabelText("Nombre"), "Mío");
      await userEvent.type(screen.getByLabelText("Ruta del ejecutable"), "C:/nada.exe");
      await userEvent.click(screen.getByRole("button", { name: "Guardar" }));
      expect(await screen.findByText("No hay ningún programa en esa ruta")).toBeInTheDocument();
      expect(screen.getByLabelText("Nombre")).toHaveValue("Mío");
    });

    it("closes the form on cancel without sending anything", async () => {
      render(<Browsers />);
      await userEvent.click(await screen.findByRole("button", { name: "Agregar un navegador" }));
      await userEvent.click(screen.getByRole("button", { name: "Cancelar" }));
      expect(screen.queryByLabelText("Nombre")).toBeNull();
      expect(invoke).not.toHaveBeenCalledWith("browsers_add", expect.anything());
    });
  });

  describe("picker organization", () => {
    it("reads grouped from the preferences, and grouped when they say nothing", async () => {
      render(<Browsers />);
      expect(await screen.findByRole("radio", { name: "Agrupados" })).toBeChecked();
      expect(screen.getByText(/Cada navegador ocupa un lugar/)).toBeInTheDocument();
      expect(invoke).toHaveBeenCalledWith("prefs_get");
    });

    it("reads separate when the preferences turn grouping off", async () => {
      answers([CHROME], { prefs_get: () => Promise.resolve({ prefs: { group_profiles: false } }) });
      render(<Browsers />);
      await waitFor(() =>
        expect(screen.getByRole("radio", { name: "Por separado" })).toBeChecked(),
      );
      expect(screen.getByText(/Cada perfil ocupa su propio lugar/)).toBeInTheDocument();
    });

    it("saves the new layout and changes the note", async () => {
      answers([CHROME], {
        browsers_set_grouped: () => Promise.resolve({ prefs: { group_profiles: false } }),
      });
      render(<Browsers />);
      await userEvent.click(await screen.findByRole("radio", { name: "Por separado" }));
      expect(invoke).toHaveBeenCalledWith("browsers_set_grouped", { grouped: false });
      await waitFor(() =>
        expect(screen.getByRole("radio", { name: "Por separado" })).toBeChecked(),
      );
      expect(screen.getByText(/Cada perfil ocupa su propio lugar/)).toBeInTheDocument();
    });

    it("goes back to the previous value and says why when saving fails", async () => {
      answers([CHROME], { browsers_set_grouped: () => Promise.reject("browserNoProgram") });
      render(<Browsers />);
      await userEvent.click(await screen.findByRole("radio", { name: "Por separado" }));
      expect(await screen.findByText("No hay ningún programa en esa ruta")).toBeInTheDocument();
      expect(screen.getByRole("radio", { name: "Agrupados" })).toBeChecked();
      expect(screen.getByText(/Cada navegador ocupa un lugar/)).toBeInTheDocument();
    });

    it("keeps the choice made before a slow preferences answer arrives", async () => {
      let late: (v: unknown) => void = () => {};
      const slow = new Promise((r) => {
        late = r;
      });
      answers([CHROME], {
        prefs_get: () => slow,
        browsers_set_grouped: () => Promise.resolve({ prefs: { group_profiles: false } }),
      });
      render(<Browsers />);
      await userEvent.click(await screen.findByRole("radio", { name: "Por separado" }));
      await waitFor(() =>
        expect(screen.getByRole("radio", { name: "Por separado" })).toBeChecked(),
      );
      late({ prefs: { group_profiles: true } });
      await new Promise((r) => setTimeout(r, 20));
      expect(screen.getByRole("radio", { name: "Por separado" })).toBeChecked();
    });

    it("shows the error when the preferences cannot be read", async () => {
      answers([CHROME], { prefs_get: () => Promise.reject("browserNoProgram") });
      render(<Browsers />);
      expect(await screen.findByText("No hay ningún programa en esa ruta")).toBeInTheDocument();
    });

    it("always says short names are on", async () => {
      render(<Browsers />);
      expect(await screen.findByText("Siempre")).toBeInTheDocument();
    });
  });

  describe("on this computer", () => {
    it("offers to show everything when a browser is hidden", async () => {
      render(<Browsers />);
      expect(await screen.findByRole("button", { name: "Mostrar todo" })).toBeInTheDocument();
    });

    it("offers it when only a profile is hidden", async () => {
      answers([CHROME, ODD]);
      render(<Browsers />);
      expect(await screen.findByRole("button", { name: "Mostrar todo" })).toBeInTheDocument();
    });

    it("does not offer it when nothing is hidden", async () => {
      answers(VISIBLE);
      render(<Browsers />);
      await screen.findByText("Google Chrome");
      expect(screen.queryByRole("button", { name: "Mostrar todo" })).toBeNull();
    });

    it("shows everything again, with the list that comes back and a notice", async () => {
      answers([CHROME, EDGE, ODD, MINE], { browsers_show_all: () => Promise.resolve(VISIBLE) });
      render(<Browsers />);
      await userEvent.click(await screen.findByRole("button", { name: "Mostrar todo" }));
      expect(invoke).toHaveBeenCalledWith("browsers_show_all");
      expect(await screen.findByRole("status")).toHaveTextContent("Todo vuelve a mostrarse");
      expect(screen.queryByText("Microsoft Edge")).toBeNull();
      expect(
        screen.getByText("2 de 2 perfiles en el selector · ventana privada"),
      ).toBeInTheDocument();
      expect(screen.queryByRole("button", { name: "Mostrar todo" })).toBeNull();
    });

    it("says why when showing everything fails", async () => {
      answers([CHROME, EDGE], { browsers_show_all: () => Promise.reject("browserNoProgram") });
      render(<Browsers />);
      await userEvent.click(await screen.findByRole("button", { name: "Mostrar todo" }));
      expect(await screen.findByText("No hay ningún programa en esa ruta")).toBeInTheDocument();
      expect(screen.queryByRole("status")).toBeNull();
    });

    it("drops the show-all notice when another list arrives", async () => {
      answers([CHROME, EDGE, ODD, MINE], { browsers_show_all: () => Promise.resolve(VISIBLE) });
      render(<Browsers />);
      await userEvent.click(await screen.findByRole("button", { name: "Mostrar todo" }));
      await screen.findByRole("status");
      await userEvent.click(
        screen.getByRole("switch", { name: "Mostrar Google Chrome en el selector" }),
      );
      await waitFor(() => expect(screen.queryByRole("status")).toBeNull());
    });

    it("previews the picker", async () => {
      render(<Browsers />);
      await userEvent.click(await screen.findByRole("button", { name: "Ver en el selector" }));
      expect(invoke).toHaveBeenCalledWith("picker_preview");
    });

    it("says why when the preview fails", async () => {
      answers([CHROME], { picker_preview: () => Promise.reject("browserNoProgram") });
      render(<Browsers />);
      await userEvent.click(await screen.findByRole("button", { name: "Ver en el selector" }));
      expect(await screen.findByText("No hay ningún programa en esa ruta")).toBeInTheDocument();
    });
  });
});
