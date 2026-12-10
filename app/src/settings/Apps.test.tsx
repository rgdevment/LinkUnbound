import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { OfferedApps } from "./Apps";

const photos = (chosen: boolean) => ({ key: "Photos", name: "Photos", icon: null, chosen });
const PAINT = {
  key: "paintapp/mspaint.exe",
  name: "Paint",
  icon: "data:image/png;base64,AAAA",
  chosen: false,
};

describe("OfferedApps", () => {
  it("names the group by its extension and marks the chosen apps", () => {
    render(<OfferedApps kind="webp" apps={[photos(true), PAINT]} onToggle={vi.fn()} />);
    const group = screen.getByRole("group", { name: "En el selector, también: · .webp" });
    expect(group).toBeInTheDocument();
    expect(screen.getByRole("button", { name: /Photos/ })).toHaveAttribute("aria-pressed", "true");
    expect(screen.getByRole("button", { name: /Paint/ })).toHaveAttribute("aria-pressed", "false");
  });

  it("hands the app that was clicked to onToggle", async () => {
    const onToggle = vi.fn();
    render(<OfferedApps kind="webp" apps={[photos(true), PAINT]} onToggle={onToggle} />);
    await userEvent.click(screen.getByRole("button", { name: /Paint/ }));
    expect(onToggle).toHaveBeenCalledWith(PAINT);
  });
});
