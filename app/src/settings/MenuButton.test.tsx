import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useState } from "react";
import { describe, expect, it, vi } from "vitest";
import ConfirmDialog from "./ConfirmDialog";
import MenuButton, { type MenuItem } from "./MenuButton";

const ITEMS: MenuItem[] = [
  { id: "up", label: "Up", disabled: true },
  { id: "down", label: "Down" },
  { id: "hidden", label: "Hidden", disabled: true },
  { id: "first", label: "First" },
  { id: "last", label: "Last", disabled: true },
];

const item = (name: string) => screen.getByRole("menuitem", { name });
const opener = () => screen.getByRole("button", { name: "Options" });

async function opened(items = ITEMS) {
  const user = userEvent.setup();
  const onPick = vi.fn();
  render(
    <MenuButton look="icon" label="Options" items={items} onPick={onPick}>
      …
    </MenuButton>,
  );
  await user.tab();
  await user.keyboard("{Enter}");
  return { user, onPick };
}

describe("a menu", () => {
  it("opens with Enter on the first item that can be picked", async () => {
    await opened();
    expect(screen.getByRole("menu", { name: "Options" })).toBeInTheDocument();
    expect(opener()).toHaveAttribute("aria-expanded", "true");
    expect(item("Down")).toHaveFocus();
  });

  it("opens with Space too, without picking when the key comes up", async () => {
    const user = userEvent.setup();
    const onPick = vi.fn();
    render(
      <MenuButton look="icon" label="Options" items={ITEMS} onPick={onPick}>
        …
      </MenuButton>,
    );
    await user.tab();
    await user.keyboard(" ");
    expect(item("Down")).toHaveFocus();
    expect(onPick).not.toHaveBeenCalled();
  });

  it("walks with the arrows past what is disabled, round the ends, and with Home and End", async () => {
    const { user } = await opened();
    await user.keyboard("{ArrowDown}");
    expect(item("First")).toHaveFocus();
    await user.keyboard("{ArrowDown}");
    expect(item("Down")).toHaveFocus();
    await user.keyboard("{ArrowUp}");
    expect(item("First")).toHaveFocus();
    await user.keyboard("{Home}");
    expect(item("Down")).toHaveFocus();
    await user.keyboard("{End}");
    expect(item("First")).toHaveFocus();
  });

  it("picks with Enter and gives the focus back to its button", async () => {
    const { user, onPick } = await opened();
    await user.keyboard("{ArrowDown}{Enter}");
    expect(onPick).toHaveBeenCalledExactlyOnceWith("first");
    expect(screen.queryByRole("menu")).toBeNull();
    expect(opener()).toHaveFocus();
    expect(opener()).toHaveAttribute("aria-expanded", "false");
  });

  it("does not pick with the Enter still held from opening it", async () => {
    const user = userEvent.setup();
    const onPick = vi.fn();
    render(
      <MenuButton look="icon" label="Options" items={ITEMS} onPick={onPick}>
        …
      </MenuButton>,
    );
    await user.tab();
    await user.keyboard("{Enter>5/}");
    expect(onPick).not.toHaveBeenCalled();
    expect(item("Down")).toHaveFocus();
  });

  it.each([["{Escape}"], ["{Tab}"], ["{Shift>}{Tab}{/Shift}"]])(
    "closes with %s, back on its button, and picks nothing",
    async (keys) => {
      const { user, onPick } = await opened();
      await user.keyboard(keys);
      expect(screen.queryByRole("menu")).toBeNull();
      expect(opener()).toHaveFocus();
      expect(onPick).not.toHaveBeenCalled();
    },
  );

  it("keeps its Escape from whatever is behind", async () => {
    const user = userEvent.setup();
    const behind = vi.fn();
    document.addEventListener("keydown", behind);
    render(
      <MenuButton look="icon" label="Options" items={ITEMS} onPick={() => {}}>
        …
      </MenuButton>,
    );
    await user.click(opener());
    await user.keyboard("{Escape}");
    document.removeEventListener("keydown", behind);
    expect(behind).not.toHaveBeenCalled();
  });

  it("closes with a click outside, which does nothing else", async () => {
    const { user, onPick } = await opened();
    await user.click(screen.getByTestId("menu-away"));
    expect(screen.queryByRole("menu")).toBeNull();
    expect(opener()).toHaveFocus();
    expect(onPick).not.toHaveBeenCalled();
  });

  it("has one highlight: the mouse takes the focus with it, and the arrows go on from there", async () => {
    const { user } = await opened();
    await user.hover(item("First"));
    expect(item("First")).toHaveFocus();
    await user.keyboard("{ArrowUp}");
    expect(item("Down")).toHaveFocus();
  });

  it("opens on the one in use when it is a choice", async () => {
    await opened([
      { id: "a", label: "Chrome", checked: false },
      { id: "b", label: "Firefox", checked: true },
    ]);
    const chosen = screen.getByRole("menuitemradio", { name: "Firefox" });
    expect(chosen).toHaveFocus();
    expect(chosen).toBeChecked();
  });

  it("can be left with Escape when nothing in it can be picked", async () => {
    const { user } = await opened([{ id: "a", label: "Alone", disabled: true }]);
    expect(screen.getByRole("menu")).toHaveFocus();
    await user.keyboard("{Escape}");
    expect(opener()).toHaveFocus();
  });

  it("closes when the window changes size, since its button moved", async () => {
    await opened();
    window.dispatchEvent(new Event("resize"));
    await vi.waitFor(() => expect(screen.queryByRole("menu")).toBeNull());
    expect(opener()).toHaveFocus();
  });
});

const DANGER = { title: "Reset the settings", body: "Every rule is deleted.", go: "Reset" };

function Asks({ onConfirm }: { onConfirm: () => void }) {
  const [asking, setAsking] = useState(false);
  return (
    <main>
      <MenuButton
        look="icon"
        label="Options"
        items={[{ id: "reset", label: "Reset…" }]}
        onPick={() => setAsking(true)}
      >
        …
      </MenuButton>
      {asking && (
        <ConfirmDialog
          {...DANGER}
          onConfirm={() => {
            setAsking(false);
            onConfirm();
          }}
          onCancel={() => setAsking(false)}
        />
      )}
    </main>
  );
}

describe("a dialog that asks first", () => {
  const cancel = () => screen.getByRole("button", { name: "Cancelar" });
  const go = () => screen.getByRole("button", { name: "Reset" });

  async function asked() {
    const user = userEvent.setup();
    const onConfirm = vi.fn();
    render(<Asks onConfirm={onConfirm} />);
    await user.tab();
    await user.keyboard("{Enter}{Enter}");
    return { user, onConfirm };
  }

  it("opens on Cancel and says what it is about", async () => {
    const { onConfirm } = await asked();
    const dialog = screen.getByRole("alertdialog", { name: DANGER.title });
    expect(dialog).toHaveAccessibleDescription(DANGER.body);
    expect(dialog).toHaveAttribute("aria-modal", "true");
    expect(cancel()).toHaveFocus();
    expect(onConfirm).not.toHaveBeenCalled();
  });

  it("keeps Tab inside, both ways", async () => {
    const { user } = await asked();
    await user.tab();
    expect(go()).toHaveFocus();
    await user.tab();
    expect(cancel()).toHaveFocus();
    await user.tab({ shift: true });
    expect(go()).toHaveFocus();
  });

  it.each([["{Escape}"], ["{Enter}"]])(
    "cancels with %s and goes back to what opened it",
    async (key) => {
      const { user, onConfirm } = await asked();
      await user.keyboard(key);
      expect(screen.queryByRole("alertdialog")).toBeNull();
      expect(onConfirm).not.toHaveBeenCalled();
      expect(opener()).toHaveFocus();
    },
  );

  it("takes no answer from an Enter that is held down", async () => {
    const { user, onConfirm } = await asked();
    await user.keyboard("{Escape}{Enter}{Enter>4/}");
    expect(cancel()).toHaveFocus();
    expect(onConfirm).not.toHaveBeenCalled();
  });

  it("goes ahead only from its own button", async () => {
    const { user, onConfirm } = await asked();
    await user.tab();
    await user.keyboard("{Enter}");
    expect(onConfirm).toHaveBeenCalledTimes(1);
    expect(opener()).toHaveFocus();
  });
});
