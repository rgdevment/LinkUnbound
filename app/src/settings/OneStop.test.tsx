import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useState } from "react";
import { describe, expect, it } from "vitest";
import OneStop from "./OneStop";

function Shell({ update = false }: { update?: boolean }) {
  const [page, setPage] = useState("Rules");
  const place = (name: string) => (
    <button
      type="button"
      aria-current={page === name ? "page" : undefined}
      onClick={() => setPage(name)}
    >
      {name}
    </button>
  );
  return (
    <>
      <button type="button">before</button>
      <OneStop label="Sections">
        {place("Browsers")}
        {place("Rules")}
        {place("Defaults")}
        <div>
          {update && <button type="button">Update</button>}
          {place("About")}
        </div>
      </OneStop>
      <button type="button">after</button>
    </>
  );
}

const button = (name: string) => screen.getByRole("button", { name });

describe("the sections", () => {
  it("are one stop of Tab, on the open one, both ways", async () => {
    const user = userEvent.setup();
    render(<Shell />);
    await user.tab();
    await user.tab();
    expect(button("Rules")).toHaveFocus();
    await user.tab();
    expect(button("after")).toHaveFocus();
    await user.tab({ shift: true });
    expect(button("Rules")).toHaveFocus();
    await user.tab({ shift: true });
    expect(button("before")).toHaveFocus();
  });

  it("are walked with the arrows, Home and End, at any depth, and open only with Enter", async () => {
    const user = userEvent.setup();
    render(<Shell update />);
    button("Rules").focus();
    await user.keyboard("{ArrowDown}{ArrowDown}");
    expect(button("Update")).toHaveFocus();
    await user.keyboard("{End}");
    expect(button("About")).toHaveFocus();
    await user.keyboard("{ArrowDown}");
    expect(button("Browsers")).toHaveFocus();
    await user.keyboard("{ArrowUp}{Home}");
    expect(button("Browsers")).toHaveFocus();
    expect(button("Rules")).toHaveAttribute("aria-current", "page");
    await user.keyboard("{Enter}");
    expect(button("Browsers")).toHaveAttribute("aria-current", "page");
    expect(button("Browsers")).toHaveFocus();
  });

  it("are left in one Tab from any of them, and entered again on the open one", async () => {
    const user = userEvent.setup();
    render(<Shell />);
    button("Rules").focus();
    await user.keyboard("{End}");
    await user.tab({ shift: true });
    expect(button("before")).toHaveFocus();
    await user.tab();
    expect(button("Rules")).toHaveFocus();
  });

  it("take in a button that arrives later without a second stop", async () => {
    const user = userEvent.setup();
    const { rerender } = render(<Shell />);
    rerender(<Shell update />);
    button("Rules").focus();
    await user.tab();
    expect(button("after")).toHaveFocus();
  });
});
