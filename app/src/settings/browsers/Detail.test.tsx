import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { answers, CHROME, EDGE, invoke, MINE, ODD } from "../../tests/browsers";
import Browsers from "./List";

vi.mock("@tauri-apps/api/core", async () => (await import("../../tests/browsers")).core);

describe("browser profiles", () => {
  beforeEach(() => {
    invoke.mockReset();
    answers([CHROME, EDGE, ODD, MINE]);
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
});
