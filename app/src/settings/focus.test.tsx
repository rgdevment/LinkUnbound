import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useRef, useState } from "react";
import { describe, expect, it, vi } from "vitest";
import { useFocusBack, useTrap } from "./focus";
import KeepFocus from "./KeepFocus";

function Page({ drop }: { drop?: string }) {
  const [ids, setIds] = useState(["a", "b", "c"]);
  const remove = (id: string) => setIds((was) => was.filter((one) => one !== id));
  return (
    <main>
      <h1>Rules</h1>
      <button type="button" onClick={() => drop && remove(drop)}>
        drop
      </button>
      <KeepFocus>
        {ids.map((id) => (
          <div key={id} data-row={id}>
            <button type="button" data-part="edit">{`edit ${id}`}</button>
            <button type="button" data-part="delete" onClick={() => remove(id)}>
              {`delete ${id}`}
            </button>
          </div>
        ))}
      </KeepFocus>
    </main>
  );
}

const button = (name: string) => screen.getByRole("button", { name });

describe("a row that leaves with the focus", () => {
  it("hands it to the same button of the next row, then of the one above, then to the title", async () => {
    const user = userEvent.setup();
    render(<Page />);
    button("delete b").focus();
    await user.keyboard("{Enter}");
    expect(button("delete c")).toHaveFocus();
    await user.keyboard("{Enter}");
    expect(button("delete a")).toHaveFocus();
    await user.keyboard("{Enter}");
    expect(screen.getByRole("heading", { name: "Rules" })).toHaveFocus();
  });

  it("leaves the focus alone when it was somewhere else", async () => {
    const user = userEvent.setup();
    render(<Page drop="b" />);
    button("delete b").focus();
    await user.click(button("drop"));
    expect(screen.queryByRole("button", { name: "delete b" })).toBeNull();
    expect(button("drop")).toHaveFocus();
  });

  it("does not take a focus the person let go of", async () => {
    const user = userEvent.setup();
    const { rerender } = render(
      <KeepFocus>
        <div data-row="a">
          <button type="button">a</button>
        </div>
        <div data-row="b">
          <button type="button">b</button>
        </div>
      </KeepFocus>,
    );
    button("a").focus();
    await user.click(document.body);
    expect(document.body).toHaveFocus();
    rerender(
      <KeepFocus>
        <div data-row="b">
          <button type="button">b</button>
        </div>
      </KeepFocus>,
    );
    expect(document.body).toHaveFocus();
  });
});

function Over({ onEscape, onClose }: { onEscape: () => void; onClose: () => void }) {
  const box = useRef<HTMLDivElement>(null);
  useFocusBack();
  useTrap(box, onEscape);
  return (
    <div ref={box}>
      <button type="button">first</button>
      <button type="button" disabled>
        off
      </button>
      <button type="button" autoFocus onClick={onClose}>
        last
      </button>
    </div>
  );
}

function Opens({ stays = true, onEscape = () => {} }: { stays?: boolean; onEscape?: () => void }) {
  const [open, setOpen] = useState(false);
  const [gone, setGone] = useState(false);
  return (
    <main>
      <h1>Page</h1>
      {!gone && (
        <button type="button" onClick={() => setOpen(true)}>
          open
        </button>
      )}
      {open && (
        <Over
          onEscape={onEscape}
          onClose={() => {
            setOpen(false);
            setGone(!stays);
          }}
        />
      )}
    </main>
  );
}

describe("what opens over the page", () => {
  it("goes round with Tab both ways, past what is disabled", async () => {
    const user = userEvent.setup();
    render(<Opens />);
    await user.click(button("open"));
    button("last").focus();
    await user.tab();
    expect(button("first")).toHaveFocus();
    await user.tab({ shift: true });
    expect(button("last")).toHaveFocus();
  });

  it("brings back a focus that got out, and keeps it on a click beside the buttons", async () => {
    const user = userEvent.setup();
    render(<Opens />);
    await user.click(button("open"));
    button("first").focus();
    await user.click(document.body);
    expect(button("first")).toHaveFocus();
    button("open").focus();
    await user.tab();
    expect(button("first")).toHaveFocus();
  });

  it("leaves the page where it was when the focus ends on the title", async () => {
    const user = userEvent.setup();
    render(<Opens stays={false} />);
    await user.click(button("open"));
    const title = screen.getByRole("heading", { name: "Page" });
    const focused = vi.spyOn(title, "focus");
    await user.click(button("last"));
    expect(title).toHaveFocus();
    expect(focused).toHaveBeenCalledExactlyOnceWith({ preventScroll: true });
  });

  it("hears Escape wherever the focus is", async () => {
    const user = userEvent.setup();
    const onEscape = vi.fn();
    render(<Opens onEscape={onEscape} />);
    await user.click(button("open"));
    button("open").focus();
    await user.keyboard("{Escape}");
    expect(onEscape).toHaveBeenCalledTimes(1);
  });

  it("gives the focus back to what opened it, or to the title once that is gone", async () => {
    const user = userEvent.setup();
    const { unmount } = render(<Opens />);
    button("open").focus();
    await user.keyboard("{Enter}");
    button("last").focus();
    await user.keyboard("{Enter}");
    expect(button("open")).toHaveFocus();
    unmount();

    render(<Opens stays={false} />);
    button("open").focus();
    await user.keyboard("{Enter}");
    button("last").focus();
    await user.keyboard("{Enter}");
    expect(screen.getByRole("heading", { name: "Page" })).toHaveFocus();
  });
});
