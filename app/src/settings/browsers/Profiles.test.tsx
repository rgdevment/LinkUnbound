import { act, createEvent, fireEvent, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import {
  aBrowser as browser,
  invoke,
  KEYED,
  PERSONAL,
  aProfile as profile,
  TWO,
  WORK,
} from "../../tests/browsers";
import { page, said } from "../../tests/page";
import { comeBackByTheDock } from "../../tests/window";
import Detail from "./Detail";
import { nextColor, sourceOf } from "./Profiles";
import { PALETTE } from "./palette";
import type { BrowserView, ProfileView } from "./types";

vi.mock("@tauri-apps/api/event", async () => (await import("../../tests/window")).events);
vi.mock("@tauri-apps/api/core", async () => (await import("../../tests/browsers")).core);

function open(b: BrowserView, others: BrowserView[] = []) {
  const run = vi.fn().mockResolvedValue(true);
  const drawn = (next: BrowserView) =>
    page(<Detail browser={next} run={run} onBack={vi.fn()} others={others} problem={null} />);
  const view = render(drawn(b));
  return { run, again: (next: BrowserView) => view.rerender(drawn(next)), unmount: view.unmount };
}

const grip = (name: string) =>
  screen.getByRole("button", { name: new RegExp(`^Ordenar ${name}\\.`) });
const shown = (name: string) =>
  screen.getByRole("switch", { name: `Mostrar ${name} en el selector` });
const rows = () => screen.getAllByRole("listitem");
const manager = () => screen.queryByRole("button", { name: /Administrar/ });
/// The statuses of the page itself, apart from what only a screen reader hears.
const notes = () => screen.queryAllByRole("status").filter((one) => one.closest("main"));
const note = () => notes()[0];

describe("profiles of a browser", () => {
  beforeEach(() => {
    invoke.mockReset();
  });

  it("shows the only profile of a Chromium browser with the how note and manage button", () => {
    open(browser({ profiles: [PERSONAL] }));
    const row = screen.getByRole("listitem");
    expect(row).toHaveTextContent("Personal");
    expect(row).toHaveTextContent("Predeterminado");
    expect(row).toHaveTextContent("Carpeta Default");
    expect(within(row).getByLabelText("Tecla de Personal")).toHaveAttribute("placeholder", "");
    expect(shown("Personal")).toBeChecked();
    expect(screen.getByText(/Leídos de Local State/)).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Administrar en Chrome" })).toBeInTheDocument();
  });

  describe("default", () => {
    const item = () => screen.queryByRole("menuitem", { name: "Hacer predeterminado" });

    it("makes a visible profile the default from the menu of its handle", async () => {
      const { run } = open(TWO);
      grip("Trabajo").focus();
      await userEvent.keyboard("{Enter}{End}");
      expect(item()).toHaveFocus();
      await userEvent.keyboard("{Enter}");
      expect(run).toHaveBeenCalledWith("browsers_make_profile_default", {
        id: "google-chrome",
        profile: "Profile 1",
      });
      expect(said()).toBe("Trabajo es el predeterminado");
      expect(grip("Trabajo")).toHaveFocus();
    });

    it("says nothing when the change was refused", async () => {
      const { run } = open(TWO);
      run.mockResolvedValue(false);
      grip("Trabajo").focus();
      await userEvent.keyboard("{Enter}{End}{Enter}");
      expect(run).toHaveBeenCalled();
      expect(said()).toBe("");
    });

    it.each([
      ["the one that already is", TWO, "Personal"],
      ["a hidden one", browser({ profiles: [PERSONAL, { ...WORK, hidden: true }] }), "Trabajo"],
    ])("does not offer it for %s", async (_, b, name) => {
      open(b);
      await userEvent.click(grip(name));
      expect(screen.getByRole("menu")).toBeInTheDocument();
      expect(item()).not.toBeInTheDocument();
      await userEvent.keyboard("{Escape}");
      expect(grip(name)).toHaveFocus();
    });
  });

  it("gives a hidden profile no key, and its switch brings it back", async () => {
    const { run } = open(browser({ profiles: [PERSONAL, { ...WORK, hidden: true }] }));
    expect(screen.queryByLabelText("Tecla de Trabajo")).not.toBeInTheDocument();
    expect(rows()[1]).toHaveTextContent("Oculto del selector");
    expect(shown("Trabajo")).not.toBeChecked();
    await userEvent.click(shown("Trabajo"));
    expect(run).toHaveBeenCalledWith("browsers_set_profile_hidden", {
      id: "google-chrome",
      profile: "Profile 1",
      hidden: false,
    });
    expect(shown("Trabajo")).toHaveFocus();
  });

  it("disables the profile switches and keys while the browser is hidden", () => {
    open(browser({ profiles: [PERSONAL, WORK], hidden: true }));
    expect(shown("Personal")).toBeDisabled();
    expect(shown("Trabajo")).toBeDisabled();
    expect(screen.getByLabelText("Tecla de Trabajo")).toBeDisabled();
  });

  describe("order", () => {
    const A = profile({ id: "A", name: "Ana", is_default: true });
    const B = profile({ id: "B", name: "Beto" });
    const C = profile({ id: "C", name: "Cami" });
    const THREE = browser({ profiles: [A, B, C] });
    const sent = (profiles: string[]) => ["browsers_reorder_profiles", { id: THREE.id, profiles }];

    it("moves with the arrows on the handle and says where it lands", async () => {
      const { run, again } = open(THREE);
      grip("Beto").focus();
      await userEvent.keyboard("{ArrowUp}");
      expect(run.mock.calls).toEqual([sent(["B", "A", "C"])]);
      expect(said()).toBe("Beto, posición 1 de 3");
      again(browser({ profiles: [B, A, C] }));
      expect(grip("Beto")).toHaveFocus();
    });

    it("stops at the ends in the menu", async () => {
      open(THREE);
      await userEvent.click(grip("Ana"));
      expect(screen.getByRole("menuitem", { name: "Subir" })).toBeDisabled();
      await userEvent.keyboard("{Escape}");
      await userEvent.click(grip("Cami"));
      expect(screen.getByRole("menuitem", { name: "Bajar" })).toBeDisabled();
    });

    it("moves from the menu and comes back to the handle", async () => {
      const { run } = open(THREE);
      grip("Ana").focus();
      await userEvent.keyboard("{Enter}{Enter}");
      expect(run.mock.calls).toEqual([sent(["B", "A", "C"])]);
      expect(grip("Ana")).toHaveFocus();
    });

    it("moves by dragging", () => {
      const { run } = open(THREE);
      fireEvent.dragStart(rows()[2]);
      const over = createEvent.dragOver(rows()[0]);
      Object.defineProperty(over, "clientY", { value: -1 });
      fireEvent(rows()[0], over);
      fireEvent.drop(rows()[0]);
      expect(run.mock.calls).toEqual([sent(["C", "A", "B"])]);
      expect(said()).toBe("Cami, posición 1 de 3");
    });
  });

  it("sends the next palette color when the badge is clicked", async () => {
    const { run } = open(TWO);
    const badge = screen.getByRole("button", { name: "Cambiar el color de Personal" });
    await userEvent.click(badge);
    expect(run).toHaveBeenCalledWith("browsers_set_profile_color", {
      id: "google-chrome",
      profile: "Default",
      color: PALETTE[1],
    });
    expect(badge).toHaveFocus();
  });

  describe("nextColor", () => {
    it("starts the palette for an unknown color", () => {
      expect(nextColor(profile({ color: "#123456" }))).toBe(PALETTE[0]);
    });

    it("moves to the next one in the middle", () => {
      expect(nextColor(profile({ color: PALETTE[3] }))).toBe(PALETTE[4]);
    });

    it("wraps after the last for TaBear and browser colors", () => {
      const last = PALETTE[PALETTE.length - 1];
      expect(nextColor(profile({ color: last, color_from: "tabear" }))).toBe(PALETTE[0]);
      expect(nextColor(profile({ color: last, color_from: "browser" }))).toBe(PALETTE[0]);
    });

    it("gives the color back after the last for a person's color", () => {
      const last = PALETTE[PALETTE.length - 1];
      expect(nextColor(profile({ color: last, color_from: "person" }))).toBeNull();
    });

    it("matches without caring about case", () => {
      expect(nextColor(profile({ color: PALETTE[1].toUpperCase() }))).toBe(PALETTE[2]);
    });
  });

  it("describes where each profile's color and picture come from", () => {
    open(
      browser({
        profiles: [
          profile({ id: "A", name: "Foto", picture: "data:image/png;base64,AA==" }),
          profile({ id: "B", name: "Propio", color_from: "browser" }),
          profile({ id: "C", name: "Asignado", color_from: "tabear" }),
          profile({ id: "D", name: "Persona", color_from: "person" }),
        ],
      }),
    );
    const badge = (name: string) =>
      screen.getByRole("button", { name: `Cambiar el color de ${name}` });
    expect(badge("Foto")).toHaveAccessibleDescription("Carpeta A · foto de la cuenta");
    expect(badge("Propio")).toHaveAccessibleDescription("Carpeta B · color de Google Chrome");
    expect(badge("Asignado")).toHaveAccessibleDescription("Carpeta C · color asignado por TaBear");
    expect(badge("Persona")).toHaveAccessibleDescription("Carpeta D · color asignado por TaBear");
    expect(document.querySelector("img")).toHaveAttribute("src", "data:image/png;base64,AA==");
  });

  it("recognizes Gecko profiles by their folder path", () => {
    open(
      browser({
        id: "firefox",
        name: "Firefox",
        profiles: [profile({ id: "Profiles/abcd.default-release", name: "Principal" })],
      }),
    );
    expect(screen.getByText(/Leídos de profiles\.ini/)).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Administrar en Chrome" })).toBeInTheDocument();
  });

  describe("sourceOf", () => {
    it("tells the sources apart", () => {
      expect(sourceOf(TWO, [PERSONAL, WORK])).toBe("chromium");
      expect(sourceOf(TWO, [profile({ id: "x/y.default" })])).toBe("gecko");
      expect(sourceOf(browser({ id: "safari", exe: "/Applications/Safari.app" }), [])).toBe(
        "webkit",
      );
      expect(sourceOf(browser({ exe: "C:/odd.exe", id: "odd" }), [])).toBe("single");
    });
  });

  it("explains Safari without a manage button", () => {
    open(browser({ id: "safari", name: "Safari", exe: "/Applications/Safari.app" }));
    expect(screen.getByText(/Safari no deja que otra aplicación/)).toBeInTheDocument();
    expect(manager()).not.toBeInTheDocument();
  });

  it("explains a browser without a profile reader", () => {
    open(browser({ id: "odd", name: "Raro", exe: "C:/raro.exe" }));
    expect(screen.getByText(/tiene un solo perfil/)).toBeInTheDocument();
    expect(manager()).not.toBeInTheDocument();
  });

  describe("guarded profiles", () => {
    const guarded = (state: "unasked" | "refused", profiles: ProfileView[] = []) =>
      browser({ id: "brave", name: "Brave", profiles, profiles_guarded: state });

    it("shows no note for a browser that is not guarded", () => {
      open(TWO);
      expect(notes()).toHaveLength(0);
      expect(screen.queryByRole("button", { name: "Leer perfiles" })).not.toBeInTheDocument();
    });

    it("asks before reading and runs the read for that browser", async () => {
      const { run } = open(guarded("unasked"));
      expect(screen.getByText("macOS protege los datos de Brave")).toBeInTheDocument();
      expect(screen.queryByText(/tiene un solo perfil/)).not.toBeInTheDocument();
      expect(screen.queryByRole("button", { name: "Nuevo perfil" })).not.toBeInTheDocument();
      expect(manager()).not.toBeInTheDocument();
      await userEvent.click(screen.getByRole("button", { name: "Leer perfiles" }));
      expect(run).toHaveBeenCalledWith("browsers_read_profiles", { id: "brave" });
    });

    it("says how to allow it when macOS refused", async () => {
      invoke.mockResolvedValue(undefined);
      const { run } = open(guarded("refused"));
      expect(
        screen.getByText("macOS no dejó que TaBear leyera los perfiles de Brave"),
      ).toBeInTheDocument();
      expect(screen.queryByRole("button", { name: "Leer perfiles" })).not.toBeInTheDocument();

      await userEvent.click(screen.getByRole("button", { name: "Abrir Ajustes del Sistema" }));
      expect(invoke).toHaveBeenCalledWith("system_open_files_and_folders");
      expect(run).not.toHaveBeenCalled();

      await userEvent.click(screen.getByRole("button", { name: "Volver a intentar" }));
      expect(run).toHaveBeenCalledWith("browsers_read_profiles", { id: "brave" });
    });

    it("keeps the kept profiles on screen and says so", () => {
      open(guarded("unasked", [PERSONAL, WORK]));
      expect(
        screen.getByText(/usa los perfiles que TaBear leyó la última vez/),
      ).toBeInTheDocument();
      expect(screen.queryByText(/como un solo destino/)).not.toBeInTheDocument();
      expect(screen.getByText("Trabajo")).toBeInTheDocument();
    });

    it("says the picker shows one destination when nothing was kept", () => {
      open(guarded("unasked"));
      expect(screen.getByText(/muestra Brave como un solo destino/)).toBeInTheDocument();
      expect(screen.queryByText(/leyó la última vez/)).not.toBeInTheDocument();
    });
  });

  describe("manage", () => {
    const manage = () =>
      userEvent.click(screen.getByRole("button", { name: "Administrar en Chrome" }));

    it("says so when the platform cannot open it", async () => {
      invoke.mockResolvedValue(false);
      open(TWO);
      await manage();
      expect(invoke).toHaveBeenCalledWith("browsers_open_profile_manager", { id: "google-chrome" });
      expect(note()).toHaveTextContent(
        "Se abrió Google Chrome: administra sus perfiles desde ahí.",
      );
      expect(note()).toHaveClass("text-ink2");
      expect(note()).not.toHaveClass("text-danger");
    });

    it("says nothing when it opens", async () => {
      invoke.mockResolvedValue(true);
      open(TWO);
      await manage();
      expect(invoke).toHaveBeenCalled();
      expect(notes()).toHaveLength(0);
    });

    it("shows the plain error when it fails", async () => {
      invoke.mockRejectedValue("boom");
      open(TWO);
      await manage();
      expect(note()).toHaveTextContent("boom");
      expect(note()).toHaveClass("text-danger");
    });
  });

  describe("keys", () => {
    const other = browser({ id: "edge", name: "Edge", keys: { "": "7" } });
    const box = () => screen.getByLabelText("Tecla de Personal");
    async function type(key: string) {
      await userEvent.click(box());
      await userEvent.keyboard(key);
    }

    it("saves a valid key at once with the other rows' keys kept", async () => {
      const { run } = open(KEYED);
      await type("5");
      expect(run).toHaveBeenCalledWith("browsers_update", {
        id: "google-chrome",
        edit: expect.objectContaining({
          name: "Google Chrome",
          args: "--x",
          icon_path: "C:/i.png",
          keys: { Default: "5", "Profile 1": "W" },
        }),
      });
      expect(box()).toHaveFocus();
    });

    it("says a taken key as an alert in place of the folder and does not save", async () => {
      const { run } = open(KEYED, [other]);
      await type("7");
      const row = rows()[0];
      expect(within(row).getByRole("alert")).toHaveTextContent("Esa tecla ya la usa Edge");
      expect(within(row).queryByText(/^Carpeta/)).not.toBeInTheDocument();
      expect(box()).toHaveAttribute("aria-invalid", "true");
      expect(run).not.toHaveBeenCalled();
    });

    it("refuses a key another row of the same browser holds", async () => {
      const { run } = open(KEYED);
      await type("w");
      expect(screen.getByRole("alert")).toHaveTextContent("Dos perfiles no pueden compartir tecla");
      expect(run).not.toHaveBeenCalled();
    });

    it("lets Tab go through the key boxes without saving anything", async () => {
      const { run } = open(KEYED);
      box().focus();
      await userEvent.tab();
      expect(shown("Personal")).toHaveFocus();
      await userEvent.tab({ shift: true });
      await userEvent.tab({ shift: true });
      expect(box()).not.toHaveFocus();
      expect(document.body).not.toHaveFocus();
      expect(run).not.toHaveBeenCalled();
    });
  });

  describe("where the profiles come from", () => {
    const own = (over: Partial<BrowserView>) =>
      browser({
        custom: true,
        profiles: [profile({ id: "Default", name: "Casa", color_from: "browser" })],
        ...over,
      });

    const badge = () => screen.getByRole("button", { name: "Cambiar el color de Casa" });

    it("says the Local State file of a custom browser", () => {
      open(own({ profiles_from: "file", profiles_file: "D:/portable/Local State" }));
      expect(screen.getByText(/Leídos de D:\/portable\/Local State/)).toBeInTheDocument();
      expect(badge()).toHaveAccessibleDescription("Carpeta Default · color de su Local State");
    });

    it("falls back to the file name when none was kept", () => {
      open(own({ profiles_from: "file", profiles_file: null }));
      expect(screen.getByText(/Leídos de Local State:/)).toBeInTheDocument();
    });

    it("says they were saved in TaBear", () => {
      open(own({ profiles_from: "saved" }));
      expect(screen.getByText(/Guardados en la configuración de TaBear/)).toBeInTheDocument();
      expect(badge()).toHaveAccessibleDescription("Carpeta Default · color guardado en TaBear");
    });

    it("keeps the detected wording for a detected browser", () => {
      open(own({ custom: false, profiles_from: "detection" }));
      expect(screen.getByText(/Leídos de Local State: nombre y carpeta/)).toBeInTheDocument();
      expect(badge()).toHaveAccessibleDescription("Carpeta Default · color de Google Chrome");
    });
  });

  describe("new profile", () => {
    const EXTRA = profile({ id: "Profile 2", name: "Estudio", initial: "E" });
    const entry = () => screen.getByRole("button", { name: "Nuevo perfil" });
    const waitForIt = async () => {
      invoke.mockResolvedValue(true);
      await userEvent.click(entry());
      await userEvent.click(
        screen.getByRole("button", { name: "Abrir el gestor de Google Chrome" }),
      );
      await screen.findByRole("button", { name: "Ya lo creé, volver" });
    };

    it("offers the button next to manage for Chromium and Gecko browsers", () => {
      open(TWO);
      expect(entry()).toBeInTheDocument();
      expect(screen.getByRole("button", { name: "Administrar en Chrome" })).toBeInTheDocument();
    });

    it("offers the button for a Gecko browser", () => {
      open(
        browser({
          id: "firefox",
          name: "Firefox",
          profiles: [profile({ id: "Profiles/abcd.default-release", name: "Principal" })],
        }),
      );
      expect(entry()).toBeInTheDocument();
    });

    it.each([
      ["webkit", browser({ id: "safari", name: "Safari", exe: "/Applications/Safari.app" })],
      ["single profile", browser({ id: "odd", name: "Raro", exe: "C:/raro.exe" })],
    ])("leaves the button out for a %s browser", (_, b) => {
      open(b);
      expect(screen.queryByRole("button", { name: "Nuevo perfil" })).not.toBeInTheDocument();
    });

    it.each(["{Escape}", "{Tab}{Enter}"])(
      "opens the dialog and returns to the button after %s",
      async (keys) => {
        open(TWO);
        entry().focus();
        await userEvent.keyboard("{Enter}");
        expect(
          screen.getByRole("dialog", { name: "Nuevo perfil de Google Chrome" }),
        ).toBeInTheDocument();
        await userEvent.keyboard(keys);
        expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
        expect(entry()).toHaveFocus();
      },
    );

    it("reads the browsers again when the window regains focus while waiting", async () => {
      const { run } = open(TWO);
      await waitForIt();
      run.mockClear();
      await act(async () => {
        fireEvent.focus(window);
      });
      expect(run).toHaveBeenCalledWith("browsers_list");
    });

    it("still reads the browsers again on focus after the dialog closed, once per focus", async () => {
      const { run } = open(TWO);
      await waitForIt();
      await userEvent.keyboard("{Enter}");
      expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
      expect(entry()).toHaveFocus();
      run.mockClear();
      fireEvent.focus(window);
      expect(run).toHaveBeenCalledTimes(1);
      expect(run).toHaveBeenCalledWith("browsers_list");
    });

    it("reads the browsers again on coming back by the Dock after the dialog closed", async () => {
      const { run } = open(TWO);
      await waitForIt();
      await userEvent.keyboard("{Enter}");
      expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
      run.mockClear();
      await comeBackByTheDock();
      expect(run).toHaveBeenCalledTimes(1);
      expect(run).toHaveBeenCalledWith("browsers_list");
    });

    it("does not read again on focus before the dialog was ever opened", () => {
      const { run } = open(TWO);
      fireEvent.focus(window);
      expect(run).not.toHaveBeenCalled();
    });

    it("closes the dialog, marks the new profile and says so when one appears", async () => {
      const { again } = open(TWO);
      await waitForIt();
      again(browser({ profiles: [PERSONAL, WORK, EXTRA] }));
      expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
      expect(within(rows()[2]).getByText("Nuevo")).toBeInTheDocument();
      expect(within(rows()[0]).queryByText("Nuevo")).not.toBeInTheDocument();
      expect(within(rows()[1]).queryByText("Nuevo")).not.toBeInTheDocument();
      expect(note()).toHaveTextContent(
        "1 perfil nuevo detectado. Los nuevos ya están en el selector.",
      );
      expect(entry()).toHaveFocus();
    });

    it("counts several new profiles in the plural", async () => {
      const { again } = open(TWO);
      await waitForIt();
      const more = profile({ id: "Profile 3", name: "Otro", initial: "O" });
      again(browser({ profiles: [PERSONAL, WORK, EXTRA, more] }));
      expect(note()).toHaveTextContent("2 perfiles nuevos detectados");
      expect(screen.getAllByText("Nuevo")).toHaveLength(2);
    });
  });
});
