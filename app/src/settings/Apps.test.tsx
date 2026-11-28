import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import Apps from "./Apps";

const invoke = vi.fn();
vi.mock("@tauri-apps/api/core", () => ({ invoke: (...a: unknown[]) => invoke(...a) }));

const photos = (chosen: boolean) => ({ key: "Photos", name: "Photos", icon: null, chosen });
const PAINT = { key: "paintapp/mspaint.exe", name: "Paint", icon: null, chosen: false };

describe("apps for files", () => {
  beforeEach(() => invoke.mockReset());

  it("lists the apps of each type on their own, and chooses one for that type alone", async () => {
    invoke.mockResolvedValue([
      { kind: "svg", apps: [photos(false)] },
      { kind: "webp", apps: [photos(true), PAINT] },
    ]);
    render(<Apps />);
    const webp = await screen.findByRole("group", { name: ".webp" });
    const svg = screen.getByRole("group", { name: ".svg" });
    expect(within(webp).getByRole("button", { name: "Photos" })).toHaveAttribute(
      "aria-pressed",
      "true",
    );
    expect(within(svg).getByRole("button", { name: "Photos" })).toHaveAttribute(
      "aria-pressed",
      "false",
    );
    await userEvent.click(within(webp).getByRole("button", { name: "Paint" }));
    expect(invoke).toHaveBeenCalledWith("apps_set_chosen", {
      kind: "webp",
      key: "paintapp/mspaint.exe",
      chosen: true,
    });
  });

  it("shows nothing where the system offers no apps", async () => {
    invoke.mockResolvedValue([]);
    const { container } = render(<Apps />);
    await vi.waitFor(() => expect(invoke).toHaveBeenCalledWith("apps_list", {}));
    expect(container).toBeEmptyDOMElement();
  });
});
