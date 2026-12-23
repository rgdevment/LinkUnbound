import { fireEvent, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { type FormEvent, useState } from "react";
import { describe, expect, it, vi } from "vitest";
import { Button, Choice, Line, PageHead, Section, Switch, Tag } from "./parts";

describe("settings text", () => {
  it("draws a section title in the muted colour at the smallest size", () => {
    render(<Section title="Startup">body</Section>);
    const title = screen.getByRole("heading", { name: "Startup" });
    expect(title).toHaveClass("text-mut", "text-sm", "font-semibold");
  });

  it("draws a line note in the muted colour one step above the smallest size", () => {
    render(<Line title="Theme" note="Follows the system" />);
    const note = screen.getByText("Follows the system");
    expect(note).toHaveClass("text-mut", "text-sm");
    expect(note).not.toHaveClass("text-xs");
    expect(screen.getByText("Theme")).toHaveClass("text-md");
  });

  it("puts a refusal in the place of the note, and keeps the control mounted", () => {
    const line = (refusal?: { id: string; said: string }) => (
      <Line title="Theme" note="Follows the system" refusal={refusal}>
        <input aria-label="field" />
      </Line>
    );
    const { rerender } = render(line());
    const field = screen.getByRole("textbox");
    field.focus();
    rerender(line({ id: "why", said: "It does not work" }));
    expect(screen.getByRole("alert")).toHaveTextContent("It does not work");
    expect(screen.getByRole("alert")).toHaveAttribute("id", "why");
    // Drawn unseen, so the row keeps the height the control is centred in.
    expect(screen.getByText("Follows the system").parentElement).toHaveClass("invisible");
    expect(screen.getByText("Follows the system").parentElement).toHaveAttribute("aria-hidden");
    expect(screen.getByRole("textbox")).toBe(field);
    expect(field).toHaveFocus();
  });

  it("brings a refusal into sight once, without taking the focus", () => {
    const scrolled = vi.fn();
    const had = Element.prototype.scrollIntoView;
    Element.prototype.scrollIntoView = function (this: Element, how) {
      scrolled(this, how);
    };
    try {
      const line = (said?: string) => (
        <Line title="Theme" refusal={said ? { id: "why", said } : undefined}>
          <input aria-label="field" />
        </Line>
      );
      const { rerender } = render(line());
      screen.getByRole("textbox").focus();
      expect(scrolled).not.toHaveBeenCalled();
      rerender(line("It does not work"));
      rerender(line("It does not work"));
      expect(scrolled).toHaveBeenCalledTimes(1);
      const [row, how] = scrolled.mock.calls[0];
      expect(row).toContainElement(screen.getByRole("alert"));
      expect(row).toContainElement(screen.getByRole("textbox"));
      // No behaviour asked for, so nothing is animated.
      expect(how).toEqual({ block: "nearest" });
      expect(screen.getByRole("textbox")).toHaveFocus();
      // The same one again, after a new try, is brought back too.
      rerender(line());
      rerender(line("It does not work"));
      expect(scrolled).toHaveBeenCalledTimes(2);
    } finally {
      Element.prototype.scrollIntoView = had;
    }
  });

  it("gives an enabled choice chip hover classes and a disabled one none", () => {
    const options = [
      { id: "a", label: "lookSize" as const },
      { id: "b", label: "lookContrast" as const },
    ];
    const pick = () => {};
    const { rerender } = render(<Choice options={options} value="a" label="Pick" onPick={pick} />);
    const chosen = screen.getByText("Tamaño del texto");
    const other = screen.getByText("Contraste alto");
    expect(chosen.className).not.toContain("hover:");
    expect(other).toHaveClass("hover:text-ink", "cursor-pointer");
    rerender(<Choice options={options} value="a" label="Pick" disabled onPick={pick} />);
    for (const chip of [chosen, other]) {
      expect(chip.className).not.toContain("hover:");
      expect(chip.className).not.toContain("cursor-pointer");
    }
  });

  it("gives a switch enabled-only hover classes", () => {
    render(<Switch on={false} label="Startup" onChange={() => {}} />);
    const toggle = screen.getByRole("switch", { name: "Startup" });
    expect(toggle).toHaveClass("enabled:hover:ring-4", "enabled:hover:ring-brand/20");
  });

  it("flips aria-checked through onChange and rests on brand when on", () => {
    const onChange = vi.fn();
    const { rerender } = render(<Switch on={false} label="Startup" onChange={onChange} />);
    const toggle = screen.getByRole("switch", { name: "Startup" });
    expect(toggle).toHaveAttribute("aria-checked", "false");
    expect(toggle).toHaveClass("bg-edge");
    fireEvent.click(toggle);
    expect(onChange).toHaveBeenLastCalledWith(true);
    rerender(<Switch on label="Startup" onChange={onChange} />);
    expect(toggle).toHaveAttribute("aria-checked", "true");
    expect(toggle).toHaveClass("bg-brand");
    fireEvent.click(toggle);
    expect(onChange).toHaveBeenLastCalledWith(false);
  });

  it("draws the thumb muted when off and white when on", () => {
    const { rerender } = render(<Switch on={false} label="Startup" onChange={() => {}} />);
    const thumb = screen.getByRole("switch", { name: "Startup" }).querySelector("span");
    expect(thumb).toHaveClass("bg-mut");
    expect(thumb).not.toHaveClass("bg-white");
    rerender(<Switch on label="Startup" onChange={() => {}} />);
    expect(thumb).toHaveClass("bg-white");
    expect(thumb).not.toHaveClass("bg-mut");
  });

  it("does not call onChange on a disabled switch", () => {
    const onChange = vi.fn();
    render(<Switch on={false} disabled label="Startup" onChange={onChange} />);
    fireEvent.click(screen.getByRole("switch", { name: "Startup" }));
    expect(onChange).not.toHaveBeenCalled();
  });

  it("positions the choice fieldset so its hidden radios stay inside the scroller", () => {
    const options = [{ id: "a", label: "lookSize" as const }];
    render(<Choice options={options} value="a" label="Pick" onPick={() => {}} />);
    expect(screen.getByRole("group", { name: "Pick" })).toHaveClass("relative");
  });

  it("keeps hover on enabled, not-chosen options only", () => {
    const options = [
      { id: "a", label: "lookSize" as const },
      { id: "b", label: "lookContrast" as const },
    ];
    const onPick = vi.fn();
    render(<Choice options={options} value="a" label="Pick" onPick={onPick} />);
    const chosen = screen.getByText("Tamaño del texto");
    const other = screen.getByText("Contraste alto");
    expect(chosen).toHaveClass("bg-thumb", "font-semibold");
    expect(chosen.className).not.toContain("hover:");
    expect(other).toHaveClass("text-mut", "hover:text-ink");
    expect(chosen).toHaveClass("contrast:ring-1", "contrast:ring-edge");
    expect(other).not.toHaveClass("contrast:ring-1");
    expect(other).not.toHaveClass("contrast:ring-edge");
    fireEvent.click(other);
    expect(onPick).toHaveBeenCalledWith("b");
  });
});

const THREE = [
  { id: "a", label: "themeAuto" as const },
  { id: "b", label: "themeLight" as const },
  { id: "c", label: "themeDark" as const },
];

function Themes({ start, onPick }: { start: string; onPick: (next: string) => void }) {
  const [value, setValue] = useState(start);
  return (
    <>
      <button type="button">before</button>
      <Choice
        options={THREE}
        value={value}
        label="Theme"
        onPick={(next) => {
          setValue(next);
          onPick(next);
        }}
      />
      <button type="button">after</button>
    </>
  );
}

describe("a choice from the keyboard", () => {
  const chosen = () => (document.activeElement as HTMLInputElement).value;

  it("is one stop of Tab, on the option in force, in both directions", async () => {
    const user = userEvent.setup();
    render(<Themes start="b" onPick={() => {}} />);
    await user.tab();
    await user.tab();
    expect(chosen()).toBe("b");
    await user.tab();
    expect(screen.getByRole("button", { name: "after" })).toHaveFocus();
    await user.tab({ shift: true });
    expect(chosen()).toBe("b");
    await user.tab({ shift: true });
    expect(screen.getByRole("button", { name: "before" })).toHaveFocus();
  });

  it.each([
    ["{ArrowRight}", "b", "c"],
    ["{ArrowDown}", "b", "c"],
    ["{ArrowLeft}", "b", "a"],
    ["{ArrowUp}", "b", "a"],
    ["{ArrowRight}", "c", "a"],
    ["{ArrowLeft}", "a", "c"],
    ["{Home}", "c", "a"],
    ["{End}", "a", "c"],
  ])("%s from %s chooses %s and takes the focus there", async (key, from, to) => {
    const user = userEvent.setup();
    const onPick = vi.fn();
    render(<Themes start={from} onPick={onPick} />);
    await user.tab();
    await user.tab();
    await user.keyboard(key);
    expect(onPick.mock.calls).toEqual([[to]]);
    expect(chosen()).toBe(to);
    expect(document.activeElement).toBeChecked();
    await user.tab();
    expect(screen.getByRole("button", { name: "after" })).toHaveFocus();
  });

  it("does not choose again the end it is on, nor take a combination", async () => {
    const user = userEvent.setup();
    const onPick = vi.fn();
    render(<Themes start="a" onPick={onPick} />);
    await user.tab();
    await user.tab();
    await user.keyboard("{Home}");
    fireEvent.keyDown(document.activeElement as Element, { key: "End", ctrlKey: true });
    expect(onPick).not.toHaveBeenCalled();
    expect(chosen()).toBe("a");
  });
});

describe("Button", () => {
  it("is a type=button by default and plain", () => {
    render(<Button>Save</Button>);
    const button = screen.getByRole("button", { name: "Save" });
    expect(button).toHaveAttribute("type", "button");
    expect(button).toHaveClass("bg-card", "text-ink", "rounded-btn");
  });

  it("lets the caller ask for another type", () => {
    render(<Button type="submit">Send</Button>);
    expect(screen.getByRole("button", { name: "Send" })).toHaveAttribute("type", "submit");
  });

  it("draws the primary kind on the brand fill", () => {
    render(<Button kind="primary">Go</Button>);
    expect(screen.getByRole("button", { name: "Go" })).toHaveClass("bg-brand", "text-brand-ink");
  });

  it("draws the ghost kind as brand text on nothing", () => {
    render(<Button kind="ghost">Skip</Button>);
    const button = screen.getByRole("button", { name: "Skip" });
    expect(button).toHaveClass("bg-transparent", "text-brand");
    expect(button).not.toHaveClass("bg-brand");
  });

  it("turns the ghost kind to ink under the pointer, and lets a long label take two lines", () => {
    const { rerender } = render(<Button kind="ghost">Skip</Button>);
    const button = screen.getByRole("button", { name: "Skip" });
    expect(button).toHaveClass("enabled:hover:text-ink", "whitespace-nowrap", "shrink-0");
    rerender(
      <Button kind="ghost" wrap>
        Skip
      </Button>,
    );
    expect(button).not.toHaveClass("whitespace-nowrap");
    expect(button).not.toHaveClass("shrink-0");
  });

  it("takes the small size and extra classes", () => {
    render(
      <Button small className="extra">
        Tiny
      </Button>,
    );
    expect(screen.getByRole("button", { name: "Tiny" })).toHaveClass("text-sm", "extra");
  });

  it("forwards onClick and disabled", () => {
    const onClick = vi.fn();
    const { rerender } = render(<Button onClick={onClick}>Run</Button>);
    fireEvent.click(screen.getByRole("button", { name: "Run" }));
    expect(onClick).toHaveBeenCalledTimes(1);
    rerender(
      <Button disabled onClick={onClick}>
        Run
      </Button>,
    );
    const button = screen.getByRole("button", { name: "Run" });
    expect(button).toBeDisabled();
    fireEvent.click(button);
    expect(onClick).toHaveBeenCalledTimes(1);
  });
});

describe("a Button that waits", () => {
  it("does nothing, by key or by click, sends no form, and keeps the focus", async () => {
    const user = userEvent.setup({ pointerEventsCheck: 0 });
    const onClick = vi.fn();
    const onSubmit = vi.fn((event: FormEvent) => event.preventDefault());
    const form = (waits: boolean) => (
      <form onSubmit={onSubmit}>
        <Button type="submit" aria-disabled={waits} onClick={onClick}>
          Look again
        </Button>
      </form>
    );
    const { rerender } = render(form(false));
    const button = screen.getByRole("button");
    button.focus();
    await user.keyboard("{Enter}");
    expect(onClick).toHaveBeenCalledTimes(1);
    expect(onSubmit).toHaveBeenCalledTimes(1);
    rerender(form(true));
    await user.keyboard("{Enter} ");
    await user.click(button);
    expect(onClick).toHaveBeenCalledTimes(1);
    expect(onSubmit).toHaveBeenCalledTimes(1);
    expect(button).toHaveFocus();
    expect(button).toHaveClass("aria-disabled:opacity-40");
  });
});

describe("Tag", () => {
  it.each([
    [undefined, ["bg-fill-h", "text-ink2"]],
    ["plain", ["bg-fill-h", "text-ink2"]],
    ["good", ["bg-good-soft", "text-good"]],
    ["caution", ["bg-caution-soft", "text-caution"]],
  ] as const)("draws the %s tone", (tone, classes) => {
    render(<Tag tone={tone}>Label</Tag>);
    expect(screen.getByText("Label")).toHaveClass(...classes, "rounded-full");
  });
});

describe("the head of a page", () => {
  it("goes title, actions and note, with no way back unless there is one", () => {
    render(
      <PageHead title="Rules" note="The most exact wins">
        <Button>Add</Button>
      </PageHead>,
    );
    const title = screen.getByRole("heading", { level: 1, name: "Rules" });
    const add = screen.getByRole("button");
    expect(add).toHaveTextContent("Add");
    expect(title.compareDocumentPosition(add)).toBe(Node.DOCUMENT_POSITION_FOLLOWING);
    expect(screen.getByText("The most exact wins")).toHaveClass("text-mut");
  });

  /// With no width of its own the buttons squeezed it, and it broke in the middle of a word.
  it("keeps room for its title, so the actions go below instead of squeezing it", () => {
    render(
      <PageHead title="Browsers">
        <Button>Add</Button>
      </PageHead>,
    );
    const title = screen.getByRole("heading", { level: 1 });
    expect(title).toHaveClass("basis-40", "grow");
    expect(title.parentElement).toHaveClass("flex-wrap");
  });

  it("goes back from the arrow, the first stop of Tab, and never stops on the title", async () => {
    const user = userEvent.setup();
    const onBack = vi.fn();
    render(
      <PageHead title="Chrome" back={{ label: "Back to Browsers", onBack }}>
        <Button>Duplicate</Button>
      </PageHead>,
    );
    await user.tab();
    expect(screen.getByRole("button", { name: "Back to Browsers" })).toHaveFocus();
    await user.keyboard("{Enter}");
    expect(onBack).toHaveBeenCalledOnce();
    await user.tab();
    expect(screen.getByRole("button", { name: "Duplicate" })).toHaveFocus();
  });
});
