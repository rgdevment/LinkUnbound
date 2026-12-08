type Part = Node | string;

const LEADS_OUT = /^(https?:\/\/|mailto:)/i;
const INLINE =
  /`([^`]+)`|\[([^\]]+)\]\(((?:[^()\s]|\([^()\s]*\))+)\)|(https?:\/\/(?:[^\s<>()`]|\([^\s<>()`]*\))*(?:[^\s<>()`.,;:!?'"]|\([^\s<>()`]*\)))/g;

function made<K extends keyof HTMLElementTagNameMap>(tag: K, children: Part[] = []) {
  const one = document.createElement(tag);
  one.append(...children);
  return one;
}

function leading(href: string, words: Part[]) {
  const link = made("a", words);
  link.setAttribute("href", href);
  return link;
}

function inline(said: string, bare = true): Part[] {
  const out: Part[] = [];
  let at = 0;
  for (const found of said.matchAll(INLINE)) {
    out.push(said.slice(at, found.index));
    const [whole, code, words, href, address] = found;
    if (code !== undefined) {
      out.push(made("code", [code]));
    } else if (address !== undefined) {
      out.push(bare ? leading(address, [address]) : address);
    } else if (LEADS_OUT.test(href)) {
      out.push(leading(href, inline(words, false)));
    } else {
      out.push(...inline(words, false));
    }
    at = found.index + whole.length;
  }
  out.push(said.slice(at));
  return out.filter((part) => part !== "");
}

const cells = (row: string) =>
  row
    .trim()
    .replace(/^\|/, "")
    .replace(/\|$/, "")
    .split("|")
    .map((cell) => cell.trim());

const isRule = (row: string) => cells(row).every((cell) => /^:?-+:?$/.test(cell));

function table(rows: string[]) {
  const [head, , ...body] = rows;
  const width = cells(head).length;
  const row = (said: string, tag: "th" | "td") => {
    const found = cells(said);
    return made(
      "tr",
      Array.from({ length: width }, (_, at) => made(tag, inline(found[at] ?? ""))),
    );
  };
  const parts: Part[] = [made("thead", [row(head, "th")])];
  if (body.length > 0)
    parts.push(
      made(
        "tbody",
        body.map((one) => row(one, "td")),
      ),
    );
  return made("table", parts);
}

const isRow = (line: string | undefined) => line?.trimStart().startsWith("|") ?? false;

export function composed(text: string): DocumentFragment {
  const page = document.createDocumentFragment();
  const lines = text.split(/\r?\n/);
  let paragraph: string[] = [];
  const close = () => {
    if (paragraph.length > 0) page.append(made("p", inline(paragraph.join("\n"))));
    paragraph = [];
  };
  for (let at = 0; at < lines.length; at++) {
    const line = lines[at];
    const fence = /^(`{3,})/.exec(line)?.[1];
    const heading = /^(#{1,6})\s+(.*)$/.exec(line);
    if (fence) {
      close();
      const closes = (one: string) => /^`+\s*$/.test(one) && one.trim().length >= fence.length;
      const said: string[] = [];
      for (at++; at < lines.length && !closes(lines[at]); at++) said.push(lines[at]);
      page.append(made("pre", [made("code", [`${said.join("\n")}\n`])]));
    } else if (line.trimStart().startsWith("<!--") && !/-->\s*\S/.test(line)) {
      close();
      while (at < lines.length - 1 && !lines[at].includes("-->")) at++;
    } else if (heading) {
      close();
      const level = heading[1].length as 1 | 2 | 3 | 4 | 5 | 6;
      page.append(made(`h${level}`, inline(heading[2].trim())));
    } else if (isRow(line) && isRow(lines[at + 1]) && isRule(lines[at + 1])) {
      close();
      const rows: string[] = [];
      for (; at < lines.length && isRow(lines[at]); at++) rows.push(lines[at]);
      at--;
      page.append(table(rows));
    } else if (line.trim() === "") {
      close();
    } else {
      const said = line.replace(/<!--.*?-->/g, "").trim();
      if (said !== "") paragraph.push(said);
    }
  }
  close();
  return page;
}
