import {
  act,
  createEvent,
  fireEvent,
  render,
  screen,
  waitFor,
  within,
} from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { answers, CHROME, EDGE, invoke, MINE, MINE2, ODD } from "../../tests/browsers";
import { page, said } from "../../tests/page";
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
  profiles_guarded: null as "unasked" | "refused" | null,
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

// Four profiles with the keys the picker would hand them in a row.
const FOUR = {
  ...CHROME,
  id: "four",
  name: "Cuatro",
  profiles: ["1", "2", "3", "4"].map((key) => ({
    ...CHROME.profiles[0],
    id: `p${key}`,
    name: `Perfil ${key}`,
    key,
  })),
};

const SCATTERED = {
  ...FOUR,
  id: "scattered",
  name: "Salteado",
  profiles: FOUR.profiles.map((p, at) => ({ ...p, key: ["1", "3", "Q", "Z"][at] })),
};

const FIVE = [CHROME, EDGE, ODD, MINE, MINE2];

function rowOf(name: string) {
  return screen.getByText(name, { selector: "p" }).closest("[draggable]") as HTMLElement;
}

const show = () => render(page(<Browsers />));
const loaded = () => screen.findByText("En este equipo");
const grip = (name: string) =>
  screen.getByRole("button", { name: new RegExp(`^Ordenar ${name}\\.`) });
const toggle = (name: string) =>
  screen.getByRole("switch", { name: `Mostrar ${name} en el selector` });
const opener = (name: string) =>
  screen.getByRole("button", { name: `Perfiles y opciones de ${name}` });
const addButton = () => screen.getByRole("button", { name: "Agregar un navegador" });
const title = () => screen.getByRole("heading", { level: 1, name: "Navegadores" });
const named = () =>
  screen.getAllByRole("listitem").map((row) => row.querySelector("p")?.textContent);
const asked = (command: string) => invoke.mock.calls.filter(([c]) => c === command);
const alert = () => screen.findByRole("alert");
const grouping = () =>
  screen
    .getAllByRole("group", { name: "Perfiles de un mismo navegador" })
    .find((one) => one.hasAttribute("title")) as HTMLElement;

function held<T>() {
  let answer: (value: T) => void = () => {};
  const promise = new Promise<T>((done) => {
    answer = done;
  });
  return { promise, answer };
}

describe("browsers", () => {
  beforeEach(() => {
    invoke.mockReset();
    answers([CHROME, EDGE, ODD, MINE]);
  });

  /// Detected and added browsers share one list, so an arrow crosses from one kind to the other.
  it.each([
    [
      "moves an added browser above a detected one with the arrow up",
      [CHROME, EDGE, ODD, MINE],
      MINE.name,
      "{ArrowUp}",
      [CHROME.id, EDGE.id, MINE.id, ODD.id],
      "Chrome sin extensiones, posición 3 de 4",
    ],
    [
      "moves the last detected browser below the added one that follows it",
      [CHROME, EDGE, ODD, MINE],
      ODD.name,
      "{ArrowDown}",
      [CHROME.id, EDGE.id, MINE.id, ODD.id],
      "Navegador raro, posición 4 de 4",
    ],
    [
      "lets an added browser reach the first place",
      [CHROME, MINE, ODD],
      MINE.name,
      "{ArrowUp}",
      [MINE.id, CHROME.id, ODD.id],
      "Chrome sin extensiones, posición 1 de 3",
    ],
    [
      "sends the whole order when a browser moves, since that is the picker order",
      [CHROME, EDGE, ODD, MINE, MINE2],
      CHROME.name,
      "{ArrowDown}",
      [EDGE.id, CHROME.id, ODD.id, MINE.id, MINE2.id],
      "Google Chrome, posición 2 de 5",
    ],
  ])("%s", async (_, list, name, key, ids, position) => {
    answers(list);
    show();
    await loaded();
    grip(name).focus();
    await userEvent.keyboard(key);
    expect(invoke).toHaveBeenCalledWith("browsers_reorder", { ids });
    expect(said()).toBe(position);
    expect(grip(name)).toHaveFocus();
  });

  it("counts a second arrow from the order already asked for, before any answer", async () => {
    answers(FIVE, { browsers_reorder: () => new Promise(() => {}) });
    show();
    await loaded();
    grip(CHROME.name).focus();
    await userEvent.keyboard("{ArrowDown}");
    expect(said()).toBe("Google Chrome, posición 2 de 5");
    await userEvent.keyboard("{ArrowDown}");
    expect(said()).toBe("Google Chrome, posición 3 de 5");
    expect(invoke).toHaveBeenLastCalledWith("browsers_reorder", {
      ids: [EDGE.id, ODD.id, CHROME.id, MINE.id, MINE2.id],
    });
    expect(grip(CHROME.name)).toHaveFocus();
  });

  it("moves a row from the menu of its handle and returns the focus to it", async () => {
    answers([CHROME, EDGE, ODD, MINE], {
      browsers_reorder: () => Promise.resolve([EDGE, CHROME, ODD, MINE]),
    });
    show();
    await loaded();
    grip(CHROME.name).focus();
    await userEvent.keyboard("{Enter}");
    expect(screen.getByRole("menuitem", { name: "Bajar" })).toHaveFocus();
    await userEvent.keyboard("{Enter}");
    expect(invoke).toHaveBeenCalledWith("browsers_reorder", {
      ids: [EDGE.id, CHROME.id, ODD.id, MINE.id],
    });
    expect(named()).toEqual([EDGE.name, CHROME.name, ODD.name, MINE.name]);
    expect(grip(CHROME.name)).toHaveFocus();
    expect(said()).toBe("Google Chrome, posición 2 de 4");
  });

  it("closes the menu with Escape, back on the handle, without asking for anything", async () => {
    show();
    await loaded();
    grip(EDGE.name).focus();
    await userEvent.keyboard("{Enter}{Escape}");
    expect(screen.queryByRole("menu")).toBeNull();
    expect(grip(EDGE.name)).toHaveFocus();
    expect(asked("browsers_reorder")).toHaveLength(0);
  });

  it("drops a dragged browser above the one it lands on", async () => {
    answers([MINE, CHROME, EDGE, ODD]);
    show();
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
    show();
    await loaded();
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
    show();
    await loaded();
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
    show();
    await loaded();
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
    show();
    await loaded();
    const chrome = rowOf("Google Chrome");
    const edge = rowOf("Microsoft Edge");
    fireEvent.dragStart(chrome);
    dragOver(edge, 0);
    fireEvent.drop(edge);
    expect(invoke).not.toHaveBeenCalledWith("browsers_reorder", expect.anything());
  });

  it("keeps the focus on the handle once the list comes back, even at an end", async () => {
    answers([CHROME, EDGE, ODD, MINE], {
      browsers_reorder: () => Promise.resolve([EDGE, CHROME, ODD, MINE]),
    });
    show();
    await loaded();
    grip(EDGE.name).focus();
    await userEvent.keyboard("{ArrowUp}");
    await waitFor(() => expect(named()[0]).toBe(EDGE.name));
    expect(grip(EDGE.name)).toHaveFocus();
  });

  it("says why a move failed and does not take the focus back to the handle later", async () => {
    answers([CHROME, EDGE, ODD, MINE], {
      browsers_reorder: () => Promise.reject("browserNoProgram"),
    });
    show();
    await loaded();
    grip(EDGE.name).focus();
    await userEvent.keyboard("{ArrowUp}");
    expect(await alert()).toHaveTextContent("No hay ningún programa en esa ruta");
    await waitFor(() => expect(said()).toBe("Microsoft Edge, posición 2 de 4"));
    await userEvent.click(toggle(CHROME.name));
    await waitFor(() =>
      expect(invoke).toHaveBeenCalledWith("browsers_set_hidden", expect.anything()),
    );
    expect(toggle(CHROME.name)).toHaveFocus();
  });

  /// Only the two ends of the whole list stop a move, wherever the added browsers sit.
  it.each([
    [FIVE, CHROME.name, true, false],
    [FIVE, ODD.name, false, false],
    [FIVE, MINE.name, false, false],
    [FIVE, MINE2.name, false, true],
    [[MINE, CHROME, EDGE, MINE2], MINE.name, true, false],
    [[MINE, CHROME, EDGE, MINE2], CHROME.name, false, false],
    [[MINE, CHROME, EDGE, MINE2], EDGE.name, false, false],
  ])("offers up and down in the menu except at the ends (%#)", async (list, name, up, down) => {
    answers(list);
    show();
    await loaded();
    await userEvent.click(grip(name));
    const items = screen.getAllByRole("menuitem");
    expect(items.map((item) => item.textContent)).toEqual(["Subir↑", "Bajar↓"]);
    expect(items.map((item) => (item as HTMLButtonElement).disabled)).toEqual([up, down]);
  });

  /// Editing, duplicating and removing live on the browser's own screen.
  it("has no edit, duplicate or delete button on a row", async () => {
    answers([CHROME, EDGE, ODD, MINE, MINE2]);
    show();
    await loaded();
    expect(screen.queryByRole("button", { name: /^Editar / })).toBeNull();
    expect(screen.queryByRole("button", { name: /^Duplicar / })).toBeNull();
    expect(screen.queryByRole("button", { name: /^Eliminar / })).toBeNull();
  });

  it.each([
    ["four profiles with keys in a row", FOUR, "4 perfiles · teclas 1 a 4"],
    ["keys that are not in a row, one by one", SCATTERED, "4 perfiles · teclas 1, 3, Q, Z"],
    ["how many of its profiles are shown", CHROME, "1 de 2 perfiles · tecla 1"],
    [
      "a browser without profiles or private window",
      ODD,
      "Un solo perfil · tecla 2 · sin ventana privada",
    ],
    ["a hidden browser, with no keys", EDGE, "Oculto del selector"],
    ["a browser whose profiles are all hidden", ALL_PROFILES_HIDDEN, "0 de 2 perfiles"],
    [
      "a browser added by hand, with its program",
      MINE,
      `Agregado por ti · tecla 3 · sin ventana privada · ${MINE.exe}`,
    ],
  ])("describes %s", async (_, browser, described) => {
    answers([browser]);
    show();
    await loaded();
    expect(screen.getByText(described)).toHaveAttribute("title", described);
  });

  it("shows the full name, without the short one or a key box", async () => {
    show();
    await loaded();
    expect(screen.getByText("Google Chrome")).toBeInTheDocument();
    expect(screen.queryByText("Chrome", { selector: "p" })).toBeNull();
    expect(document.querySelector("kbd")).toBeNull();
  });

  it("shows each profile as an avatar: a picture, or its initial on its color", async () => {
    answers([WITH_PICTURE]);
    show();
    await loaded();
    const row = rowOf("Con foto");
    expect(row.querySelector('img[src="data:image/png;base64,AAAA"]')).not.toBeNull();
    const initial = screen.getByText("T");
    expect(initial).toHaveStyle({ background: "#3b74f2" });
    expect(screen.queryByText("P")).toBeNull();
  });

  it("stacks the avatars: each one overlaps by 4px and sits over the next", async () => {
    answers([
      {
        ...CHROME_ALL,
        profiles: [
          ...CHROME_ALL.profiles,
          { ...CHROME_ALL.profiles[1], id: "Profile 2", name: "Estudio", initial: "E" },
          {
            ...CHROME_ALL.profiles[1],
            id: "Profile 3",
            name: "Otro",
            initial: "O",
            picture: "data:image/png;base64,AAAA",
          },
        ],
      },
    ]);
    show();
    const row = (await screen.findByText("Google Chrome", { selector: "p" })).closest(
      "[draggable]",
    ) as HTMLElement;
    const stack = row.querySelector(".isolate") as HTMLElement;
    expect(stack).not.toBeNull();
    const avatars = Array.from(stack.children) as HTMLElement[];
    expect(avatars).toHaveLength(4);
    expect(avatars.map((a) => a.style.zIndex)).toEqual(["4", "3", "2", "1"]);
    for (const a of avatars) {
      expect(a.className).toContain("-ml-1 ");
      expect(a.className).toContain("first:ml-0");
      expect(a.className).toContain("relative");
    }
  });

  it("dims the avatar of a hidden profile and not the others", async () => {
    answers([CHROME_ALL, { ...CHROME, id: "two", name: "Dos", profiles: CHROME.profiles }]);
    show();
    await loaded();
    const avatars = screen.getAllByText(/^[PT]$/);
    expect(avatars).toHaveLength(4);
    expect(avatars[0].className).not.toContain("opacity-35");
    expect(avatars[1].className).not.toContain("opacity-35");
    expect(avatars[2].className).not.toContain("opacity-35");
    expect(avatars[3].className).toContain("opacity-35");
  });

  it("shows no avatars for a browser without profiles", async () => {
    answers([ODD]);
    show();
    await loaded();
    expect(rowOf("Navegador raro").querySelector(".isolate")).toBeNull();
  });

  it("hides a browser from the picker without forgetting it", async () => {
    show();
    await userEvent.click(
      await screen.findByRole("switch", { name: "Mostrar Google Chrome en el selector" }),
    );
    expect(invoke).toHaveBeenCalledWith("browsers_set_hidden", {
      id: "google-chrome",
      hidden: true,
    });
    expect(toggle("Google Chrome")).toHaveFocus();
  });

  it("shows a hidden browser as still listed, only turned off", async () => {
    show();
    const off = await screen.findByRole("switch", {
      name: "Mostrar Microsoft Edge en el selector",
    });
    expect(off).toHaveAttribute("aria-checked", "false");
  });

  it("shows the notice of no detected browser only when there is none", async () => {
    show();
    await loaded();
    expect(screen.queryByText(/no reporta ningún navegador instalado/)).toBeNull();
  });

  it("says no browser was reported when only added ones exist", async () => {
    answers([MINE, MINE2]);
    show();
    expect(await screen.findByText(/no reporta ningún navegador instalado/)).toBeInTheDocument();
  });

  it("shows the intro text and the buttons of the header", async () => {
    show();
    expect(await screen.findByText("En este orden salen en el selector.")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Volver a buscar" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Agregar un navegador" })).toBeInTheDocument();
  });

  describe("detail", () => {
    it("opens the browser's screen in place of the list", async () => {
      show();
      await loaded();
      await userEvent.click(opener("Google Chrome"));
      expect(screen.getByText("Detalle de Google Chrome")).toBeInTheDocument();
      expect(screen.queryByText("Navegador raro", { selector: "p" })).toBeNull();
      expect(screen.queryByRole("button", { name: "Agregar un navegador" })).toBeNull();
    });

    it("hands the screen the other browsers, not the one that is open", async () => {
      show();
      await loaded();
      await userEvent.click(opener("Microsoft Edge"));
      expect(
        screen.getByText(`Otros: ${[CHROME.id, ODD.id, MINE.id].join(",")}`),
      ).toBeInTheDocument();
    });

    it("goes back to the list with the focus on the button that opened it", async () => {
      show();
      await loaded();
      await userEvent.click(opener("Navegador raro"));
      screen.getByRole("button", { name: "Cerrar detalle" }).focus();
      await userEvent.keyboard("{Enter}");
      await waitFor(() => expect(opener("Navegador raro")).toHaveFocus());
    });

    it("goes back to the list when the open browser is no longer in it", async () => {
      show();
      await loaded();
      await userEvent.click(opener("Google Chrome"));
      answers([EDGE, ODD, MINE]);
      await userEvent.click(screen.getByRole("button", { name: "Recargar lista" }));
      expect(await screen.findByText("Navegador raro", { selector: "p" })).toBeInTheDocument();
      expect(screen.queryByText("Detalle de Google Chrome")).toBeNull();
      expect(screen.queryByText("Google Chrome")).toBeNull();
      expect(opener("Microsoft Edge")).toHaveFocus();
    });

    it("stays on the screen when the list reloads and the browser is still there", async () => {
      show();
      await loaded();
      await userEvent.click(opener("Google Chrome"));
      await userEvent.click(screen.getByRole("button", { name: "Recargar lista" }));
      await waitFor(() => expect(invoke).toHaveBeenCalledTimes(3));
      expect(screen.getByText("Detalle de Google Chrome")).toBeInTheDocument();
    });
  });

  describe("rescan", () => {
    const rescan = () => screen.getByRole("button", { name: "Volver a buscar" });
    const notice = () => screen.findByRole("region", { name: "Búsqueda terminada" });

    it("looks for browsers with no confirmation, counts, and shows the new list", async () => {
      answers([CHROME, EDGE, ODD, MINE], {
        maintenance_rescan: () => Promise.resolve({ added: 2, removed: 1 }),
      });
      show();
      await loaded();
      await userEvent.click(rescan());
      expect(screen.queryByRole("alertdialog")).toBeNull();
      expect(await notice()).toHaveTextContent(
        "Nuevos: 2 · Ya no están: 1. Lo que ocultaste sigue oculto.",
      );
      expect(said()).toBe(
        "Búsqueda terminada. Nuevos: 2 · Ya no están: 1. Lo que ocultaste sigue oculto",
      );
      expect(asked("browsers_list")).toHaveLength(2);
      expect(rescan()).toHaveFocus();
    });

    it("looks off while it searches, keeps the focus and does not search twice", async () => {
      const later = held<unknown>();
      answers([CHROME], { maintenance_rescan: () => later.promise });
      show();
      await loaded();
      rescan().focus();
      await userEvent.keyboard("{Enter}");
      expect(rescan()).toHaveAttribute("aria-disabled", "true");
      expect(rescan()).toHaveFocus();
      await userEvent.keyboard("{Enter}");
      expect(asked("maintenance_rescan")).toHaveLength(1);
      await act(async () => later.answer(null));
      expect(rescan()).toHaveAttribute("aria-disabled", "false");
      expect(rescan()).toHaveFocus();
    });

    it("shows the notice only once the new list has arrived, after the rescan", async () => {
      const later = held<unknown>();
      let calls = 0;
      invoke.mockImplementation((cmd: string) => {
        if (cmd === "maintenance_rescan") return Promise.resolve({ added: 1, removed: 0 });
        if (cmd === "browsers_list")
          return ++calls === 1 ? Promise.resolve([CHROME]) : later.promise;
        return Promise.resolve([CHROME]);
      });
      show();
      await loaded();
      await userEvent.click(rescan());
      await waitFor(() => expect(calls).toBe(2));
      expect(screen.queryByRole("region", { name: "Búsqueda terminada" })).toBeNull();
      await act(async () => later.answer([CHROME]));
      expect(await notice()).toHaveTextContent("Nuevos: 1");
      const names = invoke.mock.calls.map(([c]) => c);
      expect(names.indexOf("maintenance_rescan")).toBeLessThan(names.lastIndexOf("browsers_list"));
    });

    it("counts zero when the answer carries no numbers", async () => {
      answers([CHROME, EDGE, ODD, MINE], { maintenance_rescan: () => Promise.resolve(null) });
      show();
      await loaded();
      await userEvent.click(rescan());
      expect(await notice()).toHaveTextContent("Nuevos: 0 · Ya no están: 0");
    });

    it("never shows what was hidden and never wipes anything", async () => {
      show();
      await loaded();
      await userEvent.click(rescan());
      await notice();
      expect(invoke).toHaveBeenCalledWith("maintenance_rescan");
      expect(asked("browsers_show_all")).toHaveLength(0);
      expect(asked("maintenance_reset")).toHaveLength(0);
    });

    it("says why it failed, as an alert, and shows no result", async () => {
      answers([CHROME], { maintenance_rescan: () => Promise.reject("browserNoProgram") });
      show();
      await loaded();
      await userEvent.click(rescan());
      expect(await alert()).toHaveTextContent("No hay ningún programa en esa ruta");
      expect(screen.queryByRole("region", { name: "Búsqueda terminada" })).toBeNull();
      expect(rescan()).toHaveAttribute("aria-disabled", "false");
      expect(rescan()).toHaveFocus();
    });
  });

  describe("add", () => {
    const name = () => screen.getByLabelText("Nombre");
    async function fill(exe = "C:/mio.exe") {
      show();
      await loaded();
      await userEvent.click(addButton());
      expect(name()).toHaveFocus();
      await userEvent.keyboard("Mío");
      await userEvent.tab();
      await userEvent.keyboard(exe);
    }

    it("sends the new browser once, however many times Enter is pressed before the answer", async () => {
      const later = held<unknown>();
      answers([CHROME], { browsers_add: () => later.promise });
      await fill();
      await userEvent.keyboard("{Enter}{Enter}");
      expect(asked("browsers_add")).toEqual([
        ["browsers_add", { edit: expect.objectContaining({ name: "Mío", exe: "C:/mio.exe" }) }],
      ]);
      await act(async () => later.answer([CHROME, MINE]));
      expect(screen.queryByLabelText("Nombre")).toBeNull();
      expect(addButton()).toHaveFocus();
    });

    it("keeps the form open with what was typed, and says why, when adding fails", async () => {
      answers([CHROME], { browsers_add: () => Promise.reject("browserNoProgram") });
      await fill("C:/nada.exe");
      await userEvent.keyboard("{Enter}");
      expect(await alert()).toHaveTextContent("No hay ningún programa en esa ruta");
      expect(name()).toHaveValue("Mío");
      expect(screen.getByLabelText("Ruta del ejecutable")).toHaveValue("C:/nada.exe");
      expect(screen.getByLabelText("Ruta del ejecutable")).toHaveFocus();
    });

    it("closes on Escape, back on the button that opened it, without sending anything", async () => {
      await fill();
      await userEvent.keyboard("{Escape}");
      expect(screen.queryByLabelText("Nombre")).toBeNull();
      expect(addButton()).toHaveFocus();
      expect(asked("browsers_add")).toHaveLength(0);
    });

    it("closes on Cancel, back on the button that opened it", async () => {
      await fill();
      await userEvent.click(screen.getByRole("button", { name: "Cancelar" }));
      expect(screen.queryByLabelText("Nombre")).toBeNull();
      expect(addButton()).toHaveFocus();
      expect(asked("browsers_add")).toHaveLength(0);
    });
  });

  describe("picker organization", () => {
    const layout = (name: string) => screen.getByRole("radio", { name });
    const separately = () =>
      expect(grouping()).toHaveAccessibleDescription(/Cada perfil ocupa su propio lugar/);
    const together = () =>
      expect(grouping()).toHaveAccessibleDescription(/Cada navegador ocupa un lugar/);

    it("reads grouped from the preferences, and grouped when they say nothing", async () => {
      show();
      await loaded();
      expect(layout("Agrupados")).toBeChecked();
      together();
      expect(screen.queryByText(/Cada navegador ocupa un lugar/)).toBeNull();
      expect(invoke).toHaveBeenCalledWith("prefs_get");
    });

    it("reads separate when the preferences turn grouping off", async () => {
      answers([CHROME], { prefs_get: () => Promise.resolve({ prefs: { group_profiles: false } }) });
      show();
      await loaded();
      await waitFor(() => expect(layout("Por separado")).toBeChecked());
      separately();
    });

    it("saves the new layout and changes the description", async () => {
      answers([CHROME], {
        browsers_set_grouped: () => Promise.resolve({ prefs: { group_profiles: false } }),
      });
      show();
      await loaded();
      await userEvent.click(layout("Por separado"));
      expect(invoke).toHaveBeenCalledWith("browsers_set_grouped", { grouped: false });
      await waitFor(() => expect(layout("Por separado")).toBeChecked());
      separately();
    });

    it("goes back to the previous value and says why when saving fails", async () => {
      answers([CHROME], { browsers_set_grouped: () => Promise.reject("browserNoProgram") });
      show();
      await loaded();
      await userEvent.click(layout("Por separado"));
      expect(await alert()).toHaveTextContent("No hay ningún programa en esa ruta");
      expect(layout("Agrupados")).toBeChecked();
      together();
    });

    it("keeps the choice made before a slow preferences answer arrives", async () => {
      const slow = held<unknown>();
      answers([CHROME], {
        prefs_get: () => slow.promise,
        browsers_set_grouped: () => Promise.resolve({ prefs: { group_profiles: false } }),
      });
      show();
      await loaded();
      await userEvent.click(layout("Por separado"));
      await act(async () => slow.answer({ prefs: { group_profiles: true } }));
      expect(layout("Por separado")).toBeChecked();
    });

    it("shows the error when the preferences cannot be read", async () => {
      answers([CHROME], { prefs_get: () => Promise.reject("browserNoProgram") });
      show();
      expect(await alert()).toHaveTextContent("No hay ningún programa en esa ruta");
    });
  });

  describe("on this computer", () => {
    const showAll = () => screen.getByRole("button", { name: "Mostrar todo" });
    const offered = () => screen.queryByRole("button", { name: "Mostrar todo" });

    it.each([
      ["a browser is hidden", [CHROME, EDGE, ODD, MINE], true],
      ["only a profile is hidden", [CHROME, ODD], true],
      ["nothing is hidden", VISIBLE, false],
    ])("offers to show everything only when %s", async (_, list, there) => {
      answers(list);
      show();
      await loaded();
      expect(offered() !== null).toBe(there);
    });

    it("shows everything again, with a notice and the focus on the title", async () => {
      answers([CHROME, EDGE, ODD, MINE], { browsers_show_all: () => Promise.resolve(VISIBLE) });
      show();
      await loaded();
      await userEvent.click(showAll());
      expect(invoke).toHaveBeenCalledWith("browsers_show_all");
      const notice = await screen.findByRole("region", { name: "Todo vuelve a mostrarse" });
      expect(
        within(notice).getByText(
          "Los navegadores y perfiles ocultos están otra vez en el selector.",
        ),
      ).toBeInTheDocument();
      expect(said()).toContain("Todo vuelve a mostrarse");
      expect(screen.queryByText("Microsoft Edge")).toBeNull();
      expect(screen.getByText("2 perfiles · teclas 1, W")).toBeInTheDocument();
      expect(offered()).toBeNull();
      expect(title()).toHaveFocus();
    });

    it("says why when showing everything fails", async () => {
      answers([CHROME, EDGE], { browsers_show_all: () => Promise.reject("browserNoProgram") });
      show();
      await loaded();
      await userEvent.click(showAll());
      expect(await alert()).toHaveTextContent("No hay ningún programa en esa ruta");
      expect(screen.queryByRole("region", { name: "Todo vuelve a mostrarse" })).toBeNull();
      expect(showAll()).toHaveFocus();
    });

    it("previews the picker", async () => {
      show();
      await loaded();
      await userEvent.click(screen.getByRole("button", { name: "Ver en el selector" }));
      expect(invoke).toHaveBeenCalledWith("picker_preview");
    });

    it("says why when the preview fails", async () => {
      answers([CHROME], { picker_preview: () => Promise.reject("browserNoProgram") });
      show();
      await loaded();
      await userEvent.click(screen.getByRole("button", { name: "Ver en el selector" }));
      expect(await alert()).toHaveTextContent("No hay ningún programa en esa ruta");
    });
  });

  describe("file apps", () => {
    it("no longer shows the apps-for-files section nor asks for it", async () => {
      show();
      await loaded();
      expect(screen.queryByText(/Apps para archivos/)).toBeNull();
      expect(asked("apps_list")).toHaveLength(0);
    });
  });
});
