import { parseSync } from "vite";
import {
  APART_STYLES,
  EXCEPTIONS,
  type Exception,
  INSIDE,
  type Look,
  PLACES,
  RETIRED,
  type Row,
  STANDARD,
} from "./standard";

type Node = { type: string; start: number; end: number } & Record<string, unknown>;
type Element = {
  node: Node;
  name: string;
  component: string;
  above: Element | null;
  /// Every node from the file down to this one.
  path: Node[];
};
type Prop = keyof Look;
type Styled = {
  prop: Prop | "effect" | "paint";
  name: string;
  /// With what goes before it, as dark:text-ink.
  full: string;
  plain: boolean;
  value: string;
};
type Variant = { text: string; when: string[] };
type Source = { file: string; text: string; css: string };

export type Violation = { file: string; line: number; key: string; said: string; at: number };

const COMMON = new Set(STANDARD.map((row) => row.at.split(" ")[0]));
/// The common components that set the size of the words inside them.
const HOLDS_TEXT = new Set(
  STANDARD.filter((row) => row.look.size && row.at !== "Section h2").map(
    (row) => row.at.split(" ")[0],
  ),
).add("Match");
const TEXT_TAGS = new Set(
  "p small strong b em i u code kbd pre blockquote legend caption a".split(" "),
);
const HEADING = /^h[1-6]$/;
const BY_TAG: Record<string, string> = {
  button: "Button",
  select: "Select",
  textarea: "Input",
  a: "Button",
  b: "Strong",
  strong: "Strong",
  small: "Text",
  code: "Text",
  kbd: "Kbd",
  mark: "Match",
};
const BY_TYPE: Record<string, string> = {
  button: "Button",
  submit: "Button",
  reset: "Button",
  checkbox: "Switch",
  radio: "Choice",
};
const BY_ROLE: Record<string, string> = {
  button: "Button",
  switch: "Switch",
  checkbox: "Switch",
  radio: "Choice",
  heading: "Section",
  tab: "NavItem",
  option: "Option",
  menuitem: "Option",
  dialog: "Dialog",
  progressbar: "Progress",
};
const LOOSE_STYLE =
  /^(--.*|color|font.*|background.*|border.*|outline.*|boxShadow|textShadow|fill|stroke|opacity|filter|letterSpacing|zoom|scale|text(Transform|Decoration).*|accentColor|caretColor)$/;

const isNode = (it: unknown): it is Node =>
  typeof it === "object" && it !== null && typeof (it as Node).type === "string";

function childrenOf(node: Node): Node[] {
  return Object.values(node).flatMap((it) =>
    Array.isArray(it) ? it.filter(isNode) : isNode(it) ? [it] : [],
  );
}

function bare(node: Node): Node {
  const wraps = /^(TS(As|Satisfies|NonNull)Expression|ParenthesizedExpression|ChainExpression)$/;
  return wraps.test(node.type) ? bare(node.expression as Node) : node;
}

function parse(file: string, text: string): Node {
  const { program, errors } = parseSync(file, text);
  if (errors.length > 0) throw new Error(`${file} does not parse: ${errors[0].message}`);
  return program as unknown as Node;
}

/// The names a pattern gives, as { a, b: [c] } gives a and c.
function namesIn(pattern: Node | null): string[] {
  if (!pattern) return [];
  if (pattern.type === "Identifier") return [pattern.name as string];
  const held = pattern.properties ?? pattern.elements;
  if (held) return (held as (Node | null)[]).flatMap(namesIn);
  return namesIn((pattern.value ?? pattern.left ?? pattern.argument ?? null) as Node | null);
}

const isFunction = (node: Node) => /Function/.test(node.type);

/// A name given again inside a function is no longer the constant of the file.
function givenAgain(program: Node): Set<string> {
  const found = new Set<string>();
  const walk = (node: Node, inside: boolean) => {
    const names = isFunction(node) ? (node.params as Node[]).flatMap(namesIn) : [];
    if (inside && node.type === "VariableDeclarator") names.push(...namesIn(node.id as Node));
    for (const name of names) found.add(name);
    for (const it of childrenOf(node)) walk(it, inside || isFunction(node));
  };
  walk(program, false);
  return found;
}

function constants(program: Node): Map<string, Node> {
  const found = new Map<string, Node>();
  for (const said of program.body as Node[]) {
    const node = said.type === "ExportNamedDeclaration" ? (said.declaration as Node | null) : said;
    if (node?.type !== "VariableDeclaration" || node.kind !== "const") continue;
    for (const one of node.declarations as Node[]) {
      if (one.init) found.set((one.id as Node).name as string, bare(one.init as Node));
    }
  }
  for (const name of givenAgain(program)) found.delete(name);
  return found;
}

/// The names this file takes from settings/parts.tsx.
function fromParts(program: Node, file: string): Set<string> {
  const said = (program.body as Node[]).filter(
    (it) =>
      it.type === "ImportDeclaration" &&
      new URL(String((it.source as Node).value), `file:///${file}`).pathname === "/settings/parts",
  );
  return new Set(
    said
      .flatMap((it) => it.specifiers as Node[])
      .filter((it) => (it.imported as Node | undefined)?.name === (it.local as Node).name)
      .map((it) => (it.local as Node).name as string),
  );
}

/// A fragment opens too, with neither name nor attributes.
const openingOf = (node: Node) => (node.openingElement ?? node.openingFragment) as Node;

const attributesOf = (element: Element) =>
  (openingOf(element.node).attributes as Node[] | undefined) ?? [];

function elements(program: Node): Element[] {
  const found: Element[] = [];
  const walk = (node: Node, component: string, above: Element | null, up: Node[]) => {
    const path = [...up, node];
    let inside = component;
    let holder = above;
    const id = node.id as Node | null | undefined;
    const names = node.type === "FunctionDeclaration" || node.type === "VariableDeclarator";
    if (names && /^[A-Z]/.test(String(id?.name ?? ""))) inside = String(id?.name);
    if (node.type === "JSXElement" || node.type === "JSXFragment") {
      const opening = openingOf(node);
      const name = opening.name as Node | undefined;
      const said = String(name ? (name.name ?? name.type) : "");
      holder = { node, name: said, component, above, path };
      found.push(holder);
      // What an attribute holds is not inside the element: a title, a handler, a drawing.
      for (const it of childrenOf(opening)) walk(it, inside, null, path);
      for (const it of node.children as Node[]) walk(it, inside, holder, path);
      return;
    }
    for (const it of childrenOf(node)) walk(it, inside, holder, path);
  };
  walk(program, "", null, []);
  return found;
}

function attribute(element: Element, name: string): Node | undefined {
  return attributesOf(element).find(
    (it) => it.type === "JSXAttribute" && (it.name as Node).name === name,
  );
}

function valueIn(found: Node | undefined): Node | null {
  if (!found?.value) return null;
  const value = found.value as Node;
  return bare(value.type === "JSXExpressionContainer" ? (value.expression as Node) : value);
}

class Unreadable extends Error {}

/// Every text an expression can come to, each with the conditions that lead there.
function variants(node: Node, known: Map<string, Node>, source: string): Variant[] {
  const read = (it: Node) => variants(bare(it), known, source);
  const under = (when: string, all: Variant[]) =>
    all.map((one) => ({ text: one.text, when: [when, ...one.when] }));
  const join = (left: Variant[], right: Variant[]) =>
    left
      .flatMap((a) =>
        right.map((b) => ({ text: a.text + b.text, when: [...new Set([...a.when, ...b.when])] })),
      )
      .filter(({ when }) => !when.some((one) => when.includes(`not ${one}`)));
  const said = source.slice(node.start, node.end);

  switch (node.type) {
    case "Literal":
      return [{ text: typeof node.value === "string" ? node.value : "", when: [] }];
    case "TemplateLiteral": {
      const holes = node.expressions as Node[];
      return (node.quasis as Node[]).reduce<Variant[]>(
        (all, quasi, at) => {
          const { cooked } = quasi.value as { cooked: string };
          const next = join(all, [{ text: cooked, when: [] }]);
          return holes[at] ? join(next, read(holes[at])) : next;
        },
        [{ text: "", when: [] }],
      );
    }
    case "ConditionalExpression": {
      const test = source.slice((node.test as Node).start, (node.test as Node).end);
      return [
        ...under(test, read(node.consequent as Node)),
        ...under(`not ${test}`, read(node.alternate as Node)),
      ];
    }
    case "LogicalExpression": {
      const right = read(node.right as Node);
      if (node.operator !== "&&") return [...read(node.left as Node), ...right];
      const test = source.slice((node.left as Node).start, (node.left as Node).end);
      return [...under(test, right), { text: "", when: [`not ${test}`] }];
    }
    case "BinaryExpression":
      if (node.operator !== "+") throw new Unreadable(said);
      return join(read(node.left as Node), read(node.right as Node));
    case "Identifier": {
      if (node.name === "undefined") return [{ text: "", when: [] }];
      const constant = known.get(node.name as string);
      if (!constant) throw new Unreadable(said);
      return read(constant);
    }
    case "MemberExpression": {
      const holder = bare(node.object as Node);
      const object = holder.type === "Identifier" ? known.get(holder.name as string) : undefined;
      if (object?.type !== "ObjectExpression") throw new Unreadable(said);
      const key = node.property as Node;
      const asked = node.computed ? key.value : key.name;
      return (object.properties as Node[]).flatMap((one) => {
        if (one.type !== "Property" || one.computed) throw new Unreadable(said);
        const name = String((one.key as Node).name ?? (one.key as Node).value);
        if (asked !== undefined && asked !== name) return [];
        return under(name, read(one.value as Node));
      });
    }
    default:
      throw new Unreadable(said);
  }
}

const SIZE =
  /^text-(xs|sm|base|md|lg|xl|\d+xl|\[(length:.*|[\d.]+[a-z%]+|(calc|clamp|min|max)\(.*)\])$/;
const TEXT_LAYOUT =
  /^text-(left|center|right|justify|start|end|wrap|nowrap|balance|pretty|ellipsis|clip)$/;
const WEIGHT = /^font-(thin|extralight|light|normal|medium|semibold|bold|extrabold|black|\[\d+\])$/;
const EFFECT =
  /^(uppercase|lowercase|capitalize|italic|underline|overline|line-through|tracking-.+|opacity-.+|text-shadow-.+|-?scale-.+)$/;
const BORDER_WIDTH = /^border(-[xytrblse])?(-(\d+|\[[\d.]+px\]))?$/;
const BORDER_STYLE =
  /^border-(solid|dashed|dotted|double|none|hidden|collapse|separate|spacing-.+)$/;
const BACKGROUND_LAYOUT =
  /^bg-(none|cover|contain|auto|center|top|bottom|left|right|fixed|local|scroll|repeat.*|no-repeat|clip-.+|origin-.+)$/;
const PAINT =
  /^(ring-offset|ring|inset-ring|outline|divide|fill|stroke|caret|accent|decoration|placeholder|from|via|to)-(.+)$/;
const RING_WIDTH = /^(inset-)?ring(-(\d+|\[[\d.]+px\]))?$/;
const PAINT_LAYOUT =
  /^(\d+%?|none|hidden|inset|solid|dashed|dotted|double|wavy|auto|from-font|offset-.+|[xy](-.+)?|\[[\d.]+(px|%)\])$/;

/// What a class says about the look, or null when it only places the element.
function styled(said: string): Styled | null {
  const pieces = said.split(/:(?![^[(]*[\])])/);
  const name = (pieces.at(-1) ?? "").replace(/^!|!$/g, "");
  const plain = pieces.length === 1;
  const as = (prop: Styled["prop"], value = "") => ({
    prop,
    name,
    full: said,
    plain,
    value,
  });
  const sized = name.replace(/\/[^/\]]+$/, "");

  const property = name.match(/^\[([\w-]+):(.*)\]$/);
  if (/^(zoom|scale)$/.test(property?.[1] ?? "")) return as("effect");
  if (property)
    return LOOSE_STYLE.test(camel(property[1])) ? as("paint", `[${property[2]}]`) : null;
  if (EFFECT.test(name)) return as("effect");
  if (SIZE.test(sized)) return as("size");
  if (TEXT_LAYOUT.test(name)) return null;
  if (name.startsWith("text-")) return as("color", name.slice(5));
  if (WEIGHT.test(name)) return as("weight");
  if (name.startsWith("font-")) return as("font");
  if (/^rounded(-|$)/.test(name)) {
    return as("radius", name.replace(/^rounded(-(?:[trbl]{1,2}|[se]{1,2}))?(?:-|$)/, ""));
  }
  if (name.startsWith("bg-"))
    return BACKGROUND_LAYOUT.test(name) ? null : as("background", name.slice(3));
  if (BORDER_WIDTH.test(name)) return as("border");
  if (BORDER_STYLE.test(name)) return null;
  if (name.startsWith("border-")) return as("border", name.slice(7).replace(/^[xytrblse]-/, ""));
  if (/^(inset-|drop-)?shadow(-|$)/.test(name)) return as("shadow");
  if (/^p[xytrblse]?-/.test(name)) return as("padding");
  if (RING_WIDTH.test(name)) return as("paint");
  const paint = name.match(PAINT);
  if (paint && !PAINT_LAYOUT.test(paint[2])) return as("paint", paint[2]);
  return null;
}

const camel = (said: string) =>
  said.startsWith("--")
    ? said
    : said.replace(/-(\w)/g, (_, letter: string) => letter.toUpperCase());

const TYPE = new Set<Styled["prop"]>(["size", "weight", "color", "font", "effect"]);

function tokensOf(css: string) {
  const theme = [...css.matchAll(/@theme[^{]*\{([^}]*)\}/g)].map((it) => it[1]).join("\n");
  const root = [...css.matchAll(/^:root\s*\{([^}]*)\}/gm)].map((it) => it[1]).join("\n");
  const named = (kind: string) =>
    new Map(
      [...theme.matchAll(new RegExp(`--${kind}-([\\w-]+):\\s*([^;]+);`, "g"))].map((it) => {
        const held = it[2].match(/^var\((--[\w-]+)\)$/)?.[1];
        const value = held ? root.match(new RegExp(`${held}:\\s*([^;]+);`))?.[1] : it[2];
        return [it[1], value ?? it[2]] as const;
      }),
    );
  // Tailwind writes utilities, not selectors, so what the sheet selects by class is our own.
  const own = new Set([...css.matchAll(/\.([a-z][\w-]*)(?=[^{};]*\{)/g)].map((it) => it[1]));
  return { sizes: named("text"), colours: named("color"), radii: named("radius"), own };
}

type Tokens = ReturnType<typeof tokensOf>;

function shown(said: string, tokens: Tokens): string {
  return said
    .split(" ")
    .map((one) => {
      const [, kind, name] = one.match(/^(?:.*:)?(text|rounded)-(.+)$/) ?? [];
      const px = (kind === "text" ? tokens.sizes : tokens.radii).get(name ?? "");
      const loose = name?.match(/^\[([\d.]+px)\]$/)?.[1];
      return kind && (px ?? loose) ? `${one} (${px ?? loose})` : one;
    })
    .join(" ");
}

/// Why a colour or a radius is loose, said as what it should have been.
function looseness(one: Styled, tokens: Tokens): string | null {
  if (one.prop === "radius") {
    if (["full", "none"].includes(one.value) || tokens.radii.has(one.value)) return null;
    const all = [...tokens.radii.keys()].map((it) => shown(`rounded-${it}`, tokens));
    return `one of ${all.join(", ")}`;
  }
  if (one.prop === "shadow") return /[[(]/.test(one.name) ? "no shadow of its own" : null;
  if (!["color", "background", "border", "paint"].includes(one.prop) || !one.value) return null;
  if (["transparent", "current", "inherit"].includes(one.value)) return null;
  const retired = RETIRED[one.value.replace(/\/.*$/, "")];
  if (retired) return one.name.replace(one.value, retired);
  return tokens.colours.has(one.value) ? null : "a colour token of index.css, as it is";
}

const sorted = (all: string[]) => [...all].sort().join(" ");

const classesOf = (all: Variant[]) => [
  ...new Set(all.flatMap(({ text }) => text.split(/\s+/).filter(Boolean))),
];

function reporter({ file, text }: Source) {
  const found: Violation[] = [];
  const report = (element: Element, key: string, said: string, at?: Node) => {
    const start = element.node.start;
    const line = text.slice(0, (at ?? element.node).start).split("\n").length;
    if (!found.some((it) => it.at === start && it.said === said)) {
      found.push({ file, line, key, said, at: start });
    }
  };
  return { found, report };
}

type Report = ReturnType<typeof reporter>["report"];

function rowsFor(at: string, when: string[]): Row[] {
  return STANDARD.filter((row) => row.at === at && (!row.when || when.includes(row.when)));
}

function checkStyle(element: Element, text: string, report: Report) {
  const found = attribute(element, "style");
  const value = valueIn(found);
  const drawn = !/^[A-Z]/.test(element.name) || COMMON.has(element.name);
  if (drawn && found && value?.type !== "ObjectExpression") {
    report(
      element,
      "style",
      "style cannot be read, the standard is classes from the tokens",
      found,
    );
  }
  for (const one of value?.type === "ObjectExpression" ? (value.properties as Node[]) : []) {
    const key = one.key as Node | undefined;
    const name = String(key?.name ?? key?.value ?? "...");
    if (one.type === "Property" && !one.computed && !LOOSE_STYLE.test(name)) continue;
    const said = text.slice(one.start, one.end);
    report(element, "style", `style sets ${said}, the standard is a class from the tokens`, one);
  }
  for (const name of ["fill", "stroke", "color", "bgcolor", "face", "size"]) {
    const painted = valueIn(attribute(element, name));
    if (!painted || /^[A-Z]/.test(element.name)) continue;
    if (["none", "currentColor"].includes(String(painted.value))) continue;
    report(element, name, `${name} is set on <${element.name}>, the standard is currentColor`);
  }
}

function read(element: Element, name: string, known: Map<string, Node>, text: string): Variant[] {
  const found = attribute(element, name);
  if (!found) return [];
  if (!found.value) return [{ text: name, when: [] }];
  return variants(valueIn(found) as Node, known, text);
}

/// The common components against the table: each element that has a look must have a row.
export function checkParts(source: Source): Violation[] {
  const { found, report } = reporter(source);
  const { text, file } = source;
  const tokens = tokensOf(source.css);
  const program = parse(file, text);
  const known = constants(program);
  // What comes from outside is checked where it is written, in the views.
  known.set("className", { type: "Literal", start: 0, end: 0, value: "" });
  const used = new Set<Row>();
  const all = elements(program);

  for (const [component, asked] of Object.entries(INSIDE)) {
    const inside = all.filter((it) => it.component === component && it.name === "Text");
    const kinds = inside.map((it) => String(valueIn(attribute(it, "kind"))?.value));
    if (kinds.join() === asked.join()) continue;
    const said = `<${component}> draws ${kinds.join(", ") || "no text"}, the standard is ${asked.join(", ")}`;
    if (inside[0]) report(inside[0], "kind", said);
    else found.push({ file, line: 1, key: "kind", said, at: 0 });
  }

  for (const element of all) {
    checkStyle(element, text, report);
    const at = `${element.component} ${element.name}`;
    const where = attribute(element, "className");
    let ways: Variant[];
    try {
      ways = read(element, "className", known, text);
    } catch (cause) {
      if (!(cause instanceof Unreadable)) throw cause;
      report(element, "className", `className cannot be read: ${cause.message}`, where);
      continue;
    }
    const dressed = ways.map(({ text: classes, when }) => ({
      when,
      looks: classesOf([{ text: classes, when }])
        .map(styled)
        .filter((it) => it !== null),
    }));
    const draws = dressed.some(({ looks }) => looks.some((it) => it.plain));
    for (const { looks, when } of dressed) {
      for (const one of looks.filter((it) => !it.plain)) {
        const fixed = ["size", "weight", "font"].includes(one.prop) || /\bdark:/.test(one.full);
        const loose = fixed
          ? `one ${one.prop} in every state and theme`
          : looseness({ ...one, value: one.value.replace(/\/\d+$/, "") }, tokens);
        if (!loose) continue;
        const said = `${at} is ${shown(one.full, tokens)}, the standard is ${loose}`;
        report(element, one.name, said, where);
      }
      const plain = looks.filter((it) => it.plain);
      if (!draws) continue;
      const rows = rowsFor(at, when);
      for (const row of rows) used.add(row);
      const wears = Object.assign({}, ...rows.map((row) => row.look)) as Look;
      const role = (prop: string) =>
        (rows.filter((row) => prop in row.look).at(-1) ?? rows.at(-1))?.role ?? at;
      for (const prop of new Set([...plain.map((it) => it.prop), ...Object.keys(wears)])) {
        const has = plain.filter((it) => it.prop === prop).map((it) => it.name);
        const asked = (wears as Record<string, string | undefined>)[prop];
        if (sorted(has) === sorted((asked ?? "").split(" "))) continue;
        const is = has.length ? `is ${shown(has.join(" "), tokens)}` : `has no ${prop}`;
        const should = asked ? shown(asked, tokens) : `no ${prop} at all`;
        report(element, has[0] ?? prop, `${role(prop)} ${is}, the standard is ${should}`, where);
      }
    }
  }
  for (const row of STANDARD.filter((it) => !used.has(it))) {
    const said = `${row.role} is drawn nowhere, the standard has it at ${row.at}`;
    found.push({ file, line: 1, key: "row", said, at: 0 });
  }
  return found;
}

/// What a common component wears as this view asks for it.
function wornBy(element: Element, known: Map<string, Node>, text: string) {
  const at = STANDARD.find((row) => row.at.startsWith(`${element.name} `))?.at;
  if (!at) return null;
  const asked = ["kind", "tone"].flatMap((name) =>
    read(element, name, known, text).map((it) => it.text),
  );
  const small = attribute(element, "small") ? "small" : "not small";
  const rows = rowsFor(at, [...(asked.length ? asked : ["plain"]), small]);
  return { rows, role: rows.at(-1)?.role ?? element.name };
}

function handMade(element: Element, known: Map<string, Node>, text: string): string | null {
  const first = (name: string, by: Record<string, string>) =>
    read(element, name, known, text)
      .map((it) => by[it.text])
      .find(Boolean);
  if (HEADING.test(element.name)) return "Section";
  if (element.name === "input") return first("type", BY_TYPE) ?? "Input";
  return BY_TAG[element.name] ?? first("role", BY_ROLE) ?? null;
}

const drawsElements = (node: Node): boolean =>
  /^JSX(Element|Fragment)$/.test(node.type) || childrenOf(node).some(drawsElements);

/// The names in a file that hold elements, as a piece drawn apart or a prop typed as a ReactNode,
/// and the functions that may draw them.
type Drawn = { names: Set<string>; functions: Map<string, Node> };

function drawings(program: Node, source: string): Drawn {
  const names = new Set(["children"]);
  const functions = new Map<string, Node>();
  const walk = (node: Node) => {
    const typed = node.typeAnnotation as Node | undefined;
    const type = typed ? source.slice(typed.start, typed.end) : "";
    const name = ((node.key ?? node.id) as Node | null | undefined)?.name ?? node.name;
    const held = node.type === "VariableDeclarator" ? node.init : node.value;
    if (typeof name === "string") {
      const holds = isNode(held) && !isFunction(held) && node.type !== "JSXAttribute";
      if (/\b(ReactNode|ReactElement|JSX\.Element)\b/.test(type) && !type.includes("=>")) {
        names.add(name);
      }
      if (holds && drawsElements(held)) names.add(name);
      if (isNode(held) && isFunction(held)) functions.set(name, held);
      if (node.type === "FunctionDeclaration") functions.set(name, node);
    }
    childrenOf(node).forEach(walk);
  };
  walk(program);
  return { names, functions };
}

/// What a function gives back, past the functions inside it.
function returnsOf(made: Node): Node[] {
  const body = made.body as Node;
  if (body.type !== "BlockStatement") return [body];
  const within = (node: Node): Node[] => {
    if (isFunction(node)) return [];
    if (node.type === "ReturnStatement") return node.argument ? [node.argument as Node] : [];
    return childrenOf(node).flatMap(within);
  };
  return within(body);
}

/// The function whose result a call puts on the screen: its own, or the one given to map.
function drawnBy(call: Node, { functions }: Drawn): Node | undefined {
  const callee = bare(call.callee as Node);
  const maps = /^(map|flatMap)$/.test(String((callee.property as Node | undefined)?.name));
  const made = maps ? (call.arguments as Node[])[0] : callee;
  return made && isFunction(made) ? made : functions.get(String(made?.name));
}

/// A child that puts words on the screen, rather than elements.
function speaks(node: Node, drawn: Drawn): boolean {
  const it = bare(node);
  switch (it.type) {
    case "JSXText":
      return String(it.value).trim() !== "";
    case "JSXExpressionContainer":
      return speaks(it.expression as Node, drawn);
    case "ConditionalExpression":
      return speaks(it.consequent as Node, drawn) || speaks(it.alternate as Node, drawn);
    case "LogicalExpression":
      return [it.right, ...(it.operator === "&&" ? [] : [it.left])].some((one) =>
        speaks(one as Node, drawn),
      );
    case "ArrayExpression":
      return childrenOf(it).some((one) => speaks(one, drawn));
    case "CallExpression": {
      const made = drawnBy(it, drawn);
      if (!made) return !drawsElements(it);
      // Without itself, so one that calls itself ends.
      const functions = new Map([...drawn.functions].filter(([, one]) => one !== made));
      return returnsOf(made).some((one) => speaks(one, { ...drawn, functions }));
    }
    case "Literal":
      return ["string", "number"].includes(typeof it.value) && String(it.value).trim() !== "";
    case "Identifier":
      return it.name !== "undefined" && !drawn.names.has(String(it.name));
    case "MemberExpression":
      return it.computed === true || !drawn.names.has(String((it.property as Node).name));
    case "JSXElement":
    case "JSXFragment":
    case "JSXEmptyExpression":
      return false;
    default:
      return !drawsElements(it);
  }
}

/// Two elements that are never on the screen together.
function apart(one: Element, other: Element, text: string): boolean {
  const at = one.path.findIndex((it, index) => it !== other.path[index]);
  // One inside the other.
  if (at < 0) return false;
  const fork = one.path[at - 1];
  const ways = [one.path, other.path].map((path) => path.slice(at));
  if (/^(ConditionalExpression|IfStatement)$/.test(fork.type)) return true;
  const returned = ways.every(
    (way) => /Return|Function/.exec(way.map((it) => it.type).join())?.[0] === "Return",
  );
  const [a, b] = ways.map(([start]) => {
    const said = bare((start.expression as Node | undefined) ?? start);
    const left = said.operator === "&&" ? (said.left as Node) : null;
    return left ? text.slice(left.start, left.end) : "";
  });
  return returned || (a !== "" && b !== "" && (a === `!${b}` || b === `!${a}`));
}

/// Words for a screen reader alone.
const unseen = (element: Element) => {
  const said = String(valueIn(attribute(element, "className"))?.value ?? "").split(/\s+/);
  return said.includes("sr-only") && !said.some((it) => it.endsWith("not-sr-only"));
};

/// A view names roles and places them; it draws no look of its own.
export function checkView(source: Source, exceptions: Exception[] = EXCEPTIONS): Violation[] {
  const { found, report } = reporter(source);
  const { text, file } = source;
  const tokens = tokensOf(source.css);
  const program = parse(file, text);
  const known = constants(program);
  const all = elements(program);
  const drawn = drawings(program, text);
  const ours = fromParts(program, file);
  const texts = STANDARD.filter((row) => row.at === "Text As");
  const offered = (prop: Styled["prop"]) => {
    const kinds = new Map<string, string[]>();
    for (const row of texts) {
      const value = (row.look as Record<string, string | undefined>)[prop];
      if (value) kinds.set(value, [...(kinds.get(value) ?? []), row.when ?? ""]);
    }
    return [...kinds].map(([value, all]) => `${shown(value, tokens)} for ${all.join(", ")}`);
  };
  const headlines: Element[] = [];

  const inspect = (element: Element) => {
    const { name } = element;
    const tag = `<${name}>`;
    const component = /^[A-Z]/.test(name);
    const where = attribute(element, "className");
    const ways = read(element, "className", known, text);
    const looks = classesOf(ways);
    checkStyle(element, text, report);

    const spread = attributesOf(element).find((it) => it.type === "JSXSpreadAttribute");
    if (spread && (!component || COMMON.has(name))) {
      report(element, "spread", `${tag} takes props that cannot be read, name each one`, spread);
    }

    if (COMMON.has(name) && !ours.has(name)) {
      report(element, tag, `${tag} is another one, the standard is the one of settings/parts.tsx`);
    }

    const instead = component ? null : handMade(element, known, text);
    if (instead) {
      report(element, tag, `${tag} is written by hand, the standard is <${instead}>`);
    }
    if (
      name === "Text" &&
      read(element, "kind", known, text).some((it) => it.text === "headline")
    ) {
      if (headlines.some((it) => !apart(it, element, text))) {
        report(element, "headline", "a second headline, the standard is one in each view");
      }
      headlines.push(element);
    }

    let holder: Element | null = element;
    while (holder && !HOLDS_TEXT.has(holder.name) && !unseen(holder)) holder = holder.above;
    if (!holder && !instead) {
      const words = (element.node.children as Node[]).some((it) => speaks(it, drawn));
      if (words || TEXT_TAGS.has(name)) {
        report(element, "text", `${tag} holds text with no role, the standard is <Text kind="…">`);
      }
    }

    const worn = component ? wornBy(element, known, text) : null;
    const heading = STANDARD.find((row) => row.role === "section title") as Row;
    const box: string[] = [];
    let framed = false;
    for (const said of looks) {
      if (PLACES.has(said)) continue;
      if (tokens.own.has(said)) {
        report(element, said, `${tag} wears .${said} of index.css, the standard is <Text>`, where);
        continue;
      }
      const one = styled(said);
      if (!one || one.prop === "padding") {
        if (one && worn) {
          const should = `the standard is ${worn.role}'s own padding`;
          if (name !== "Text") report(element, one.name, `${tag} is ${one.name}, ${should}`, where);
        }
        continue;
      }
      const loose = looseness(one, tokens);
      // Dimmed in a state is how what is hidden or done shows; dimmed always is a colour.
      const dims = /^opacity-/.test(one.name);
      if (dims && ways.some((way) => !way.text.split(/\s+/).includes(one.full))) continue;
      if (name === "svg" && one.prop === "color" && one.plain && !loose) continue;
      if (TYPE.has(one.prop)) {
        const rows = worn?.rows ?? (HEADING.test(name) ? [heading] : null);
        const held = rows?.filter((row) => one.prop in row.look).at(-1)?.look;
        const should = (held as Record<string, string | undefined> | undefined)?.[one.prop];
        if (should === one.name) continue;
        const role = worn?.role ?? (HEADING.test(name) ? heading.role : tag);
        const own = should ? shown(should, tokens) : `no ${one.prop} of its own`;
        const byHand = instead
          ? `what <${instead}> draws`
          : ["<Text>", ...offered(one.prop)].join("; ").replace(";", ":");
        const standard = rows ? own : byHand;
        report(
          element,
          one.name,
          `${role} is ${shown(one.full, tokens)}, the standard is ${standard}`,
          where,
        );
        continue;
      }
      if (loose) {
        const said = `${tag} is ${shown(one.full, tokens)}, the standard is ${loose}`;
        report(element, one.name, said, where);
      }
      if (one.prop === "border" && !one.value) framed ||= /^border(-\d+|-\[.*)?$/.test(one.name);
      if (one.prop === "paint" && !one.plain && !component) continue;
      if (one.name !== "divide-hair") box.push(one.full);
    }

    framed ||= ways.some((way) => {
      const edges = way.text
        .split(/\s+/)
        .map((it) => it.match(/^border-([xytrbl])$/)?.[1])
        .join("");
      return /x.*y|y.*x/.test(edges) || [..."trbl"].every((it) => edges.includes(it));
    });
    const sides = box.every((it) => /^(.*:)?border(-[xytrblse](-.+)?|-hair)$/.test(it));
    let hidden = false;
    for (let it: Element | null = element; it; it = it.above) {
      hidden ||= read(it, "aria-hidden", known, text).some((way) => way.text !== "false");
    }
    const picture = name === "img" && box.every((it) => /^rounded-/.test(it));
    if (box.length === 0 || (sides && !framed) || hidden || picture || instead) return;
    const card = (STANDARD.find((row) => row.role === "card") as Row).look;
    const standard = component
      ? `what ${tag} draws`
      : `<Card> with ${shown(`${card.radius} ${card.background} ${card.border}`, tokens)}`;
    report(
      element,
      "box",
      `${tag} draws its own box with ${shown(box.join(" "), tokens)}, the standard is ${standard}`,
      where,
    );
  };

  for (const element of all) {
    try {
      inspect(element);
    } catch (cause) {
      if (!(cause instanceof Unreadable)) throw cause;
      report(element, "unreadable", `<${element.name}> cannot be read: ${cause.message}`);
    }
  }

  return excuse(source, all, found, exceptions);
}

function excuse(
  { file, text }: Source,
  all: Element[],
  found: Violation[],
  exceptions: Exception[],
): Violation[] {
  const excused = new Set<Violation>();
  const idle: Violation[] = [];
  for (const one of exceptions.filter((it) => it.file === file)) {
    const matching = all.filter(({ node }) => {
      const opening = openingOf(node);
      return text.slice(opening.start, opening.end).includes(one.tag);
    });
    const complain = (said: string) =>
      idle.push({ file, line: 1, key: "exception", said: `exception «${one.tag}» ${said}`, at: 0 });
    if (matching.length !== 1) {
      complain(`matches ${matching.length} elements, it must match one`);
      continue;
    }
    for (const key of one.allows) {
      const let_ = found.filter((it) => it.at === matching[0].node.start && it.key === key);
      if (let_.length === 0) complain(`is no longer needed for ${key}: take it out`);
      for (const it of let_) excused.add(it);
    }
  }
  return [...found.filter((it) => !excused.has(it)), ...idle];
}

/// The sheet's own rules hold to the same tokens as the classes.
export function checkSheet(css: string): Violation[] {
  const blank = css.replace(/\/\*[\s\S]*?\*\//g, (said) => said.replace(/[^\n]/g, " "));
  const tokens = tokensOf(css);
  const right: [RegExp, (value: string) => boolean, string][] = [
    [
      /^font-size$/,
      (value) => tokens.sizes.has(value.match(/^var\(--text-(\w+)\)$/)?.[1] ?? ""),
      "a size of the scale, as var(--text-sm)",
    ],
    [/^font-weight$/, (value) => /^(400|500|600)$/.test(value), "400, 500 or 600"],
    [/^font(-family)?$/, (value) => /^(inherit|var\(--.*)$/.test(value), "var(--font)"],
    [/radius$/, (value) => /^(var\(--r-\w+\)|50%|0)$/.test(value), "a radius, as var(--r-card)"],
    [
      /^(color|background(-color)?|border(-\w+)*|outline(-color)?|fill|stroke|box-shadow)$/,
      (value) =>
        !/#|rgb|hsl|oklch|color-mix/.test(value) &&
        [...value.matchAll(/var\(--([\w-]+)\)/g)].every(([, name]) => !(name in RETIRED)),
      "a colour token, and none retired",
    ],
  ];
  return [...blank.matchAll(/([^{}]+)\{([^{}]*)\}/g)].flatMap((rule) => {
    const selector = rule[1].trim().replace(/\s+/g, " ");
    if (selector.startsWith("@") || APART_STYLES.test(selector)) return [];
    const start = (rule.index ?? 0) + rule[1].length + 1;
    return [...rule[2].matchAll(/([\w-]+)\s*:\s*([^;]+);/g)].flatMap((it) => {
      const [, name, value] = it;
      const broken = right.find(([asks, holds]) => asks.test(name) && !holds(value.trim()));
      if (!broken) return [];
      const at = start + (it.index ?? 0);
      const line = css.slice(0, at).split("\n").length;
      const said = `${selector} sets ${name}: ${value.trim()}, the standard is ${broken[2]}`;
      return [{ file: "index.css", line, key: name, said, at }];
    });
  });
}

export const told = (all: Violation[]) =>
  all.map(({ file, line, said }) => `${file}:${line} ${said}`);
