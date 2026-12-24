import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { CHROME, EDGE, MINE, MINE2, ODD } from "../tests/browsers";
import { comeBackByTheDock } from "../tests/window";
import { follow } from "../theme";
import Appearance from "./Appearance";
import type { Look } from "./look";

const invoke = vi.fn();
vi.mock("@tauri-apps/api/event", async () => (await import("../tests/window")).events);
vi.mock("@tauri-apps/api/core", () => ({ invoke: (...a: unknown[]) => invoke(...a) }));

const LOOK: Look = {
  theme: "system",
  high_contrast: false,
  text_size: "normal",
  picker_style: "bear",
  density: "normal",
  picker_position: "pointer",
  font: null,
};

const FONTS = {
  system: "Segoe UI",
  families: [
    { name: "Arial", label: "Arial" },
    { name: "Courier New", label: "Courier New" },
  ],
};

const REFUSAL = "the file could not be written";

const TWO = { ...CHROME, profiles: CHROME.profiles.map((one) => ({ ...one, hidden: false })) };
const OWN_ICON = "data:image/png;base64,b2Rk";
const LIST = [TWO, EDGE, { ...ODD, icon: OWN_ICON }, MINE];

type Backend = {
  fail?: string;
  placed?: boolean;
  browsers?: () => Promise<unknown>;
  grouped?: boolean;
};

function answers(start: Look = LOOK, backend: Backend = {}) {
  const { fail, placed = true, browsers = () => Promise.resolve(LIST), grouped = true } = backend;
  let held = start;
  invoke.mockImplementation((cmd: string, args?: { appearance?: Look }) => {
    if (cmd === "appearance_get") return Promise.resolve(held);
    if (cmd === "appearance_set") {
      if (fail) return Promise.reject(fail);
      held = args?.appearance ?? held;
      return Promise.resolve(held);
    }
    if (cmd === "appearance_reset") {
      held = LOOK;
      return Promise.resolve(held);
    }
    if (cmd === "prefs_get") {
      return Promise.resolve({ prefs: { ...held, group_profiles: grouped } });
    }
    if (cmd === "browsers_list") return browsers();
    if (cmd === "fonts_list") return Promise.resolve(FONTS);
    if (cmd === "appearance_picker_placed") return Promise.resolve(placed);
    return Promise.resolve(null);
  });
}

async function mount() {
  const view = render(<Appearance />);
  await screen.findByRole("group", { name: "Tema" });
  await waitFor(() => expect(view.container.querySelector(".look-stage")).not.toBeNull());
  return view;
}

const previews = () => invoke.mock.calls.filter(([cmd]) => cmd === "picker_preview").length;

function group(name: string) {
  return within(screen.getByRole("group", { name }));
}

const one = (container: HTMLElement, selector: string) =>
  container.querySelector<HTMLElement>(selector) as HTMLElement;

const miniature = (container: HTMLElement) => one(container, ".look-picker");
const stage = (container: HTMLElement) => one(container, ".look-stage");
const body = (container: HTMLElement) => one(container, ".look-body");

function drawn(container: HTMLElement, selector: string) {
  return [...body(container).querySelectorAll(selector)]
    .filter((found) => !found.closest(".look-unseen"))
    .map((found) => found.textContent);
}

describe("appearance settings", () => {
  beforeEach(() => {
    invoke.mockReset();
    answers();
    document.documentElement.className = "";
  });

  it("shows what is in force on every control", async () => {
    answers({
      theme: "dark",
      high_contrast: true,
      text_size: "large",
      picker_style: "sheet",
      density: "comfortable",
      picker_position: "center",
      font: null,
    });
    await mount();
    expect(group("Tema").getByRole("radio", { name: "Oscuro" })).toBeChecked();
    expect(group("Tema").getByRole("radio", { name: "Automático" })).not.toBeChecked();
    expect(screen.getByRole("switch", { name: "Contraste alto" })).toBeChecked();
    expect(group("Tamaño del texto").getByRole("radio", { name: "Grande" })).toBeChecked();
    expect(group("Estilo").getByRole("radio", { name: "Mosaico" })).toBeChecked();
    expect(group("Densidad").getByRole("radio", { name: "Amplia" })).toBeChecked();
    expect(group("Dónde aparece").getByRole("radio", { name: "Al centro" })).toBeChecked();
  });

  it("saves the theme as a choice of its own, not as whatever the system says", async () => {
    await mount();
    await userEvent.click(group("Tema").getByRole("radio", { name: "Oscuro" }));
    expect(invoke).toHaveBeenCalledWith("appearance_set", {
      appearance: { ...LOOK, theme: "dark" },
    });
  });

  it("repaints the window as soon as the theme is chosen", async () => {
    vi.stubGlobal("matchMedia", () => ({ matches: false, addEventListener() {} }));
    follow();
    await mount();
    await userEvent.click(group("Tema").getByRole("radio", { name: "Oscuro" }));
    await waitFor(() => expect(document.documentElement).toHaveClass("dark"));
  });

  it("sends high contrast on and off", async () => {
    await mount();
    const contrast = screen.getByRole("switch", { name: "Contraste alto" });
    await userEvent.click(contrast);
    expect(invoke).toHaveBeenCalledWith("appearance_set", {
      appearance: { ...LOOK, high_contrast: true },
    });
    await waitFor(() => expect(contrast).toBeChecked());
    await userEvent.click(contrast);
    expect(invoke).toHaveBeenCalledWith("appearance_set", {
      appearance: { ...LOOK, high_contrast: false },
    });
  });

  it("sends the text size that was chosen", async () => {
    await mount();
    await userEvent.click(group("Tamaño del texto").getByRole("radio", { name: "Pequeño" }));
    expect(invoke).toHaveBeenCalledWith("appearance_set", {
      appearance: { ...LOOK, text_size: "small" },
    });
  });

  it("keeps the rest of the look when one thing changes", async () => {
    const look: Look = { ...LOOK, theme: "light", high_contrast: true, density: "compact" };
    answers(look);
    await mount();
    await userEvent.click(group("Tamaño del texto").getByRole("radio", { name: "Grande" }));
    expect(invoke).toHaveBeenCalledWith("appearance_set", {
      appearance: { ...look, text_size: "large" },
    });
  });

  it("offers the four looks and sends the one chosen", async () => {
    await mount();
    for (const name of ["TaBear", "Clásico", "Mosaico", "Compacto"]) {
      expect(group("Estilo").getByRole("radio", { name })).toBeInTheDocument();
    }
    await userEvent.click(group("Estilo").getByRole("radio", { name: "Mosaico" }));
    expect(invoke).toHaveBeenCalledWith("appearance_set", {
      appearance: { ...LOOK, picker_style: "sheet" },
    });
  });

  it("opens the picker by the pointer until the center is chosen", async () => {
    await mount();
    expect(group("Dónde aparece").getByRole("radio", { name: "Junto al puntero" })).toBeChecked();
    await userEvent.click(group("Dónde aparece").getByRole("radio", { name: "Al centro" }));
    expect(invoke).toHaveBeenCalledWith("appearance_set", {
      appearance: { ...LOOK, picker_position: "center" },
    });
  });

  it("asks the shell to show the picker over a sample link", async () => {
    await mount();
    await userEvent.click(screen.getByRole("button", { name: "Probar el selector" }));
    expect(invoke).toHaveBeenCalledWith("picker_preview");
  });

  /// Once a preview is up, choosing another look redraws it rather than leaving the old one open.
  it("redraws the real preview only after it was asked for", async () => {
    await mount();
    const mosaic = group("Estilo").getByRole("radio", { name: "Mosaico" });
    await userEvent.click(mosaic);
    await waitFor(() => expect(mosaic).toBeChecked());
    expect(previews()).toBe(0);

    await userEvent.click(screen.getByRole("button", { name: "Probar el selector" }));
    expect(previews()).toBe(1);
    await userEvent.click(group("Estilo").getByRole("radio", { name: "TaBear" }));
    await waitFor(() => expect(previews()).toBe(2));
    await userEvent.click(group("Tamaño del texto").getByRole("radio", { name: "Grande" }));
    await waitFor(() => expect(previews()).toBe(3));
  });

  it("does not redraw the preview when the change was refused", async () => {
    answers(LOOK, { fail: REFUSAL });
    await mount();
    await userEvent.click(screen.getByRole("button", { name: "Probar el selector" }));
    await userEvent.click(group("Tamaño del texto").getByRole("radio", { name: "Grande" }));
    await screen.findByText(/could not be written/);
    expect(previews()).toBe(1);
  });

  it("surfaces the backend refusal rather than looking like it worked", async () => {
    answers(LOOK, { fail: REFUSAL });
    await mount();
    await userEvent.click(group("Tema").getByRole("radio", { name: "Claro" }));
    expect(await screen.findByText(/could not be written/)).toBeInTheDocument();
  });

  describe("when a change is refused", () => {
    it("puts the pressed control back on its old value and keeps the rest", async () => {
      const held: Look = { ...LOOK, theme: "light", text_size: "small" };
      answers(held, { fail: REFUSAL });
      await mount();
      await userEvent.click(group("Tamaño del texto").getByRole("radio", { name: "Grande" }));
      await screen.findByText(/could not be written/);

      expect(group("Tamaño del texto").getByRole("radio", { name: "Pequeño" })).toBeChecked();
      expect(group("Tamaño del texto").getByRole("radio", { name: "Grande" })).not.toBeChecked();
      expect(group("Tema").getByRole("radio", { name: "Claro" })).toBeChecked();
    });

    it("puts the switch back off", async () => {
      answers(LOOK, { fail: REFUSAL });
      await mount();
      const contrast = screen.getByRole("switch", { name: "Contraste alto" });
      await userEvent.click(contrast);
      await screen.findByText(/could not be written/);
      expect(contrast).not.toBeChecked();
    });

    it("draws the miniature as it was", async () => {
      answers(LOOK, { fail: REFUSAL });
      const { container } = await mount();
      await userEvent.click(group("Estilo").getByRole("radio", { name: "Compacto" }));
      await userEvent.click(screen.getByRole("switch", { name: "Contraste alto" }));
      await userEvent.click(group("Tamaño del texto").getByRole("radio", { name: "Grande" }));
      await screen.findByText(/could not be written/);

      expect(stage(container)).toHaveAttribute("data-style", "bear");
      expect(miniature(container)).not.toHaveClass("strong");
      expect(stage(container).style.getPropertyValue("--zoom")).toBe("1");
    });

    it("lets go of the refusal once a later change is accepted", async () => {
      answers(LOOK, { fail: REFUSAL });
      await mount();
      await userEvent.click(group("Tema").getByRole("radio", { name: "Oscuro" }));
      await screen.findByText(/could not be written/);

      answers(LOOK);
      await userEvent.click(group("Tema").getByRole("radio", { name: "Oscuro" }));
      await waitFor(() => expect(screen.queryByText(/could not be written/)).toBeNull());
      expect(group("Tema").getByRole("radio", { name: "Oscuro" })).toBeChecked();
    });
  });

  it("shows only its title until the look has been read", () => {
    invoke.mockReturnValue(new Promise(() => {}));
    const { container } = render(<Appearance />);
    expect(container).toHaveTextContent(/^Apariencia$/);
  });

  it("survives a backend that cannot give the look", async () => {
    invoke.mockRejectedValue("no bridge");
    const { container } = render(<Appearance />);
    await new Promise((resolve) => setTimeout(resolve, 0));
    expect(container).toHaveTextContent(/^Apariencia$/);
  });

  describe("density", () => {
    it.each([
      ["classic", "compact", "Cada fila mide 36 px"],
      ["classic", "normal", "Cada fila mide 45 px"],
      ["classic", "comfortable", "Cada fila mide 54 px"],
      ["bear", "compact", "Cada tarjeta mide 44 px"],
      ["bear", "normal", "Cada tarjeta mide 52 px"],
      ["bear", "comfortable", "Cada tarjeta mide 60 px"],
      ["sheet", "compact", "Cada tarjeta mide 44 px"],
      ["sheet", "normal", "Cada tarjeta mide 52 px"],
      ["sheet", "comfortable", "Cada tarjeta mide 60 px"],
      ["keys", "compact", "Cada fila mide 36 px"],
      ["keys", "normal", "Cada fila mide 45 px"],
      ["text", "normal", "Cada fila mide 45 px"],
    ] as const)("says the size of %s at %s", async (picker_style, density, note) => {
      answers({ ...LOOK, picker_style, density });
      await mount();
      expect(screen.getByText(note)).toBeInTheDocument();
      expect(group("Densidad").getByRole("radio", { name: "Normal" })).toBeEnabled();
    });

    it.each(["keys", "text"] as const)("keeps the density enabled for %s", async (picker_style) => {
      answers({ ...LOOK, picker_style });
      await mount();
      for (const name of ["Compacta", "Normal", "Amplia"]) {
        expect(group("Densidad").getByRole("radio", { name })).toBeEnabled();
      }
    });

    it("is switched off for the compact look, which has no use for it", async () => {
      answers({ ...LOOK, picker_style: "compact" });
      await mount();
      expect(
        screen.getByText("El estilo Compacto muestra solo iconos y no la usa"),
      ).toBeInTheDocument();
      expect(group("Densidad").getByRole("radio", { name: "Normal" })).toBeDisabled();
      expect(group("Densidad").getByRole("radio", { name: "Amplia" })).toBeDisabled();
    });

    it("changes the note as soon as the style does", async () => {
      answers({ ...LOOK, picker_style: "classic" });
      await mount();
      await userEvent.click(group("Estilo").getByRole("radio", { name: "Compacto" }));
      expect(await screen.findByText(/y no la usa/)).toBeInTheDocument();
    });

    it("sends the density that was chosen", async () => {
      await mount();
      await userEvent.click(group("Densidad").getByRole("radio", { name: "Amplia" }));
      expect(invoke).toHaveBeenCalledWith("appearance_set", {
        appearance: { ...LOOK, density: "comfortable" },
      });
    });
  });

  describe("reset", () => {
    it("asks for the defaults and shows what comes back", async () => {
      answers({
        theme: "dark",
        high_contrast: true,
        text_size: "large",
        picker_style: "compact",
        density: "comfortable",
        picker_position: "center",
        font: null,
      });
      await mount();
      await userEvent.click(screen.getByRole("button", { name: "Restablecer la apariencia" }));

      expect(invoke).toHaveBeenCalledWith("appearance_reset");
      await waitFor(() =>
        expect(group("Tema").getByRole("radio", { name: "Automático" })).toBeChecked(),
      );
      expect(screen.getByRole("switch", { name: "Contraste alto" })).not.toBeChecked();
      expect(group("Tamaño del texto").getByRole("radio", { name: "Normal" })).toBeChecked();
      expect(group("Estilo").getByRole("radio", { name: "TaBear" })).toBeChecked();
      expect(group("Densidad").getByRole("radio", { name: "Normal" })).toBeChecked();
      expect(group("Dónde aparece").getByRole("radio", { name: "Junto al puntero" })).toBeChecked();
    });

    it("keeps what was in force when the reset is refused", async () => {
      const held: Look = { ...LOOK, theme: "dark", high_contrast: true, text_size: "large" };
      invoke.mockImplementation((cmd: string) =>
        cmd === "appearance_reset"
          ? Promise.reject(REFUSAL)
          : Promise.resolve(cmd === "fonts_list" ? FONTS : held),
      );
      const { container } = await mount();
      await userEvent.click(screen.getByRole("button", { name: "Restablecer la apariencia" }));
      await screen.findByText(/could not be written/);

      expect(group("Tema").getByRole("radio", { name: "Oscuro" })).toBeChecked();
      expect(screen.getByRole("switch", { name: "Contraste alto" })).toBeChecked();
      expect(group("Tamaño del texto").getByRole("radio", { name: "Grande" })).toBeChecked();
      expect(miniature(container)).toHaveClass("strong");
    });

    it("surfaces a refusal", async () => {
      invoke.mockImplementation((cmd: string) =>
        cmd === "appearance_reset"
          ? Promise.reject(REFUSAL)
          : Promise.resolve(cmd === "fonts_list" ? FONTS : LOOK),
      );
      await mount();
      await userEvent.click(screen.getByRole("button", { name: "Restablecer la apariencia" }));
      expect(await screen.findByText(/could not be written/)).toBeInTheDocument();
    });
  });

  describe("the style cards", () => {
    const STYLE_CARDS = [
      ["bear", "TaBear", "Tarjetas y oso"],
      ["classic", "Clásico", "Lista"],
      ["sheet", "Mosaico", "Cuadrícula"],
      ["compact", "Compacto", "Solo iconos"],
      ["keys", "Teclas", "Para el teclado"],
      ["text", "Texto", "Sin iconos"],
    ] as const;

    it("offers exactly six radios in order", async () => {
      await mount();
      const names = group("Estilo")
        .getAllByRole("radio")
        .map((r) => r.getAttribute("aria-label"));
      expect(names).toEqual(STYLE_CARDS.map(([, name]) => name));
      expect(names).toHaveLength(6);
    });

    it("lays the styles in three columns, two where the preview takes half the page", async () => {
      await mount();
      const grid = group("Estilo").getAllByRole("radio")[0].closest("fieldset");
      expect(grid).toHaveClass("grid", "grid-cols-3", "min-[1080px]:grid-cols-2");
    });

    it("no longer offers a style called Órbita", async () => {
      const { container } = await mount();
      expect(group("Estilo").getAllByRole("radio")).toHaveLength(6);
      expect(group("Estilo").queryByRole("radio", { name: "Órbita" })).toBeNull();
      expect(container.querySelector('[data-thumb="orbit"]')).toBeNull();
      expect(screen.queryByText(/Órbita/)).toBeNull();
    });

    it.each(STYLE_CARDS)("describes %s by its note", async (_id, name, note) => {
      await mount();
      expect(group("Estilo").getByRole("radio", { name })).toHaveAccessibleDescription(note);
    });

    it.each(STYLE_CARDS)("sends %s when its card is chosen", async (id, name) => {
      answers({ ...LOOK, picker_style: id === "bear" ? "classic" : "bear" });
      await mount();
      await userEvent.click(group("Estilo").getByRole("radio", { name }));
      expect(invoke).toHaveBeenCalledWith("appearance_set", {
        appearance: { ...LOOK, picker_style: id },
      });
      await waitFor(() => expect(group("Estilo").getByRole("radio", { name })).toBeChecked());
    });

    it("puts the previous style back when the change is refused", async () => {
      answers(LOOK, { fail: REFUSAL });
      await mount();
      await userEvent.click(group("Estilo").getByRole("radio", { name: "Texto" }));
      await screen.findByText(/could not be written/);
      expect(group("Estilo").getByRole("radio", { name: "TaBear" })).toBeChecked();
      expect(group("Estilo").getByRole("radio", { name: "Texto" })).not.toBeChecked();
    });

    it.each(STYLE_CARDS)("shows a hidden thumbnail for %s", async (id) => {
      const { container } = await mount();
      const thumb = container.querySelector(`[data-thumb="${id}"]`);
      expect(thumb).toBeInTheDocument();
      expect(thumb).toHaveAttribute("aria-hidden", "true");
    });
  });

  describe("the miniature", () => {
    const STYLES = ["bear", "classic", "sheet", "compact", "keys", "text"] as const;
    const GROUPED_TITLES = ["Chrome", "Navegador raro", "Chrome sin extensiones"];
    const EACH_TITLE = ["Chrome", "Chrome", "Navegador raro", "Chrome sin extensiones"];
    const GROUPED_ICONS = [CHROME.icon, OWN_ICON];
    const EACH_ICON = [CHROME.icon, CHROME.icon, OWN_ICON];

    it.each(STYLES)("draws %s under its own style", async (picker_style) => {
      answers({ ...LOOK, picker_style });
      const { container } = await mount();
      expect(stage(container)).toHaveAttribute("data-style", picker_style);
    });

    it.each([
      ["bear", GROUPED_TITLES, ["Personal"], ["1", "W", "2", "3"], GROUPED_ICONS],
      ["classic", GROUPED_TITLES, ["Personal"], ["W", "1", "2", "3"], GROUPED_ICONS],
      ["sheet", GROUPED_TITLES, ["Personal"], ["1", "2", "3"], GROUPED_ICONS],
      ["compact", [], [], ["1", "W", "2", "3"], EACH_ICON],
      ["keys", EACH_TITLE, ["Personal", "Trabajo"], ["1", "W", "2", "3"], EACH_ICON],
      ["text", GROUPED_TITLES, ["Personal"], ["1", "W", "2", "3"], []],
    ] as const)(
      "draws the person's names, profiles, keys and icons in %s",
      async (picker_style, titles, under, keys, icons) => {
        answers({ ...LOOK, picker_style });
        const { container } = await mount();
        expect(drawn(container, ".look-name > b")).toEqual(titles);
        expect(drawn(container, ".look-name > small")).toEqual(under);
        expect(drawn(container, "kbd")).toEqual(keys);
        const images = body(container).querySelectorAll(".look-icon > img");
        expect([...images].map((image) => image.getAttribute("src"))).toEqual(icons);
        expect(body(container)).not.toHaveTextContent("Edge");
      },
    );

    it.each([
      ["bear", ".look-mark.named .look-word", ["Trabajo"]],
      ["classic", ".look-mark .look-avatar", ["T"]],
      ["sheet", ".look-mark .look-avatar", ["T"]],
      ["compact", ".look-avatar", ["P", "T"]],
      ["keys", ".look-avatar", ["P", "T"]],
      ["text", ".look-said", ["TrabajoW"]],
    ] as const)("offers the other profile in %s", async (picker_style, selector, said) => {
      answers({ ...LOOK, picker_style });
      const { container } = await mount();
      expect(drawn(container, selector)).toEqual(said);
    });

    it.each(STYLES)("lights the first row and names it at the foot in %s", async (picker_style) => {
      answers({ ...LOOK, picker_style });
      const { container } = await mount();
      const lit = body(container).querySelectorAll(":scope > .lit");
      expect(lit).toHaveLength(1);
      expect(lit[0]).toBe(body(container).firstElementChild);
      expect(one(container, ".look-sentence > span").textContent).toBe(
        "Solo esta vez, en Chrome · Personal",
      );
    });

    it.each([
      ["an empty list", () => Promise.resolve([])],
      ["a list that cannot be read", () => Promise.reject("no browsers")],
    ])("draws the sample for %s", async (_case, browsers) => {
      answers({ ...LOOK, picker_style: "classic" }, { browsers });
      const { container } = await mount();
      expect(drawn(container, ".look-name > b")).toEqual(["Firefox", "Chrome", "Edge"]);
      expect(drawn(container, ".look-name > small")).toEqual(["Trabajo"]);
      expect(drawn(container, "kbd")).toEqual(["1", "2", "3"]);
      expect(miniature(container)).toHaveTextContent("Solo esta vez, en Firefox");
    });

    it.each(STYLES)("names the sample host and browser in the %s style", async (picker_style) => {
      answers({ ...LOOK, picker_style }, { browsers: () => Promise.resolve([]) });
      const { container } = await mount();
      expect(miniature(container)).toHaveTextContent("tabear.app");
      expect(miniature(container)).toHaveTextContent("en Firefox");
      if (picker_style !== "compact") expect(body(container)).toHaveTextContent("Chrome");
    });

    it("leaves the desk empty until the browsers answer", async () => {
      answers(LOOK, { browsers: () => new Promise(() => {}) });
      const { container } = render(<Appearance />);
      await screen.findByRole("group", { name: "Tema" });
      expect(one(container, ".look-desk")).toBeEmptyDOMElement();
    });

    it.each([
      ["one browser", [MINE], 2],
      ["two browsers", [MINE, MINE2], 1],
      ["three browsers", [MINE, MINE2, ODD], 0],
    ])("fills the bear's line of %s with places to add", async (_case, list, slots) => {
      answers(LOOK, { browsers: () => Promise.resolve(list) });
      const { container } = await mount();
      const added = body(container).querySelectorAll(".look-card.add");
      expect(added).toHaveLength(slots);
      for (const slot of added) expect(slot).toHaveTextContent("Agregar navegadoro un perfil");
    });

    it("gives each profile a card of its own when the person does not group them", async () => {
      answers(LOOK, { grouped: false });
      const { container } = await mount();
      await waitFor(() => expect(drawn(container, ".look-name > b")).toEqual(EACH_TITLE));
      expect(body(container).querySelector(".look-marks")).toBeNull();
    });

    it("leaves the other profiles behind a count when a Text line has no room", async () => {
      vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockReturnValue({
        width: 100,
      } as DOMRect);
      answers({ ...LOOK, picker_style: "text" });
      const { container } = await mount();
      expect(drawn(container, ".look-said")).toEqual(["+1"]);
    });

    it.each([
      ["bear", "3"],
      ["sheet", "3"],
      ["classic", "1"],
    ] as const)("sets the columns of %s", async (picker_style, columns) => {
      answers({ ...LOOK, picker_style });
      const { container } = await mount();
      expect(stage(container).style.getPropertyValue("--columns")).toBe(columns);
    });

    it("puts the key after the name in a Classic row", async () => {
      answers({ ...LOOK, picker_style: "classic" });
      const { container } = await mount();
      const row = one(container, ".look-body .look-row");
      expect(row.lastElementChild?.tagName).toBe("KBD");
    });

    it("turns strong with high contrast, and only then", async () => {
      const { container } = await mount();
      expect(miniature(container)).not.toHaveClass("strong");
      await userEvent.click(screen.getByRole("switch", { name: "Contraste alto" }));
      await waitFor(() => expect(miniature(container)).toHaveClass("strong"));
    });

    it.each([
      ["large", "comfortable", "1.13", "54px", "60px", "28px"],
      ["normal", "normal", "1", "45px", "52px", "24px"],
      ["small", "compact", "0.87", "36px", "44px", "20px"],
    ] as const)(
      "follows a %s size and a %s density in its measures",
      async (text_size, density, zoom, row, card, icon) => {
        answers({ ...LOOK, text_size, density });
        const { container } = await mount();
        const style = stage(container).style;
        expect(style.getPropertyValue("--zoom")).toBe(zoom);
        expect(style.getPropertyValue("--row")).toBe(row);
        expect(style.getPropertyValue("--card-tall")).toBe(card);
        expect(style.getPropertyValue("--icon")).toBe(icon);
      },
    );
  });

  describe("with the keyboard", () => {
    const radio = (name: string, option: string) =>
      group(name).getByRole("radio", { name: option });
    const stops = () => ({
      try: screen.getByRole("button", { name: "Probar el selector" }),
      style: radio("Estilo", "TaBear"),
      theme: radio("Tema", "Automático"),
      contrast: screen.getByRole("switch", { name: "Contraste alto" }),
      size: radio("Tamaño del texto", "Normal"),
      font: screen.getByRole("button", { name: /^Fuente/ }),
      density: radio("Densidad", "Normal"),
      position: radio("Dónde aparece", "Junto al puntero"),
      reset: screen.getByRole("button", { name: "Restablecer la apariencia" }),
    });

    async function walks(expected: HTMLElement[]) {
      await waitFor(() => expect(screen.getByRole("button", { name: /^Fuente/ })).toBeEnabled());
      for (const stop of expected) {
        await userEvent.tab();
        expect(document.activeElement).toBe(stop);
      }
      await userEvent.tab();
      expect(document.body).toHaveFocus();
    }

    it("stops once at every control, in the order of the screen", async () => {
      await mount();
      await walks(Object.values(stops()));
    });

    it("walks the same stops backwards", async () => {
      await mount();
      await waitFor(() => expect(stops().font).toBeEnabled());
      for (const stop of Object.values(stops()).reverse()) {
        await userEvent.tab({ shift: true });
        expect(document.activeElement).toBe(stop);
      }
    });

    it("skips the density in Compact", async () => {
      answers({ ...LOOK, picker_style: "compact" });
      await mount();
      const { density: _off, style: _bear, ...rest } = stops();
      const { try: first, ...after } = rest;
      await walks([first, radio("Estilo", "Compacto"), ...Object.values(after)]);
    });

    it("skips the position where the desktop places the picker", async () => {
      answers(LOOK, { placed: false });
      await mount();
      await waitFor(() => expect(stops().position).toBeDisabled());
      const { position: _off, ...rest } = stops();
      await walks(Object.values(rest));
    });

    it("has no stop inside the preview", async () => {
      const { container } = await mount();
      const reachable = "a[href], button, input, select, textarea, [tabindex], [contenteditable]";
      expect(one(container, ".look-preview").querySelectorAll(reachable)).toHaveLength(0);
      expect(one(container, ".look-preview")).toHaveAttribute("aria-hidden", "true");
    });

    it.each([
      ["style", "Estilo", "Clásico", { picker_style: "classic" }, "theme"],
      ["theme", "Tema", "Claro", { theme: "light" }, "contrast"],
      ["size", "Tamaño del texto", "Grande", { text_size: "large" }, "font"],
      ["density", "Densidad", "Amplia", { density: "comfortable" }, "position"],
      ["position", "Dónde aparece", "Al centro", { picker_position: "center" }, "reset"],
    ] as const)(
      "chooses with the arrows inside the %s group, one stop in all",
      async (from, name, option, patch, next) => {
        await mount();
        await waitFor(() => expect(stops().font).toBeEnabled());
        const before = stops();
        before[from].focus();
        await userEvent.keyboard("{ArrowRight}");
        expect(radio(name, option)).toHaveFocus();
        expect(radio(name, option)).toBeChecked();
        expect(invoke).toHaveBeenCalledWith("appearance_set", {
          appearance: { ...LOOK, ...patch },
        });
        await userEvent.tab();
        expect(document.activeElement).toBe(before[next]);
      },
    );

    it.each([
      ["{ArrowDown}", "Claro"],
      ["{ArrowLeft}", "Oscuro"],
      ["{ArrowUp}", "Oscuro"],
    ])("chooses with %s too", async (key, option) => {
      await mount();
      radio("Tema", "Automático").focus();
      await userEvent.keyboard(key);
      expect(radio("Tema", option)).toHaveFocus();
      expect(radio("Tema", option)).toBeChecked();
    });
  });

  describe("two quick choices", () => {
    type Pending = { asked: Look; accept: () => Promise<void>; refuse: () => Promise<void> };

    async function held() {
      const pending: Pending[] = [];
      const usual = invoke.getMockImplementation() as (...a: unknown[]) => Promise<unknown>;
      invoke.mockImplementation((cmd: string, args?: { appearance: Look }) => {
        if (cmd !== "appearance_set" || !args) return usual(cmd, args);
        return new Promise<Look>((resolve, reject) => {
          pending.push({
            asked: args.appearance,
            accept: async () => act(async () => resolve(args.appearance)),
            refuse: async () => act(async () => reject(REFUSAL)),
          });
        });
      });
      await mount();
      group("Tema").getByRole("radio", { name: "Automático" }).focus();
      await userEvent.keyboard("{ArrowRight}{ArrowRight}");
      expect(pending.map(({ asked }) => asked.theme)).toEqual(["light", "dark"]);
      return pending;
    }

    const shows = (option: string) =>
      expect(group("Tema").getByRole("radio", { name: option })).toBeChecked();

    it("shows the last one while the answers are late", async () => {
      const [first, last] = await held();
      shows("Oscuro");
      await first.accept();
      shows("Oscuro");
      await last.accept();
      shows("Oscuro");
    });

    it("shows the last one when the answers come out of order", async () => {
      const [first, last] = await held();
      await last.accept();
      await first.accept();
      shows("Oscuro");
    });

    it("goes back to the one accepted before when the last is refused", async () => {
      const [first, last] = await held();
      await first.accept();
      await last.refuse();
      shows("Claro");
      expect(screen.getByText(/could not be written/)).toBeInTheDocument();
    });

    it("repaints the window and an open preview with the one accepted before a refusal", async () => {
      const [first, last] = await held();
      await userEvent.click(screen.getByRole("button", { name: "Probar el selector" }));
      const paints = () => invoke.mock.calls.filter(([cmd]) => cmd === "prefs_get").length;
      vi.stubGlobal("matchMedia", () => ({ matches: false, addEventListener() {} }));
      follow();
      const before = paints();
      await first.accept();
      expect([paints(), previews()]).toEqual([before, 1]);
      await last.refuse();
      expect([paints(), previews()]).toEqual([before + 1, 2]);
    });

    it("goes back to the accepted one when its answer follows the refusal", async () => {
      const [first, last] = await held();
      await last.refuse();
      await first.accept();
      shows("Claro");
    });

    it("goes back to the last accepted one after answers out of order", async () => {
      const pending = await held();
      await pending[1].accept();
      await pending[0].accept();
      await userEvent.click(group("Tema").getByRole("radio", { name: "Automático" }));
      await pending[2].refuse();
      shows("Oscuro");
    });
  });

  describe("where the picker opens", () => {
    const POSITION = "Dónde aparece";

    it("is switched off, with the Wayland note, where the desktop places the picker", async () => {
      answers(LOOK, { placed: false });
      await mount();
      await waitFor(() =>
        expect(
          screen.getByText("En Wayland, tu escritorio decide dónde se abre el selector."),
        ).toBeInTheDocument(),
      );
      for (const radio of group(POSITION).getAllByRole("radio")) expect(radio).toBeDisabled();
    });

    it("stays on, with its usual note, where TaBear places the picker", async () => {
      answers(LOOK, { placed: true });
      await mount();
      expect(invoke).toHaveBeenCalledWith("appearance_picker_placed");
      expect(screen.getByText("En la pantalla donde está el puntero")).toBeInTheDocument();
      expect(screen.queryByText(/En Wayland/)).toBeNull();
      for (const radio of group(POSITION).getAllByRole("radio")) expect(radio).toBeEnabled();
    });
  });

  describe("the font", () => {
    const opener = (current: string) => screen.getByRole("button", { name: `Fuente: ${current}` });
    const SYSTEM = "Sistema (Segoe UI) · predeterminada";

    it("shows System as the font in force by default", async () => {
      await mount();
      expect(opener(SYSTEM)).toBeInTheDocument();
      expect(screen.getByText("Cualquiera instalada en el equipo")).toBeInTheDocument();
    });

    it("shows the family that is in force", async () => {
      answers({ ...LOOK, font: "Courier New" });
      await mount();
      expect(opener("Courier New")).toBeInTheDocument();
    });

    it("sends the English name of the family that was picked", async () => {
      await mount();
      await userEvent.click(opener(SYSTEM));
      await userEvent.click(screen.getByRole("option", { name: "Courier New" }));
      expect(invoke).toHaveBeenCalledWith("appearance_set", {
        appearance: { ...LOOK, font: "Courier New" },
      });
      await waitFor(() => expect(opener("Courier New")).toBeInTheDocument());
    });

    it("sends null when System is picked again", async () => {
      answers({ ...LOOK, font: "Arial" });
      await mount();
      await userEvent.click(opener("Arial"));
      await userEvent.click(screen.getByRole("option", { name: SYSTEM }));
      expect(invoke).toHaveBeenCalledWith("appearance_set", {
        appearance: { ...LOOK, font: null },
      });
    });

    it("sends nothing when the list is closed with Escape", async () => {
      await mount();
      await userEvent.click(opener(SYSTEM));
      await userEvent.keyboard("{Escape}");
      expect(invoke.mock.calls.filter(([cmd]) => cmd === "appearance_set")).toHaveLength(0);
    });

    it("redraws an open preview with the new font", async () => {
      await mount();
      await userEvent.click(screen.getByRole("button", { name: "Probar el selector" }));
      await userEvent.click(opener(SYSTEM));
      await userEvent.click(screen.getByRole("option", { name: "Arial" }));
      await waitFor(() => expect(previews()).toBe(2));
    });

    it("puts the old font back when the change is refused", async () => {
      answers(LOOK, { fail: REFUSAL });
      await mount();
      await userEvent.click(opener(SYSTEM));
      await userEvent.click(screen.getByRole("option", { name: "Arial" }));
      await screen.findByText(/could not be written/);
      expect(opener(SYSTEM)).toBeInTheDocument();
    });

    it("brings System back on reset", async () => {
      answers({ ...LOOK, font: "Courier New" });
      await mount();
      await userEvent.click(screen.getByRole("button", { name: "Restablecer la apariencia" }));
      await waitFor(() => expect(opener(SYSTEM)).toBeInTheDocument());
    });

    it("keeps the button disabled when the fonts cannot be listed", async () => {
      invoke.mockImplementation((cmd: string) =>
        cmd === "fonts_list" ? Promise.reject("no fonts") : Promise.resolve(LOOK),
      );
      await mount();
      expect(screen.getByRole("button", { name: /^Fuente/ })).toBeDisabled();
    });

    it("reads the fonts again when the window comes back to the front", async () => {
      await mount();
      const listed = () => invoke.mock.calls.filter(([cmd]) => cmd === "fonts_list").length;
      expect(listed()).toBe(1);
      window.dispatchEvent(new Event("focus"));
      await waitFor(() => expect(listed()).toBe(2));
    });

    it("reads the fonts again on coming back by the Dock", async () => {
      await mount();
      const listed = () => invoke.mock.calls.filter(([cmd]) => cmd === "fonts_list").length;
      expect(listed()).toBe(1);
      await comeBackByTheDock();
      expect(listed()).toBe(2);
    });

    it("writes the miniature in the chosen font, and only then", async () => {
      const { container } = await mount();
      expect(stage(container).style.getPropertyValue("--look-font")).toBe("");
      await userEvent.click(opener(SYSTEM));
      await userEvent.click(screen.getByRole("option", { name: "Courier New" }));
      await waitFor(() =>
        expect(stage(container).style.getPropertyValue("--look-font")).toBe('"Courier New"'),
      );
    });
  });
});
