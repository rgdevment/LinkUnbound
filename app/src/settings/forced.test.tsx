import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { StyleThumb } from "./LookPreview";
import {
  Choice,
  Input,
  Match,
  MenuRow,
  NavItem,
  Option,
  Pill,
  Progress,
  SortedRow,
  Switch,
} from "./parts";

const css = Object.values(
  import.meta.glob<string>("../index.css", { query: "?raw", import: "default", eager: true }),
)[0];

const rules = [...css.matchAll(/@media \(forced-colors: active\) \{\n([\s\S]*?)\n\}/g)]
  .map(([, body]) => body.replace(/\/\*[\s\S]*?\*\//g, ""))
  .flatMap((body) => [...body.matchAll(/([^{}]+)\{([^{}]*)\}/g)])
  .map(([, selector, said]) => ({ selector: selector.trim(), said }));

/// What a contrast theme of the system paints on this element, once each rule has had its say.
function worn(element: Element, property: string) {
  return rules
    .filter(({ selector }) => !selector.includes("::") && element.matches(selector))
    .flatMap(({ said }) => [...said.matchAll(new RegExp(`(?:^|\\s)${property}: ([^;]+);`, "g"))])
    .at(-1)?.[1];
}

const THEMES = [
  { id: "light", label: "themeLight" as const },
  { id: "dark", label: "themeDark" as const },
];

function Themes({ disabled }: { disabled?: boolean }) {
  return (
    <Choice options={THEMES} value="dark" label="Theme" disabled={disabled} onPick={() => {}} />
  );
}

const drawn = (name: string) => screen.getByRole("radio", { name }).nextElementSibling as Element;

describe("with a contrast theme of the system", () => {
  it("fills what is chosen, open or pressed with the system's highlight, and nothing else", () => {
    render(
      <>
        <NavItem on aria-current="page">
          open
        </NavItem>
        <NavItem on={false}>closed</NavItem>
        <Pill on>pressed</Pill>
        <Pill on={false}>loose</Pill>
        <Themes />
        <Option lit>lit</Option>
        <Option lit={false}>unlit</Option>
      </>,
    );
    const filled = [
      screen.getByRole("button", { name: "open" }),
      screen.getByRole("button", { name: "pressed" }),
      drawn("Oscuro"),
      screen.getByRole("option", { name: "lit" }),
    ];
    const plain = [
      screen.getByRole("button", { name: "closed" }),
      screen.getByRole("button", { name: "loose" }),
      drawn("Claro"),
      screen.getByRole("option", { name: "unlit" }),
    ];
    for (const one of filled) {
      expect(worn(one, "background")).toBe("Highlight");
      expect(worn(one, "color")).toBe("HighlightText");
      expect(worn(one, "forced-color-adjust")).toBe("none");
    }
    for (const one of plain) expect(worn(one, "background")).toBeUndefined();
  });

  it("frames the option in use, lit or not", () => {
    render(
      <>
        <Option lit={false} chosen>
          used
        </Option>
        <Option lit>lit</Option>
      </>,
    );
    expect(worn(screen.getByRole("option", { name: "used" }), "outline")).toBe("1px solid");
    expect(worn(screen.getByRole("option", { name: "lit" }), "outline")).toBeUndefined();
  });

  it("keeps what a search found readable on the lit option", () => {
    render(
      <Option lit>
        <Match>sl</Match>
      </Option>,
    );
    expect(worn(screen.getByText("sl"), "background")).toBe("HighlightText");
    expect(worn(screen.getByText("sl"), "color")).toBe("Highlight");
  });

  it("frames the row of a menu that has the focus, by the mouse as well", () => {
    render(
      <>
        <MenuRow>edit</MenuRow>
        <MenuRow chosen>sort</MenuRow>
      </>,
    );
    for (const row of [screen.getByRole("menuitem"), screen.getByRole("menuitemradio")]) {
      expect(worn(row, "outline")).toBeUndefined();
      row.focus();
      expect(worn(row, "outline")).toBe("2px solid Highlight");
    }
  });

  it.each([
    [true, false, "Highlight", "HighlightText"],
    [false, false, "ButtonFace", "ButtonText"],
    [true, true, "GrayText", "Canvas"],
    [false, true, "ButtonFace", "GrayText"],
  ])(
    "draws the track and the thumb of a switch: on %s, disabled %s",
    (on, disabled, track, thumb) => {
      render(<Switch on={on} disabled={disabled} label="Show" onChange={() => {}} />);
      const button = screen.getByRole("switch");
      expect(worn(button, "background")).toBe(track);
      expect(worn(button, "border-color") ?? worn(button, "border")).toBeDefined();
      expect(worn(button.firstElementChild as Element, "background")).toBe(thumb);
    },
  );

  it("greys the chosen one of a group turned off", () => {
    render(<Themes disabled />);
    expect(worn(drawn("Oscuro"), "background")).toBe("GrayText");
  });

  it("draws how far a download is", () => {
    render(<Progress far={40} label="Download" />);
    const bar = screen.getByRole("progressbar");
    expect(worn(bar, "outline")).toBe("1px solid ButtonText");
    expect(worn(bar.firstElementChild as Element, "background")).toBe("Highlight");
  });

  it("leaves the drawing of each style its own colours, chosen or not", () => {
    const { container } = render(<StyleThumb style="classic" />);
    expect(worn(container.firstElementChild as Element, "forced-color-adjust")).toBe("none");
  });

  it("draws where a row that is carried would land", () => {
    render(
      <ul>
        <SortedRow lands="before">over</SortedRow>
        <SortedRow lands="after">under</SortedRow>
        <SortedRow>still</SortedRow>
      </ul>,
    );
    const lands = screen.getAllByRole("listitem").map((row) => row.getAttribute("data-lands"));
    expect(lands).toEqual(["before", "after", null]);
    for (const side of ["before", "after"]) {
      expect(rules.map(({ selector }) => selector)).toContain(`[data-lands="${side}"]::after`);
    }
  });

  it("leaves alone what marks no state", () => {
    render(<Input aria-label="Name" />);
    expect(rules.filter(({ selector }) => /^(button|input|\*)/.test(selector))).toEqual([]);
    expect(worn(screen.getByRole("textbox"), "background")).toBeUndefined();
  });

  it("paints with the system's colours only", () => {
    const paints = rules.flatMap(({ said }) => [
      ...said.matchAll(/(?:^|\s)(?:background|color|border-color|outline-color): ([^;]+);/g),
    ]);
    const system = /^(Highlight|HighlightText|ButtonText|ButtonFace|GrayText|Canvas|inherit)$/;
    expect(paints.length).toBeGreaterThan(0);
    for (const [, colour] of paints) expect(colour).toMatch(system);
  });
});
