import { act, fireEvent, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { page } from "../../tests/page";
import { comeBackByTheDock } from "../../tests/window";
import NewProfile from "./NewProfile";
import type { BrowserView } from "./types";

const { invoke } = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/event", async () => (await import("../../tests/window")).events);
vi.mock("@tauri-apps/api/core", () => ({ invoke }));

const CHROME = {
  id: "google-chrome",
  name: "Google Chrome",
  short: "Chrome",
  exe: "C:/Program Files/Google/Chrome/chrome.exe",
  profiles: [],
  profiles_from: "detection",
  profiles_file: null,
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
} as BrowserView;

function open(found = 0) {
  const reread = vi.fn();
  const onClose = vi.fn();
  const drawn = (next: number) =>
    page(<NewProfile browser={CHROME} found={next} reread={reread} onClose={onClose} />);
  const view = render(drawn(found));
  return { reread, onClose, again: (next: number) => view.rerender(drawn(next)), ...view };
}

const status = () => screen.getAllByRole("status").find((one) => one.closest("main"));
const primary = () => screen.getByRole("button", { name: "Abrir el gestor de Google Chrome" });

async function toWaiting(manager = true) {
  invoke.mockResolvedValue(manager);
  await userEvent.click(primary());
  await screen.findByRole("button", { name: "Ya lo creé, volver" });
}

describe("new profile dialog", () => {
  beforeEach(() => {
    invoke.mockReset();
  });

  it("explains the three steps in a modal dialog", () => {
    open();
    const dialog = screen.getByRole("dialog", { name: "Nuevo perfil de Google Chrome" });
    expect(dialog).toHaveAttribute("aria-modal", "true");
    expect(screen.getByRole("heading", { name: "Nuevo perfil de Google Chrome" })).toBeVisible();
    expect(screen.getAllByRole("listitem")).toHaveLength(3);
    expect(screen.getByRole("button", { name: "Cancelar" })).toBeInTheDocument();
    expect(primary()).toBeEnabled();
  });

  it("puts the focus on the primary button when it opens", () => {
    open();
    expect(primary()).toHaveFocus();
  });

  it("returns the focus to the opener when it unmounts", () => {
    const opener = document.createElement("button");
    document.body.append(opener);
    opener.focus();
    const { unmount } = open();
    expect(primary()).toHaveFocus();
    unmount();
    expect(opener).toHaveFocus();
    opener.remove();
  });

  it("cancels with the Cancel button", async () => {
    const { onClose } = open();
    await userEvent.click(screen.getByRole("button", { name: "Cancelar" }));
    expect(onClose).toHaveBeenCalledTimes(1);
  });

  it("closes with Escape", async () => {
    const { onClose } = open();
    await userEvent.keyboard("{Escape}");
    expect(onClose).toHaveBeenCalledTimes(1);
  });

  it("keeps Tab inside the dialog in both directions", async () => {
    open();
    const cancel = screen.getByRole("button", { name: "Cancelar" });
    expect(primary()).toHaveFocus();
    await userEvent.tab();
    expect(cancel).toHaveFocus();
    await userEvent.tab({ shift: true });
    expect(primary()).toHaveFocus();
    await userEvent.tab({ shift: true });
    expect(cancel).toHaveFocus();
    await userEvent.tab({ shift: true });
    expect(primary()).toHaveFocus();
    await userEvent.tab();
    expect(cancel).toHaveFocus();
  });

  it.each([
    ["Tab", "{Tab}", "Cancelar"],
    ["Shift Tab", "{Shift>}{Tab}{/Shift}", "Abrir el gestor de Google Chrome"],
  ])("pulls the focus back in when %s starts outside the dialog", async (_, keys, landed) => {
    open();
    const outside = document.createElement("button");
    document.body.append(outside);
    outside.focus();
    await userEvent.keyboard(keys);
    expect(screen.getByRole("button", { name: landed })).toHaveFocus();
    outside.remove();
  });

  describe("opening the manager", () => {
    it("asks the browser manager to open and then waits", async () => {
      open();
      await toWaiting(true);
      expect(invoke).toHaveBeenCalledWith("browsers_open_profile_manager", { id: "google-chrome" });
      expect(
        screen.getByRole("dialog", { name: "Esperando a Google Chrome…" }),
      ).toBeInTheDocument();
      expect(status()).toHaveTextContent(/vuelve a leer los perfiles/);
      expect(screen.queryByText(/Se abrió Google Chrome/)).not.toBeInTheDocument();
    });

    it("says the browser itself opened when there is no manager", async () => {
      open();
      await toWaiting(false);
      expect(status()).toHaveTextContent(
        "Se abrió Google Chrome: administra sus perfiles desde ahí.",
      );
    });

    it("turns the button off while it opens, and leaves the focus on it", async () => {
      invoke.mockReturnValue(new Promise(() => {}));
      open();
      await userEvent.keyboard("{Enter}{Enter}");
      expect(primary()).toHaveFocus();
      expect(primary()).toHaveAttribute("aria-disabled", "true");
      expect(invoke).toHaveBeenCalledTimes(1);
    });

    it("stays on the steps with a plain alert and a usable button when it fails", async () => {
      invoke.mockRejectedValue("browserGone");
      open();
      await userEvent.click(primary());
      expect(await screen.findByRole("alert")).toHaveTextContent("Ese navegador ya no está");
      expect(primary()).toHaveAttribute("aria-disabled", "false");
      expect(screen.queryByRole("button", { name: "Ya lo creé, volver" })).not.toBeInTheDocument();
    });

    it("clears the alert when it is tried again", async () => {
      invoke.mockRejectedValueOnce("browserGone").mockResolvedValueOnce(true);
      open();
      await userEvent.click(primary());
      await screen.findByRole("alert");
      await userEvent.click(primary());
      await screen.findByRole("button", { name: "Ya lo creé, volver" });
      expect(screen.queryByRole("alert")).not.toBeInTheDocument();
    });

    it("moves the focus to the primary button of the waiting stage", async () => {
      open();
      await toWaiting();
      expect(screen.getByRole("button", { name: "Ya lo creé, volver" })).toHaveFocus();
    });

    it("ignores a promise that settles after it unmounts", async () => {
      const error = vi.spyOn(console, "error").mockImplementation(() => {});
      let settle: (v: boolean) => void = () => {};
      invoke.mockReturnValue(new Promise<boolean>((r) => (settle = r)));
      const { unmount } = open();
      await userEvent.click(primary());
      unmount();
      await act(async () => settle(true));
      expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
      expect(error).not.toHaveBeenCalled();
      error.mockRestore();
    });

    it("ignores a failure that arrives after it unmounts", async () => {
      let fail: (e: unknown) => void = () => {};
      invoke.mockReturnValue(new Promise<boolean>((_, r) => (fail = r)));
      const { unmount } = open();
      await userEvent.click(primary());
      unmount();
      await act(async () => fail("browserGone"));
      expect(screen.queryByRole("alert")).not.toBeInTheDocument();
    });
  });

  describe("waiting", () => {
    it("reads again each time the window regains focus", async () => {
      const { reread } = open();
      await toWaiting();
      reread.mockClear();
      const clock = vi.spyOn(performance, "now");
      for (const at of [1000, 5000]) {
        clock.mockReturnValue(at);
        fireEvent.focus(window);
      }
      expect(reread).toHaveBeenCalledTimes(2);
    });

    it("reads again on coming back by the Dock", async () => {
      const { reread } = open();
      await toWaiting();
      await comeBackByTheDock();
      expect(reread).toHaveBeenCalledTimes(1);
    });

    it("does not read on focus before the manager was opened", () => {
      const { reread } = open();
      fireEvent.focus(window);
      expect(reread).not.toHaveBeenCalled();
    });

    it("stops listening to focus after it unmounts", async () => {
      const { reread, unmount } = open();
      await toWaiting();
      reread.mockClear();
      unmount();
      fireEvent.focus(window);
      expect(reread).not.toHaveBeenCalled();
    });

    it("closes by itself once a new profile is found", async () => {
      const { onClose, again } = open();
      await toWaiting();
      expect(onClose).not.toHaveBeenCalled();
      again(1);
      expect(onClose).toHaveBeenCalledTimes(1);
    });

    it("does not close on a found count while still on the steps", () => {
      const { onClose } = open(1);
      expect(onClose).not.toHaveBeenCalled();
    });

    it("reads once and closes with the go back button", async () => {
      const { reread, onClose } = open();
      await toWaiting();
      reread.mockClear();
      await userEvent.click(screen.getByRole("button", { name: "Ya lo creé, volver" }));
      expect(reread).toHaveBeenCalledTimes(1);
      expect(onClose).toHaveBeenCalledTimes(1);
    });

    it("cancels and closes with Escape too", async () => {
      const { onClose } = open();
      await toWaiting();
      await userEvent.click(screen.getByRole("button", { name: "Cancelar" }));
      await userEvent.keyboard("{Escape}");
      expect(onClose).toHaveBeenCalledTimes(2);
    });
  });
});
