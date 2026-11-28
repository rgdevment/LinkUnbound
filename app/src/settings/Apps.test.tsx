import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import Apps from "./Apps";

const invoke = vi.fn();
vi.mock("@tauri-apps/api/core", () => ({ invoke: (...a: unknown[]) => invoke(...a) }));

const PHOTOS = { key: "Photos", name: "Photos", icon: null, kinds: ["svg", "webp"], hidden: false };
const PAINT = {
  key: "paintapp/mspaint.exe",
  name: "Paint",
  icon: null,
  kinds: ["webp"],
  hidden: true,
};

describe("apps for files", () => {
  beforeEach(() => invoke.mockReset());

  it("lists each app with the types it opens, and sends the switch flipped", async () => {
    invoke.mockResolvedValue([PHOTOS, PAINT]);
    render(<Apps />);
    expect(await screen.findByText(".svg · .webp")).toBeInTheDocument();
    const paint = screen.getByRole("switch", { name: "Mostrar Paint en el selector" });
    expect(paint).toHaveAttribute("aria-checked", "false");
    await userEvent.click(paint);
    expect(invoke).toHaveBeenCalledWith("apps_set_hidden", {
      key: "paintapp/mspaint.exe",
      hidden: false,
    });
  });

  it("shows nothing where the system offers no apps", async () => {
    invoke.mockResolvedValue([]);
    const { container } = render(<Apps />);
    await vi.waitFor(() => expect(invoke).toHaveBeenCalledWith("apps_list", {}));
    expect(container).toBeEmptyDOMElement();
  });
});
