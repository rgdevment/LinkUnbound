import { fireEvent, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import Detail, { nextColor, sourceOf } from "./Detail";
import { PALETTE } from "./palette";
import type { BrowserView, ProfileView } from "./types";

const { invoke } = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke }));

const profile = (over: Partial<ProfileView> = {}): ProfileView => ({
  id: "Default",
  name: "Personal",
  color: PALETTE[0],
  color_from: "tabear",
  initial: "P",
  picture: null,
  is_default: false,
  hidden: false,
  key: null,
  ...over,
});

const browser = (over: Partial<BrowserView> = {}): BrowserView => ({
  id: "google-chrome",
  name: "Google Chrome",
  short: "Chrome",
  exe: "C:/Program Files/Google/Chrome/chrome.exe",
  profiles: [],
  private: true,
  custom: false,
  hidden: false,
  icon: null,
  args: "",
  private_flag: null,
  icon_path: null,
  profile_names: [],
  keys: {},
  shown_keys: {},
  hidden_profiles: [],
  profiles_guarded: null,
  ...over,
});

const PERSONAL = profile({ is_default: true, key: "1" });
const WORK = profile({ id: "Profile 1", name: "Trabajo", initial: "T", key: "W" });
const TWO = browser({ profiles: [PERSONAL, WORK] });

function open(b: BrowserView) {
  const run = vi.fn();
  const back = vi.fn();
  render(<Detail browser={b} run={run} onBack={back} />);
  return { run, back };
}

describe("browser detail", () => {
  beforeEach(() => {
    invoke.mockReset();
  });

  it("draws nothing without a way back", () => {
    const { container } = render(<Detail browser={TWO} run={vi.fn()} />);
    expect(container).toBeEmptyDOMElement();
  });

  it("shows the only profile of a Chromium browser with the how note and manage button", () => {
    open(browser({ profiles: [PERSONAL] }));
    const row = screen.getByRole("listitem");
    expect(row).toHaveTextContent("Personal");
    expect(row).toHaveTextContent("Predeterminado");
    expect(row.querySelector("kbd")).toHaveTextContent("1");
    expect(screen.getByRole("switch", { name: "Mostrar Personal en el selector" })).toBeChecked();
    expect(screen.getByText(/Leídos de Local State/)).toBeInTheDocument();
    expect(
      screen.getByRole("button", { name: "Administrar en Google Chrome" }),
    ).toBeInTheDocument();
  });

  it("makes a visible profile the default", async () => {
    const { run } = open(TWO);
    await userEvent.click(screen.getByRole("button", { name: "Hacer predeterminado" }));
    expect(run).toHaveBeenCalledWith("browsers_make_profile_default", {
      id: "google-chrome",
      profile: "Profile 1",
    });
  });

  it("gives a hidden profile no default button nor key, and its switch brings it back", async () => {
    const { run } = open(browser({ profiles: [PERSONAL, { ...WORK, hidden: true }] }));
    expect(screen.queryByRole("button", { name: "Hacer predeterminado" })).not.toBeInTheDocument();
    expect(screen.queryByText("W")).not.toBeInTheDocument();
    const sw = screen.getByRole("switch", { name: "Mostrar Trabajo en el selector" });
    expect(sw).not.toBeChecked();
    await userEvent.click(sw);
    expect(run).toHaveBeenCalledWith("browsers_set_profile_hidden", {
      id: "google-chrome",
      profile: "Profile 1",
      hidden: false,
    });
  });

  it("disables the profile switches while the browser is hidden", () => {
    open(browser({ profiles: [PERSONAL, WORK], hidden: true }));
    expect(screen.getByRole("switch", { name: "Mostrar Personal en el selector" })).toBeDisabled();
    expect(screen.getByRole("switch", { name: "Mostrar Trabajo en el selector" })).toBeDisabled();
  });

  it("disables the first arrow up and the last arrow down, and swaps on click", async () => {
    const { run } = open(TWO);
    expect(screen.getByRole("button", { name: "Subir Personal" })).toBeDisabled();
    expect(screen.getByRole("button", { name: "Bajar Trabajo" })).toBeDisabled();
    await userEvent.click(screen.getByRole("button", { name: "Bajar Personal" }));
    expect(run).toHaveBeenCalledWith("browsers_reorder_profiles", {
      id: "google-chrome",
      profiles: ["Profile 1", "Default"],
    });
  });

  it("sends the next palette color when the badge is clicked", async () => {
    const { run } = open(TWO);
    await userEvent.click(screen.getByRole("button", { name: "Cambiar el color de Personal" }));
    expect(run).toHaveBeenCalledWith("browsers_set_profile_color", {
      id: "google-chrome",
      profile: "Default",
      color: PALETTE[1],
    });
  });

  describe("nextColor", () => {
    it("starts the palette for an unknown color", () => {
      expect(nextColor(profile({ color: "#123456" }))).toBe(PALETTE[0]);
    });

    it("moves to the next one in the middle", () => {
      expect(nextColor(profile({ color: PALETTE[3] }))).toBe(PALETTE[4]);
    });

    it("wraps after the last for tabear and browser colors", () => {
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
    expect(screen.getByText("Carpeta A · foto de la cuenta")).toBeInTheDocument();
    expect(screen.getByText("Carpeta B · color de Google Chrome")).toBeInTheDocument();
    expect(screen.getByText("Carpeta C · color asignado por tabear")).toBeInTheDocument();
    expect(screen.getByText("Carpeta D · color asignado por tabear")).toBeInTheDocument();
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
    expect(screen.getByRole("button", { name: "Administrar en Firefox" })).toBeInTheDocument();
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
    expect(screen.queryByRole("button", { name: /Administrar/ })).not.toBeInTheDocument();
  });

  it("explains a browser without a profile reader", () => {
    open(browser({ id: "odd", name: "Raro", exe: "C:/raro.exe" }));
    expect(screen.getByText(/tiene un solo perfil/)).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: /Administrar/ })).not.toBeInTheDocument();
  });

  describe("guarded profiles", () => {
    const guarded = (state: "unasked" | "refused", profiles: ProfileView[] = []) =>
      browser({ id: "brave", name: "Brave", profiles, profiles_guarded: state });

    it("shows no note for a browser that is not guarded", () => {
      open(TWO);
      expect(screen.queryByRole("status")).not.toBeInTheDocument();
      expect(screen.queryByRole("button", { name: "Leer perfiles" })).not.toBeInTheDocument();
    });

    it("asks before reading and runs the read for that browser", async () => {
      const { run } = open(guarded("unasked"));
      expect(screen.getByText("macOS protege los datos de Brave")).toBeInTheDocument();
      expect(screen.queryByText(/tiene un solo perfil/)).not.toBeInTheDocument();
      expect(screen.queryByRole("button", { name: "Nuevo perfil" })).not.toBeInTheDocument();
      expect(screen.queryByRole("button", { name: /Administrar/ })).not.toBeInTheDocument();
      await userEvent.click(screen.getByRole("button", { name: "Leer perfiles" }));
      expect(run).toHaveBeenCalledWith("browsers_read_profiles", { id: "brave" });
    });

    it("says how to allow it when macOS refused", async () => {
      invoke.mockResolvedValue(undefined);
      const { run } = open(guarded("refused"));
      expect(
        screen.getByText("macOS no dejó que tabear leyera los perfiles de Brave"),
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
        screen.getByText(/usa los perfiles que tabear leyó la última vez/),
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
      userEvent.click(screen.getByRole("button", { name: "Administrar en Google Chrome" }));

    it("says so when the platform cannot open it", async () => {
      invoke.mockResolvedValue(false);
      open(TWO);
      await manage();
      expect(invoke).toHaveBeenCalledWith("browsers_open_profile_manager", { id: "google-chrome" });
      const status = await screen.findByRole("status");
      expect(status).toHaveTextContent(
        "Se abrió Google Chrome: administra sus perfiles desde ahí.",
      );
      expect(status).toHaveClass("text-ink-2");
      expect(status).not.toHaveClass("text-caution");
    });

    it("says nothing when it opens", async () => {
      invoke.mockResolvedValue(true);
      open(TWO);
      await manage();
      expect(invoke).toHaveBeenCalled();
      expect(screen.queryByRole("status")).not.toBeInTheDocument();
    });

    it("shows the plain error when it fails", async () => {
      invoke.mockRejectedValue("boom");
      open(TWO);
      await manage();
      const status = await screen.findByRole("status");
      expect(status).toHaveTextContent("boom");
      expect(status).toHaveClass("text-caution");
    });
  });

  it("goes back from the breadcrumb and hides the browser with its switch", async () => {
    const { run, back } = open(TWO);
    await userEvent.click(screen.getByRole("button", { name: "Navegadores" }));
    expect(back).toHaveBeenCalled();
    await userEvent.click(
      screen.getByRole("switch", { name: "Mostrar Google Chrome en el selector" }),
    );
    expect(run).toHaveBeenCalledWith("browsers_set_hidden", { id: "google-chrome", hidden: true });
  });

  describe("header actions", () => {
    const CUSTOM = browser({
      id: "custom-1",
      name: "Chrome sin extensiones",
      custom: true,
      profile_names: [["", ""]],
      shown_keys: { "": "3" },
    });

    it("opens the form in place of the card, saves it and cancels it", async () => {
      const { run } = open(CUSTOM);
      await userEvent.click(screen.getByRole("button", { name: "Editar Chrome sin extensiones" }));
      expect(screen.getByRole("button", { name: "Guardar" })).toBeInTheDocument();
      await userEvent.click(screen.getByRole("button", { name: "Cancelar" }));
      expect(screen.queryByRole("button", { name: "Guardar" })).not.toBeInTheDocument();
      await userEvent.click(screen.getByRole("button", { name: "Editar Chrome sin extensiones" }));
      await userEvent.click(screen.getByRole("button", { name: "Guardar" }));
      expect(run).toHaveBeenCalledWith("browsers_update", {
        id: "custom-1",
        edit: expect.objectContaining({ name: "Chrome sin extensiones", exe: CUSTOM.exe }),
      });
    });

    it("keeps the form open when a new browser object arrives without a save", async () => {
      const run = vi.fn();
      const { rerender } = render(<Detail browser={CUSTOM} run={run} onBack={vi.fn()} />);
      await userEvent.click(screen.getByRole("button", { name: "Editar Chrome sin extensiones" }));
      rerender(<Detail browser={{ ...CUSTOM }} run={run} onBack={vi.fn()} />);
      expect(screen.getByRole("button", { name: "Guardar" })).toBeInTheDocument();
    });

    it("closes the form when a new browser object arrives after a save", async () => {
      const run = vi.fn();
      const { rerender } = render(<Detail browser={CUSTOM} run={run} onBack={vi.fn()} />);
      await userEvent.click(screen.getByRole("button", { name: "Editar Chrome sin extensiones" }));
      await userEvent.click(screen.getByRole("button", { name: "Guardar" }));
      rerender(<Detail browser={{ ...CUSTOM }} run={run} onBack={vi.fn()} />);
      expect(screen.queryByRole("button", { name: "Guardar" })).not.toBeInTheDocument();
    });

    it("drops the form, the confirm and the manager status when another browser opens", async () => {
      invoke.mockResolvedValue(false);
      const run = vi.fn();
      const onBack = vi.fn();
      const { rerender } = render(<Detail browser={CUSTOM} run={run} onBack={onBack} />);
      await userEvent.click(screen.getByRole("button", { name: "Editar Chrome sin extensiones" }));
      await userEvent.click(screen.getByRole("button", { name: "Cancelar" }));
      await userEvent.click(screen.getByRole("button", { name: "Editar Chrome sin extensiones" }));
      await userEvent.click(
        screen.getByRole("button", { name: "Eliminar Chrome sin extensiones" }),
      );
      expect(screen.getByRole("alertdialog")).toBeInTheDocument();
      rerender(<Detail browser={TWO} run={run} onBack={onBack} />);
      expect(screen.queryByRole("alertdialog")).not.toBeInTheDocument();
      expect(screen.queryByRole("button", { name: "Guardar" })).not.toBeInTheDocument();
      await userEvent.click(screen.getByRole("button", { name: "Administrar en Google Chrome" }));
      expect(await screen.findByRole("status")).toBeInTheDocument();
      rerender(
        <Detail browser={{ ...TWO, id: "brave", name: "Brave" }} run={run} onBack={onBack} />,
      );
      expect(screen.queryByRole("status")).not.toBeInTheDocument();
    });

    it("duplicates the browser", async () => {
      const { run } = open(TWO);
      await userEvent.click(screen.getByRole("button", { name: "Duplicar Google Chrome" }));
      expect(run).toHaveBeenCalledWith("browsers_duplicate", { id: "google-chrome" });
    });

    it("removes a custom browser after confirming", async () => {
      const { run } = open(CUSTOM);
      await userEvent.click(
        screen.getByRole("button", { name: "Eliminar Chrome sin extensiones" }),
      );
      expect(run).not.toHaveBeenCalled();
      await userEvent.click(
        within(screen.getByRole("alertdialog")).getByRole("button", { name: "Eliminar" }),
      );
      expect(run).toHaveBeenCalledWith("browsers_remove", { id: "custom-1" });
      expect(screen.queryByRole("alertdialog")).not.toBeInTheDocument();
    });

    it("leaves a detected browser without the remove button", () => {
      open(TWO);
      expect(screen.queryByRole("button", { name: /^Eliminar/ })).not.toBeInTheDocument();
    });
  });

  it("draws the crumb as a level two heading", () => {
    open(TWO);
    expect(screen.getByRole("heading", { level: 2, name: /Google Chrome/ })).toBeInTheDocument();
  });

  describe("focus after a reorder", () => {
    const A = profile({ id: "A", name: "Ana", is_default: true });
    const B = profile({ id: "B", name: "Beto" });
    const C = profile({ id: "C", name: "Cami" });

    it("moves to the other arrow when the pressed one is now disabled", async () => {
      const run = vi.fn();
      const onBack = vi.fn();
      const { rerender } = render(
        <Detail browser={browser({ profiles: [A, B] })} run={run} onBack={onBack} />,
      );
      await userEvent.click(screen.getByRole("button", { name: "Subir Beto" }));
      rerender(<Detail browser={browser({ profiles: [B, A] })} run={run} onBack={onBack} />);
      expect(screen.getByRole("button", { name: "Subir Beto" })).toBeDisabled();
      expect(screen.getByRole("button", { name: "Bajar Beto" })).toHaveFocus();
    });

    it("stays on the same arrow when it can still be pressed", async () => {
      const run = vi.fn();
      const onBack = vi.fn();
      const { rerender } = render(
        <Detail browser={browser({ profiles: [A, B, C] })} run={run} onBack={onBack} />,
      );
      await userEvent.click(screen.getByRole("button", { name: "Bajar Ana" }));
      rerender(<Detail browser={browser({ profiles: [B, A, C] })} run={run} onBack={onBack} />);
      expect(screen.getByRole("button", { name: "Bajar Ana" })).toHaveFocus();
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
      expect(
        screen.getByRole("button", { name: "Administrar en Google Chrome" }),
      ).toBeInTheDocument();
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

    it("leaves the button out for webkit and single profile browsers", () => {
      const { unmount } = render(
        <Detail
          browser={browser({ id: "safari", name: "Safari", exe: "/Applications/Safari.app" })}
          run={vi.fn()}
          onBack={vi.fn()}
        />,
      );
      expect(screen.queryByRole("button", { name: "Nuevo perfil" })).not.toBeInTheDocument();
      unmount();
      open(browser({ id: "odd", name: "Raro", exe: "C:/raro.exe" }));
      expect(screen.queryByRole("button", { name: "Nuevo perfil" })).not.toBeInTheDocument();
    });

    it("opens the dialog from the button", async () => {
      open(TWO);
      expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
      await userEvent.click(entry());
      expect(
        screen.getByRole("dialog", { name: "Nuevo perfil de Google Chrome" }),
      ).toBeInTheDocument();
    });

    it("reads the browsers again when the window regains focus while waiting", async () => {
      const { run } = open(TWO);
      await waitForIt();
      run.mockClear();
      fireEvent.focus(window);
      expect(run).toHaveBeenCalledWith("browsers_list");
    });

    it("still reads the browsers again on focus after the dialog closed, once per focus", async () => {
      const { run } = open(TWO);
      await waitForIt();
      await userEvent.click(screen.getByRole("button", { name: "Ya lo creé, volver" }));
      expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
      run.mockClear();
      fireEvent.focus(window);
      expect(run).toHaveBeenCalledTimes(1);
      expect(run).toHaveBeenCalledWith("browsers_list");
    });

    it("does not read again on focus before the dialog was ever opened", () => {
      const { run } = open(TWO);
      fireEvent.focus(window);
      expect(run).not.toHaveBeenCalled();
    });

    it("closes the dialog, marks the new profile and says so when one appears", async () => {
      const run = vi.fn();
      const onBack = vi.fn();
      const { rerender } = render(<Detail browser={TWO} run={run} onBack={onBack} />);
      await waitForIt();
      rerender(
        <Detail
          browser={browser({ profiles: [PERSONAL, WORK, EXTRA] })}
          run={run}
          onBack={onBack}
        />,
      );
      expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
      const rows = screen.getAllByRole("listitem");
      expect(within(rows[2]).getByText("Nuevo")).toBeInTheDocument();
      expect(within(rows[0]).queryByText("Nuevo")).not.toBeInTheDocument();
      expect(within(rows[1]).queryByText("Nuevo")).not.toBeInTheDocument();
      expect(screen.getByRole("status")).toHaveTextContent(
        "1 perfil nuevo detectado. Los nuevos ya están en el selector.",
      );
    });

    it("counts several new profiles in the plural", async () => {
      const run = vi.fn();
      const onBack = vi.fn();
      const { rerender } = render(<Detail browser={TWO} run={run} onBack={onBack} />);
      await waitForIt();
      const more = profile({ id: "Profile 3", name: "Otro", initial: "O" });
      rerender(
        <Detail
          browser={browser({ profiles: [PERSONAL, WORK, EXTRA, more] })}
          run={run}
          onBack={onBack}
        />,
      );
      expect(screen.getByRole("status")).toHaveTextContent("2 perfiles nuevos detectados");
      expect(screen.getAllByText("Nuevo")).toHaveLength(2);
    });

    it("clears the dialog and the marks when another browser opens", async () => {
      const run = vi.fn();
      const onBack = vi.fn();
      const { rerender } = render(<Detail browser={TWO} run={run} onBack={onBack} />);
      await waitForIt();
      rerender(
        <Detail
          browser={browser({ profiles: [PERSONAL, WORK, EXTRA] })}
          run={run}
          onBack={onBack}
        />,
      );
      expect(screen.getByText("Nuevo")).toBeInTheDocument();
      rerender(
        <Detail
          browser={browser({ id: "brave", name: "Brave", profiles: [PERSONAL, WORK, EXTRA] })}
          run={run}
          onBack={onBack}
        />,
      );
      expect(screen.queryByText("Nuevo")).not.toBeInTheDocument();
      expect(screen.queryByRole("status")).not.toBeInTheDocument();
      expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
    });

    it("drops an open dialog when another browser opens", async () => {
      const run = vi.fn();
      const onBack = vi.fn();
      const { rerender } = render(<Detail browser={TWO} run={run} onBack={onBack} />);
      await userEvent.click(entry());
      expect(screen.getByRole("dialog")).toBeInTheDocument();
      rerender(
        <Detail browser={{ ...TWO, id: "brave", name: "Brave" }} run={run} onBack={onBack} />,
      );
      expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
    });
  });
});
