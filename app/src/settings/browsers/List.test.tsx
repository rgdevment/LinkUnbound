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

describe("browsers", () => {
  beforeEach(() => {
    invoke.mockReset();
    answers([CHROME, EDGE, ODD, MINE]);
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

  it("says which browsers cannot open a private window at all", async () => {
    render(<Browsers />);
    expect(await screen.findByText("Sin perfiles · sin ventana privada")).toBeInTheDocument();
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
