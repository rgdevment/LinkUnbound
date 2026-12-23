import { act, createEvent, fireEvent, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useState } from "react";
import { describe, expect, it, vi } from "vitest";
import Live from "./Live";
import Sorting, { Grip, SortRow } from "./Sorting";

const NAMES: Record<string, string> = { c: "Chrome", f: "Firefox", e: "Edge" };
const WORDS = {
  up: "Up",
  down: "Down",
  moved: ({ name, at, count }: { name: string; at: number; count: number }) =>
    `${name}, ${at} of ${count}`,
};

type Answer = (ids: string[], draw: (ids: string[]) => void) => unknown;

function List({ answer, onMore }: { answer: Answer; onMore?: (id: string) => void }) {
  const [ids, setIds] = useState(["c", "f", "e"]);
  return (
    <Live>
      <Sorting
        label="Browsers"
        rows={ids.map((id) => ({ id, name: NAMES[id] }))}
        words={WORDS}
        onOrder={(next) => answer(next, setIds)}
      >
        {ids.map((id) => (
          <SortRow key={id} id={id}>
            <Grip
              label={`Sort ${NAMES[id]}`}
              more={[{ id: "default", label: "Make default" }]}
              onMore={onMore}
            />
            {NAMES[id]}
          </SortRow>
        ))}
      </Sorting>
    </Live>
  );
}

const atOnce: Answer = (ids, draw) => draw(ids);
const grip = (name: string) => screen.getByRole("button", { name: `Sort ${name}` });
const order = () => screen.getAllByRole("listitem").map((row) => row.textContent);
const said = () => screen.getByRole("status").textContent;

describe("the handle of a row", () => {
  it("moves it with the arrows, keeps the focus and says where it is", async () => {
    const user = userEvent.setup();
    render(<List answer={atOnce} />);
    grip("Chrome").focus();
    await user.keyboard("{ArrowDown}");
    expect(order()).toEqual(["Firefox", "Chrome", "Edge"]);
    expect(grip("Chrome")).toHaveFocus();
    expect(said()).toBe("Chrome, 2 of 3");
    await user.keyboard("{ArrowDown}");
    expect(order()).toEqual(["Firefox", "Edge", "Chrome"]);
    await user.keyboard("{ArrowUp}{ArrowUp}");
    expect(order()).toEqual(["Chrome", "Firefox", "Edge"]);
    expect(grip("Chrome")).toHaveFocus();
  });

  it("asks for nothing at the ends, but still says where it is", async () => {
    const user = userEvent.setup();
    const answer = vi.fn(atOnce);
    render(<List answer={answer} />);
    grip("Chrome").focus();
    await user.keyboard("{ArrowUp}");
    expect(answer).not.toHaveBeenCalled();
    expect(said()).toBe("Chrome, 1 of 3");
  });

  it("counts an arrow pressed again before the answer from the order already asked for", async () => {
    const user = userEvent.setup();
    const waiting: (() => void)[] = [];
    const asked: string[][] = [];
    const answer: Answer = (ids, draw) => {
      asked.push(ids);
      return new Promise<void>((done) => {
        waiting.push(() => {
          draw(ids);
          done();
        });
      });
    };
    render(<List answer={answer} />);
    grip("Chrome").focus();
    await user.keyboard("{ArrowDown}{ArrowDown}");
    expect(asked).toEqual([
      ["f", "c", "e"],
      ["f", "e", "c"],
    ]);
    for (const answered of waiting) await act(async () => answered());
    expect(order()).toEqual(["Firefox", "Edge", "Chrome"]);
    expect(grip("Chrome")).toHaveFocus();
  });

  it("starts again from what is drawn when the order was refused", async () => {
    const user = userEvent.setup();
    const asked: string[][] = [];
    render(
      <List
        answer={(ids) => {
          asked.push(ids);
          return Promise.reject(new Error("no"));
        }}
      />,
    );
    grip("Chrome").focus();
    await user.keyboard("{ArrowDown}");
    await act(async () => {});
    await user.keyboard("{ArrowDown}");
    expect(asked).toEqual([
      ["f", "c", "e"],
      ["f", "c", "e"],
    ]);
  });

  it("opens a menu with Enter that moves it too, and comes back to it", async () => {
    const user = userEvent.setup();
    render(<List answer={atOnce} />);
    grip("Chrome").focus();
    await user.keyboard("{Enter}");
    expect(screen.getByRole("menuitem", { name: "Up" })).toBeDisabled();
    expect(screen.getByRole("menuitem", { name: "Down" })).toHaveFocus();
    await user.keyboard("{Enter}");
    expect(order()).toEqual(["Firefox", "Chrome", "Edge"]);
    expect(grip("Chrome")).toHaveFocus();
    expect(said()).toBe("Chrome, 2 of 3");
  });

  it("offers what else the row can do", async () => {
    const user = userEvent.setup();
    const onMore = vi.fn();
    render(<List answer={atOnce} onMore={onMore} />);
    grip("Edge").focus();
    await user.keyboard("{Enter}{End}{Enter}");
    expect(onMore).toHaveBeenCalledExactlyOnceWith("default");
    expect(order()).toEqual(["Chrome", "Firefox", "Edge"]);
  });

  it("keeps the arrows for the menu while it is open", async () => {
    const user = userEvent.setup();
    const answer = vi.fn(atOnce);
    render(<List answer={answer} />);
    grip("Firefox").focus();
    await user.keyboard("{Enter}{ArrowDown}{ArrowUp}{Escape}");
    expect(answer).not.toHaveBeenCalled();
    expect(grip("Firefox")).toHaveFocus();
  });

  it("brings the row into view once it has moved", async () => {
    const user = userEvent.setup();
    const seen = vi.fn();
    Element.prototype.scrollIntoView = seen;
    render(<List answer={atOnce} />);
    grip("Chrome").focus();
    seen.mockClear();
    await user.keyboard("{ArrowDown}");
    expect(seen.mock.contexts).toEqual([grip("Chrome")]);
    Reflect.deleteProperty(Element.prototype, "scrollIntoView");
  });
});

describe("dragging a row", () => {
  const row = (name: string) => screen.getByText(name).closest("li") as HTMLElement;
  // Every box is 0 px in jsdom, so a pointer at 1 is on the lower half and one at -1 on the upper.
  const over = (name: string, clientY: number) => {
    const event = createEvent.dragOver(row(name));
    Object.defineProperty(event, "clientY", { value: clientY });
    fireEvent(row(name), event);
  };

  it("lands after the row under the pointer, or before it", () => {
    render(<List answer={atOnce} />);
    fireEvent.dragStart(row("Chrome"));
    over("Edge", 1);
    fireEvent.drop(row("Edge"));
    expect(order()).toEqual(["Firefox", "Edge", "Chrome"]);
    expect(said()).toBe("Chrome, 3 of 3");
    fireEvent.dragStart(row("Chrome"));
    over("Firefox", -1);
    fireEvent.drop(row("Firefox"));
    expect(order()).toEqual(["Chrome", "Firefox", "Edge"]);
  });

  it("changes nothing when it is let go anywhere else", () => {
    const answer = vi.fn(atOnce);
    render(<List answer={answer} />);
    fireEvent.dragStart(row("Chrome"));
    over("Edge", 1);
    fireEvent.dragEnd(row("Chrome"));
    fireEvent.drop(row("Edge"));
    expect(answer).not.toHaveBeenCalled();
  });
});
