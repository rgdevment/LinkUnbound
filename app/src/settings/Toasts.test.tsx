import { act, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import * as system from "../platform";
import { macos } from "../platform/macos";
import Live from "./Live";
import Toasts, { type Said, useToast } from "./Toasts";

beforeEach(() => {
  vi.useFakeTimers();
  // Testing Library moves fake timers along only when it finds this name.
  vi.stubGlobal("jest", { advanceTimersByTime: vi.advanceTimersByTime });
});
afterEach(() => {
  vi.useRealTimers();
  Reflect.deleteProperty(globalThis, "jest");
});

function Page({ said }: { said: Said }) {
  const toast = useToast();
  return (
    <main>
      <h1>Rules</h1>
      <button type="button" onClick={() => toast(said)}>
        delete
      </button>
      <input aria-label="search" />
      <input type="radio" aria-label="choice" />
    </main>
  );
}

const DELETED = { title: "Rule deleted", note: "The picker will ask again." };

async function shown(said: Said) {
  const user = userEvent.setup({ advanceTimers: vi.advanceTimersByTime });
  render(
    <Live>
      <Toasts words={{ undo: "Undo", undone: "Undone" }}>
        <Page said={said} />
      </Toasts>
    </Live>,
  );
  await user.tab();
  await user.keyboard("{Enter}");
  return user;
}

const notice = () => screen.queryByRole("region", { name: DELETED.title });
const undoButton = () => screen.getByRole("button", { name: "Undo" });
const pass = (ms: number) => act(() => vi.advanceTimersByTime(ms));

describe("a notice", () => {
  it("stays 4 seconds, and does not take the focus", async () => {
    await shown(DELETED);
    expect(screen.getByRole("button", { name: "delete" })).toHaveFocus();
    expect(screen.queryByRole("button", { name: "Undo" })).toBeNull();
    pass(3_900);
    expect(notice()).toBeInTheDocument();
    pass(200);
    expect(notice()).toBeNull();
  });

  it("stays 10 with something to undo", async () => {
    await shown({ ...DELETED, undo: () => {} });
    pass(9_900);
    expect(notice()).toBeInTheDocument();
    pass(200);
    expect(notice()).toBeNull();
  });

  it("is read out, with the key that undoes", async () => {
    await shown({ ...DELETED, undo: () => {} });
    expect(screen.getByRole("status")).toHaveTextContent(
      "Rule deleted. The picker will ask again. Undo: Ctrl Z",
    );
  });

  it("waits while it has the focus, and a moment more after", async () => {
    const user = await shown({ ...DELETED, undo: () => {} });
    pass(9_000);
    act(() => undoButton().focus());
    pass(60_000);
    expect(notice()).toBeInTheDocument();
    await user.tab({ shift: true });
    pass(1_400);
    expect(notice()).toBeInTheDocument();
    pass(200);
    expect(notice()).toBeNull();
  });

  it("waits while the pointer is over it", async () => {
    const user = await shown(DELETED);
    await user.hover(notice() as HTMLElement);
    pass(60_000);
    expect(notice()).toBeInTheDocument();
    await user.unhover(notice() as HTMLElement);
    pass(4_100);
    expect(notice()).toBeNull();
  });

  it("gives way to the next one, which starts its own time", async () => {
    const user = await shown(DELETED);
    pass(3_000);
    await user.keyboard("{Enter}");
    pass(3_000);
    expect(screen.getAllByRole("region")).toHaveLength(1);
  });
});

describe("undoing", () => {
  it("answers to Ctrl Z from anywhere on the page, once, and leaves the focus where it was", async () => {
    const undo = vi.fn();
    const user = await shown({ ...DELETED, undo });
    await user.keyboard("{Control>}z{/Control}");
    expect(undo).toHaveBeenCalledTimes(1);
    expect(notice()).toBeNull();
    expect(screen.getByRole("status")).toHaveTextContent("Undone");
    expect(screen.getByRole("button", { name: "delete" })).toHaveFocus();
    await user.keyboard("{Control>}z{/Control}");
    expect(undo).toHaveBeenCalledTimes(1);
  });

  it("leaves Ctrl Z to a text field, but not to a choice", async () => {
    const undo = vi.fn();
    const user = await shown({ ...DELETED, undo });
    screen.getByLabelText("search").focus();
    await user.keyboard("{Control>}z{/Control}");
    expect(undo).not.toHaveBeenCalled();
    screen.getByLabelText("choice").focus();
    await user.keyboard("{Control>}z{/Control}");
    expect(undo).toHaveBeenCalledTimes(1);
  });

  it.each([
    ["z"],
    ["{Meta>}z{/Meta}"],
    ["{Control>}{Shift>}z{/Shift}{/Control}"],
    ["{Control>}{Alt>}z{/Alt}{/Control}"],
  ])("does not answer to %s", async (keys) => {
    const undo = vi.fn();
    const user = await shown({ ...DELETED, undo });
    await user.keyboard(keys);
    expect(undo).not.toHaveBeenCalled();
  });

  it("answers to ⌘ Z on macOS, and not to Ctrl Z", async () => {
    vi.spyOn(system, "platform").mockReturnValue(macos);
    const undo = vi.fn();
    const user = await shown({ ...DELETED, undo });
    expect(undoButton()).toHaveTextContent("⌘ Z");
    await user.keyboard("{Control>}z{/Control}");
    expect(undo).not.toHaveBeenCalled();
    await user.keyboard("{Meta>}z{/Meta}");
    expect(undo).toHaveBeenCalledTimes(1);
  });

  it("takes the focus back to where it came from when its button goes", async () => {
    const undo = vi.fn();
    const user = await shown({ ...DELETED, undo });
    await user.tab();
    await user.tab();
    await user.tab();
    expect(undoButton()).toHaveFocus();
    await user.keyboard("{Enter}");
    expect(undo).toHaveBeenCalledTimes(1);
    expect(screen.getByLabelText("choice")).toHaveFocus();
  });

  it("takes it to the title when it came from nowhere", async () => {
    const user = await shown({ ...DELETED, undo: () => {} });
    act(() => (document.activeElement as HTMLElement).blur());
    await user.click(undoButton());
    expect(screen.getByRole("heading", { name: "Rules" })).toHaveFocus();
  });

  it("remembers the last place it came from, not the first", async () => {
    const user = await shown({ ...DELETED, undo: () => {} });
    act(() => undoButton().focus());
    act(() => screen.getByLabelText("search").focus());
    act(() => undoButton().focus());
    await user.keyboard("{Enter}");
    expect(screen.getByLabelText("search")).toHaveFocus();
  });

  it("has no Ctrl Z once the notice is gone", async () => {
    const undo = vi.fn();
    const user = await shown({ ...DELETED, undo });
    pass(10_100);
    await user.keyboard("{Control>}z{/Control}");
    expect(undo).not.toHaveBeenCalled();
  });
});
