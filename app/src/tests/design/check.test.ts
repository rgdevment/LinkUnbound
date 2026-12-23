// @vitest-environment node
import { describe, expect, it } from "vitest";
import { checkParts, checkSheet, checkView, told } from "./check";
import { type Exception, STANDARD } from "./standard";

const css = Object.values(
  import.meta.glob<string>("../../index.css", { query: "?raw", import: "default", eager: true }),
)[0];
const parts = Object.values(
  import.meta.glob<string>("../../settings/parts.tsx", {
    query: "?raw",
    import: "default",
    eager: true,
  }),
)[0];

const common = [...new Set(STANDARD.map((row) => row.at.split(" ")[0]))];
const file = (text: string, exceptions: Exception[] = []) =>
  told(checkView({ file: "View.tsx", css, text }, exceptions));
const view = (jsx: string, exceptions: Exception[] = [], before = "") =>
  file(
    `import { ${common.join(", ")} } from "./settings/parts"; ${before}export const View = () => (\n${jsx}\n);`,
    exceptions,
  );

const partsWith = (from: string, to: string) => {
  expect(parts.split(from)).toHaveLength(2);
  return told(checkParts({ file: "parts.tsx", css, text: parts.replace(from, to) }));
};

const lineOf = (piece: string) => parts.slice(0, parts.indexOf(piece)).split("\n").length;

describe("a common component that leaves the table", () => {
  const title = "text-sm font-semibold text-mut";
  it.each([
    ["size", "text-lg font-semibold text-mut", "is text-lg (15px), the standard is text-sm (12px)"],
    ["weight", "text-sm font-bold text-mut", "is font-bold, the standard is font-semibold"],
    ["colour", "text-sm font-semibold text-ink", "is text-ink, the standard is text-mut"],
    [
      "font",
      "text-sm font-semibold text-mut font-mono",
      "is font-mono, the standard is no font at all",
    ],
    ["absence", "font-semibold text-mut", "has no size, the standard is text-sm (12px)"],
  ])("is told by its %s", (_, classes, said) => {
    expect(partsWith(title, classes)).toEqual([`parts.tsx:${lineOf("<h2")} section title ${said}`]);
  });

  it("is read in every branch of a condition", () => {
    const said = partsWith('"px-[9px] py-1 text-sm"', '"px-[9px] py-1 text-xs"');
    expect(said).toHaveLength(1);
    expect(said[0]).toContain("small button is text-xs (11px), the standard is text-sm (12px)");
  });

  it("is read in every kind of a list", () => {
    const said = partsWith('note: "text-sm text-mut"', 'note: "text-md text-mut"');
    expect(said).toHaveLength(1);
    expect(said[0]).toContain("note is text-md (13px), the standard is text-sm (12px)");
  });

  it("is read in a branch that has no look at all", () => {
    const said = partsWith('small ? "px-[9px] py-1 text-sm"', 'small ? ""');
    expect(said.join()).toContain("small button has no size, the standard is text-sm (12px)");
    expect(
      partsWith(
        ` className="flex-1 ${title}"`,
        ` className={aside ? "${title}" : "flex-1"}`,
      ).join(),
    ).toContain("section title has no size, the standard is text-sm (12px)");
  });

  it("is told by the radius of a card and by a loose colour on hover", () => {
    expect(
      partsWith(
        "`rounded-card border border-hair bg-card contrast",
        "`rounded-btn border border-hair bg-card contrast",
      )[0],
    ).toContain("card is rounded-btn (5px), the standard is rounded-card (8px)");
    expect(partsWith("text-ink enabled:hover:bg-fill-h", "text-ink hover:bg-black/5")[0]).toContain(
      "is hover:bg-black/5, the standard is a colour token",
    );
  });

  it("keeps one size, weight and font in every state and theme", () => {
    const said = (extra: string) => partsWith(title, `${title} ${extra}`).join();
    expect(said("dark:text-lg")).toContain("Section h2 is dark:text-lg (15px), the standard is");
    expect(said("sm:font-bold")).toContain("Section h2 is sm:font-bold, the standard is one");
    expect(said("dark:text-ink")).toContain("Section h2 is dark:text-ink, the standard is one");
  });

  it("is told by the kinds of text it draws", () => {
    const said = partsWith('<Text kind="title">', '<Text kind="headline">');
    expect(said).toEqual([
      `parts.tsx:${lineOf('<Text kind="title">')} <Line> draws headline, note, problem, the standard is title, note, problem`,
    ]);
  });

  it("needs a row of its own for a new element, and a row needs its element", () => {
    expect(partsWith("{title}</h2>", '{title}<b className="text-xs">!</b></h2>')[0]).toContain(
      "Section b is text-xs (11px), the standard is no size at all",
    );
    expect(partsWith(` className="flex-1 ${title}"`, "")).toContain(
      "parts.tsx:1 section title is drawn nowhere, the standard has it at Section h2",
    );
  });
});

describe("a view that draws its own look", () => {
  it("passes when it only names roles and places them", () => {
    expect(
      view(`<Card>
        <Text kind="headline">{t("a")}</Text>
        <Text as="li" kind="note" className={\`mt-1 \${open ? "flex" : ""}\`}>{t("b")}</Text>
        <div className="border-t border-hair px-4 text-left">
          <Button small className="mt-2" onClick={go}>{t("c")}</Button>
          <span aria-hidden="true" className="size-2 rounded-full bg-good-soft" />
        </div>
      </Card>`),
    ).toEqual([]);
  });

  it("is told where a title by hand has another size", () => {
    expect(view('<h2 className="text-lg font-semibold text-mut">{t("a")}</h2>')).toEqual([
      "View.tsx:2 <h2> is written by hand, the standard is <Section>",
      "View.tsx:2 section title is text-lg (15px), the standard is text-sm (12px)",
    ]);
  });

  it.each([
    ["size", "text-md", "note is text-md (13px), the standard is text-sm (12px)"],
    ["size in pixels", "text-[14px]", "note is text-[14px] (14px), the standard is text-sm (12px)"],
    ["colour", "text-ink", "note is text-ink, the standard is text-mut"],
    ["weight", "font-bold", "note is font-bold, the standard is no weight of its own"],
    ["font", "font-mono", "note is font-mono, the standard is no font of its own"],
    ["capitals", "uppercase", "note is uppercase, the standard is no effect of its own"],
    ["dark theme", "dark:text-white", "note is dark:text-white, the standard is text-mut"],
  ])("is told when a role is given another %s", (_, classes, said) => {
    expect(view(`<Text kind="note" className="${classes}">{t("a")}</Text>`)).toEqual([
      `View.tsx:2 ${said}`,
    ]);
  });

  it("cannot pass a title off as another role by its classes", () => {
    const said = view('<p className="text-md text-mut">{t("a")}</p>');
    expect(said).toHaveLength(3);
    expect(said[1]).toContain("<p> is text-md (13px), the standard is <Text>: ");
    expect(said[1]).toContain("text-sm (12px) for text, note");
  });

  it("allows one headline", () => {
    const two = '<><Text kind="headline">{a}</Text><Text kind="headline">{b}</Text></>';
    expect(view(two)).toEqual(["View.tsx:2 a second headline, the standard is one in each view"]);
    const one = '<Text kind="headline">{a}</Text>';
    expect(view(`<>{open ? ${one} : <div>${one}</div>}</>`)).toEqual([]);
    expect(view(`<>{open && ${one}}{!open && ${one}}</>`)).toEqual([]);
    expect(view(`<>{open && ${one}}{busy && ${one}}</>`)).toHaveLength(1);
    expect(view(`<Text kind="headline">${one}</Text>`)).toHaveLength(1);
    const returns = (last: string) =>
      view("<View />", [], `const One = () => { if (open) { return ${one}; } return ${last}; }; `);
    expect(returns(one)).toEqual([]);
    expect(returns(`<>${one}${one}</>`)).toHaveLength(1);
  });

  it.each([
    ['<button type="button">{t("a")}</button>', "<button>", "Button"],
    ['<div role="button">{t("a")}</div>', "<div>", "Button"],
    ['<input type="checkbox" />', "<input>", "Switch"],
    ['<input type="radio" />', "<input>", "Choice"],
    ["<select />", "<select>", "Select"],
    ['<input type="url" />', "<input>", "Input"],
    ['<div role="option" />', "<div>", "Option"],
    ['<input type="text" />', "<input>", "Input"],
    ["<textarea />", "<textarea>", "Input"],
    ['<div role="tab" />', "<div>", "NavItem"],
    ['<div role="menuitem" />', "<div>", "Option"],
    ['<div role={open ? undefined : "button"} />', "<div>", "Button"],
    ['<input type={open ? "text" : "checkbox"} />', "<input>", "Switch"],
  ])("is told of a control by hand: %s", (jsx, tag, instead) => {
    expect(view(jsx)).toEqual([
      `View.tsx:2 ${tag} is written by hand, the standard is <${instead}>`,
    ]);
  });

  it.each([
    ["strong", "Strong"],
    ["b", "Strong"],
    ["small", "Text"],
    ["code", "Text"],
    ["kbd", "Kbd"],
    ["a", "Button"],
  ])("is told of <%s>, which brings a look of its own into a text", (tag, instead) => {
    expect(view(`<Text kind="note"><${tag}>{t("a")}</${tag}></Text>`)).toEqual([
      `View.tsx:2 <${tag}> is written by hand, the standard is <${instead}>`,
    ]);
  });

  it("is told of a common component that does not come from parts", () => {
    const from = (where: string) =>
      file(`import { Card } from "${where}";\nexport const View = () => <Card />;`);
    const said = "<Card> is another one, the standard is the one of settings/parts.tsx";
    expect(from("./settings/parts")).toEqual([]);
    expect(from("./settings/browsers/parts")).toEqual([`View.tsx:2 ${said}`]);
    expect(from("./cards")).toEqual([`View.tsx:2 ${said}`]);
    expect(file("const Card = () => <div />;\nexport const View = () => <Card />;")).toEqual([
      `View.tsx:2 ${said}`,
    ]);
  });

  it("is told of a card by hand", () => {
    expect(view('<div className="rounded-card border border-hair bg-card" />')).toEqual([
      "View.tsx:2 <div> draws its own box with rounded-card (8px) border border-hair bg-card, the standard is <Card> with rounded-card (8px) bg-card border border-hair",
    ]);
  });

  it("is told of a box drawn only in a state, a theme or with a ring", () => {
    expect(view('<Button className="hover:bg-good-soft">{a}</Button>')).toEqual([
      "View.tsx:2 <Button> draws its own box with hover:bg-good-soft, the standard is what <Button> draws",
    ]);
    expect(view('<div className="dark:bg-card" />')).toHaveLength(1);
    expect(view('<div className="ring-1 ring-edge" />')).toHaveLength(1);
    expect(view('<div className="ring-2" />')).toHaveLength(1);
    expect(view('<div className="border-x border-y border-hair" />')).toHaveLength(1);
    const either = '<div className={wide ? "border-x border-hair" : "border-y border-hair"} />';
    expect(view(either)).toEqual([]);
    expect(view('<div className="border-hair not-first:border-t" />')).toEqual([]);
  });

  it("is told of text with no role, wherever it stands", () => {
    const said = "holds text with no role";
    expect(view('<div>{t("a")}</div>')[0]).toContain(`<div> ${said}`);
    expect(view('<Card>{open ? t("a") : null}</Card>')[0]).toContain(`<Card> ${said}`);
    expect(view('<Card><>{t("a")}</></Card>')[0]).toContain(`<> ${said}`);
    expect(view("<p><b /></p>")[0]).toContain(`<p> ${said}`);
    expect(view('<Text kind="note"><span>{t("a")}</span></Text>')).toEqual([]);
    expect(view('<Text kind="note">{open && <Card title={<p>a</p>} />}</Text>')[0]).toContain(
      `<p> ${said}`,
    );
  });

  it("is told of a text that grows by another way", () => {
    for (const classes of ["scale-125", "[zoom:1.2]"]) {
      expect(view(`<Text kind="note" className="${classes}">{t("a")}</Text>`)).toEqual([
        `View.tsx:2 note is ${classes}, the standard is no effect of its own`,
      ]);
    }
  });

  it.each([
    ["{name ?? <Glyph />}"],
    ["{name || <Glyph />}"],
    ['{[<Glyph key="a" />, name]}'],
    ["{all.map((one) => (one.icon ? <Glyph /> : one.name))}"],
    ["{all.map((one) => { if (one.icon) return <Glyph />; return one.name; })}"],
  ])("is told of the words in %s", (child) => {
    expect(view(`<div>${child}</div>`)).toEqual([
      'View.tsx:2 <div> holds text with no role, the standard is <Text kind="…">',
    ]);
  });

  it.each([
    ["{props.children}"],
    ["{all.map(renderRow)}"],
    ["{renderRow(one)}"],
    ["{all.map((one) => <Glyph key={one} />)}"],
    ["{TABS.map((tab) => tab.icon)}"],
    ['<ul><li><Text kind="note">{t("a")}</Text></li></ul>'],
    ['<table><tbody><tr><td><Text kind="note">{t("a")}</Text></td></tr></tbody></table>'],
    ['<span className="sr-only">{t("a")}</span>'],
  ])("holds no words of its own in %s", (child) => {
    const before =
      "const renderRow = (one) => { return <Glyph name={one} />; }; const TABS = [{ icon: <Glyph /> }]; ";
    expect(view(`<div>${child}</div>`, [], before)).toEqual([]);
  });

  it("knows a prop that holds elements", () => {
    const said = (type: string) =>
      file(`const View = ({ icon }: { icon${type} }) => <div>{icon}</div>;`);
    expect(said("?: ReactNode | null")).toEqual([]);
    expect(said(": JSX.Element")).toEqual([]);
    expect(said(": string")).toHaveLength(1);
    const looked = "const View = ({ icon }: { icon: ReactNode }) => <div>{NAMES[icon]}</div>;";
    expect(file(looked)).toHaveLength(1);
  });

  it.each([
    ["bg-black/[0.02]", "a colour token"],
    ["bg-[#fff]", "a colour token"],
    ["bg-fill/50", "a colour token"],
    ["rounded-[5px]", "one of rounded-win (8px)"],
    ["rounded-md", "one of rounded-win (8px)"],
    ["hover:bg-neutral-200", "a colour token"],
    ["bg-accent", "bg-brand"],
    ["ring-blue-500", "a colour token"],
    ["[color:red]", "a colour token"],
    ["shadow-[0_1px_2px_red]", "no shadow of its own"],
  ])("is told of a loose value even on a drawing: %s", (classes, should) => {
    const said = view(`<i aria-hidden="true" className="${classes}" />`);
    expect(said.some((it) => it.includes(`the standard is ${should}`))).toBe(true);
  });

  it("is told of loose values in style and in a drawing's colours", () => {
    expect(view('<div style={{ width: 4, fontSize: 15, color: "red" }} />')).toEqual([
      "View.tsx:2 style sets fontSize: 15, the standard is a class from the tokens",
      'View.tsx:2 style sets color: "red", the standard is a class from the tokens',
    ]);
    expect(view("<div style={worn} />")[0]).toContain("style cannot be read");
    expect(view("<div style={{ ...worn }} />")[0]).toContain("style sets ...worn");
    expect(view('<path fill="#fff" stroke="currentColor" />')).toEqual([
      "View.tsx:2 fill is set on <path>, the standard is currentColor",
    ]);
  });

  it("is told of the classes our own sheet dresses", () => {
    expect(view('<div className="look-head" />')[0]).toContain("wears .look-head of index.css");
  });

  it("reads both sides of a condition, lists and constants", () => {
    const said = (classes: string, before = "") =>
      view(`<Text kind="note" className={${classes}}>{t("a")}</Text>`, [], before).join();
    expect(said('open ? "mt-1" : "text-lg"')).toContain("note is text-lg (15px)");
    expect(said('open && "text-lg"')).toContain("note is text-lg (15px)");
    // biome-ignore lint/suspicious/noTemplateCurlyInString: it is the source under test
    expect(said('`mt-1 text-${open ? "sm" : "lg"}`')).toContain("note is text-lg (15px)");
    expect(said("BIG", 'const BIG = "text-lg";\n')).toContain("note is text-lg (15px)");
    expect(said("BY[kind]", 'const BY = { a: "", b: "text-lg" } as const;\n')).toContain(
      "note is text-lg (15px)",
    );
  });

  it("does not take a parameter for a constant of the same name", () => {
    const text = 'const look = "mt-1"; const View = ({ look }) => <div className={look} />;';
    expect(file(text)).toEqual(["View.tsx:1 <div> cannot be read: look"]);
  });

  it("does not let through what it cannot read", () => {
    expect(view("<div className={worn} />")).toEqual(["View.tsx:2 <div> cannot be read: worn"]);
    expect(view("<div className={cx(a)} />")).toEqual(["View.tsx:2 <div> cannot be read: cx(a)"]);
    expect(view("<Text kind={worn}>{a}</Text>")).toEqual([
      "View.tsx:2 <Text> cannot be read: worn",
    ]);
    expect(view("<div {...worn} />")[0]).toContain("takes props that cannot be read");
  });

  it("lets a state dim what it draws, and nothing else", () => {
    expect(view('<div className={gone ? "opacity-50" : ""} />')).toEqual([]);
    expect(view('<div className="opacity-50" />')).toHaveLength(1);
  });

  it("knows a piece drawn apart from a word", () => {
    const before = "const icon = <Glyph />;\nconst word = a.b;\n";
    expect(view("<div>{icon}</div>", [], before)).toEqual([]);
    expect(view("<div>{word}</div>", [], before)[0]).toContain("holds text with no role");
  });

  it("counts lines past accents and marks", () => {
    const said = view('<Card>\n{/* «así» — ✓ 🐻 */}\n<p className="text-lg" />\n</Card>');
    expect(said[0]).toMatch(/^View\.tsx:4 /);
  });
});

describe("the sheet", () => {
  const said = (rule: string) => told(checkSheet(`${css}\n${rule}`));

  it.each([
    ["font-size: 15px", "a size of the scale"],
    ["font-weight: 640", "400, 500 or 600"],
    ["font-family: Arial", "var(--font)"],
    ["border-radius: 11px", "a radius"],
    ["color: #c0362f", "a colour token"],
    ["color: var(--muted)", "a colour token"],
    ["border: 1px solid rgb(0 0 0 / 0.1)", "a colour token"],
  ])("is told of %s", (sets, should) => {
    expect(said(`.new {\n  ${sets};\n}`)).toEqual([
      expect.stringContaining(`.new sets ${sets}, the standard is ${should}`),
    ]);
  });

  it("passes on tokens, and leaves the picker's miniature alone", () => {
    expect(said(".new { font-size: var(--text-sm); color: var(--mut); padding: 3px; }")).toEqual(
      [],
    );
    expect(said(".look-new { font-size: 15px; }")).toEqual([]);
  });
});

describe("an exception", () => {
  const one = (over: Partial<Exception>): Exception => ({
    file: "View.tsx",
    tag: "size-4",
    allows: ["text-lg"],
    why: "a mark",
    ...over,
  });
  const mark = '<i aria-hidden="true" className="size-4 text-lg" />';
  const said = (exceptions: Exception[], jsx = mark) =>
    view(jsx, exceptions).filter((it) => !it.includes("no role"));

  it("lets through only what it names", () => {
    expect(said([one({})])).toEqual([]);
    expect(said([one({})], mark.replace("text-lg", "text-xl")).join()).toContain("text-xl (20px)");
    expect(said([one({ file: "Other.tsx" })])).toHaveLength(1);
  });

  it("fails once it is not needed, or when it fits more than one element", () => {
    expect(said([one({ allows: ["text-lg", "font-bold"] })])).toEqual([
      "View.tsx:1 exception «size-4» is no longer needed for font-bold: take it out",
    ]);
    expect(said([one({ tag: "size-9" })])).toContain(
      "View.tsx:1 exception «size-9» matches 0 elements, it must match one",
    );
    expect(said([one({})], `<>${mark}${mark}</>`)).toContain(
      "View.tsx:1 exception «size-4» matches 2 elements, it must match one",
    );
  });
});
