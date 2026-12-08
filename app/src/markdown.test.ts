import { describe, expect, it } from "vitest";
import bundled from "../../THIRD-PARTY-BUNDLED.md?raw";
import licences from "../../THIRD-PARTY-LICENSES.md?raw";
import { composed } from "./markdown";

function page(text: string) {
  const holder = document.createElement("div");
  holder.replaceChildren(composed(text));
  return holder;
}

const hrefs = (holder: Element) =>
  [...holder.querySelectorAll("a")].map((one) => one.getAttribute("href") ?? "");

describe("the notices the binary carries", () => {
  for (const [name, text] of [
    ["THIRD-PARTY-BUNDLED.md", bundled],
    ["THIRD-PARTY-LICENSES.md", licences],
  ]) {
    it(`${name} links only to places outside the window`, () => {
      const links = hrefs(page(text));
      expect(links.length).toBeGreaterThan(0);
      expect(links.filter((href) => !/^(https?:\/\/|mailto:)/.test(href))).toEqual([]);
    });

    it(`${name} has a title, a code block and no comment left over`, () => {
      const holder = page(text);
      expect(holder.querySelector("h1")?.textContent).toMatch(/tabear/i);
      expect(holder.querySelector("pre code")).not.toBeNull();
      expect(holder.textContent).not.toContain("<!--");
    });
  }

  it("THIRD-PARTY-BUNDLED.md has tables with a header and a body", () => {
    const holder = page(bundled);
    expect(holder.querySelector("table thead th")).not.toBeNull();
    expect(holder.querySelector("table tbody td")).not.toBeNull();
  });
});

describe("composed", () => {
  it("never turns text into markup", () => {
    const holder = page(
      '<img src=x onerror="alert(1)">\n\n<script>alert(1)</script>\n\n<b>bold</b> and **strong**',
    );
    expect(holder.querySelector("img, script, b, strong")).toBeNull();
    expect(holder.textContent).toContain('<img src=x onerror="alert(1)">');
    expect(holder.textContent).toContain("<script>alert(1)</script>");
    expect(holder.textContent).toContain("<b>bold</b> and **strong**");
  });

  it("keeps the text of a fence verbatim", () => {
    const body = '<img src=x onerror="x">\n<b>b</b> **s** [link](https://a.example)';
    const holder = page(`\`\`\`html\n${body}\n\`\`\``);
    expect(holder.querySelector("pre code")?.textContent).toBe(`${body}\n`);
    expect(holder.querySelector("img, b, strong, a")).toBeNull();
  });

  it("keeps the words of a link whose address is not safe", () => {
    for (const href of [
      "javascript:alert(1)",
      "file:///etc/passwd",
      "../up.md",
      "data:text/html,x",
    ]) {
      const holder = page(`See [the words](${href}) here`);
      expect(holder.querySelector("a")).toBeNull();
      expect(holder.querySelector("p")?.textContent).toBe("See the words here");
    }
  });

  it("keeps https and mailto links", () => {
    const holder = page("[site](https://example.com/x) and [mail](mailto:a@example.com)");
    expect(hrefs(holder)).toEqual(["https://example.com/x", "mailto:a@example.com"]);
    expect([...holder.querySelectorAll("a")].map((one) => one.textContent)).toEqual([
      "site",
      "mail",
    ]);
  });

  it("links a bare address without its closing full stop", () => {
    const holder = page("Visit https://example.com/path.");
    expect(hrefs(holder)).toEqual(["https://example.com/path"]);
    expect(holder.querySelector("p")?.textContent).toBe("Visit https://example.com/path.");
  });

  it("never nests a link inside a link", () => {
    const holder = page("[see https://example.com now](https://other.example)");
    expect(holder.querySelectorAll("a")).toHaveLength(1);
    expect(holder.querySelector("a a")).toBeNull();
    expect(hrefs(holder)).toEqual(["https://other.example"]);
    expect(holder.querySelector("a")?.textContent).toBe("see https://example.com now");
  });

  it("builds a table with inline code in its cells", () => {
    const holder = page("| Name | Kind |\n| --- | --- |\n| `a` | one |\n| `b` | two |\n");
    expect(holder.querySelectorAll("table")).toHaveLength(1);
    expect([...holder.querySelectorAll("thead th")].map((one) => one.textContent)).toEqual([
      "Name",
      "Kind",
    ]);
    expect(holder.querySelectorAll("tbody tr")).toHaveLength(2);
    expect(holder.querySelectorAll("tbody td")).toHaveLength(4);
    expect([...holder.querySelectorAll("tbody td code")].map((one) => one.textContent)).toEqual([
      "a",
      "b",
    ]);
  });

  it("builds a table that has no body rows", () => {
    const holder = page("| Name | Kind |\n| --- | --- |\n");
    expect(holder.querySelectorAll("thead th")).toHaveLength(2);
    expect(holder.querySelector("tbody")).toBeNull();
  });

  it("keeps a pipe line that no rule row follows as a paragraph", () => {
    const holder = page("| not | a table |\nsome more words");
    expect(holder.querySelector("table")).toBeNull();
    expect(holder.querySelector("p")?.textContent).toBe("| not | a table |\nsome more words");
  });

  it("closes a fence only with a run at least as long as the opener", () => {
    const holder = page("````\nfirst\n```\nstill inside\n````\nafter");
    expect(holder.querySelector("pre code")?.textContent).toBe("first\n```\nstill inside\n");
    expect(holder.querySelector("p")?.textContent).toBe("after");
  });

  it("runs an unclosed fence to the end", () => {
    const holder = page("```\none\ntwo");
    expect(holder.querySelector("pre code")?.textContent).toBe("one\ntwo\n");
  });

  it("reads headings from level 1 to 6 with inline code", () => {
    const text = [1, 2, 3, 4, 5, 6].map((n) => `${"#".repeat(n)} Title ${n} \`code\``).join("\n\n");
    const holder = page(text);
    for (let n = 1; n <= 6; n++) {
      const heading = holder.querySelector(`h${n}`);
      expect(heading?.textContent).toBe(`Title ${n} code`);
      expect(heading?.querySelector("code")?.textContent).toBe("code");
    }
  });

  it("joins the lines of a paragraph and splits at a blank line", () => {
    const holder = page("one\ntwo\n\nthree");
    const paragraphs = [...holder.querySelectorAll("p")].map((one) => one.textContent);
    expect(paragraphs).toEqual(["one\ntwo", "three"]);
  });

  it("drops comments on their own lines and removes inline ones", () => {
    const holder = page(
      "<!-- single -->\n\nbefore <!-- inline --> after\n\n<!-- multi\nline\nnote -->\n\nend",
    );
    expect(holder.textContent).not.toContain("<!--");
    expect(holder.textContent).not.toContain("single");
    expect(holder.textContent).not.toContain("note");
    expect([...holder.querySelectorAll("p")].map((one) => one.textContent)).toEqual([
      "before  after",
      "end",
    ]);
  });

  it("reads input with CRLF line endings the same way", () => {
    const text =
      "# Title\r\n\r\none\r\ntwo\r\n\r\n| A |\r\n| --- |\r\n| x |\r\n\r\n```\r\ncode\r\n```\r\n";
    const holder = page(text);
    expect(holder.querySelector("h1")?.textContent).toBe("Title");
    expect(holder.querySelector("p")?.textContent).toBe("one\ntwo");
    expect(holder.querySelectorAll("tbody td")).toHaveLength(1);
    expect(holder.querySelector("pre code")?.textContent).toBe("code\n");
    expect(holder.textContent).not.toContain("\r");
  });
});

describe("what markdown-it used to forgive", () => {
  it("keeps the words that follow a comment on its line", () => {
    expect(page("<!-- note --> real words").querySelector("p")?.textContent).toBe("real words");
  });

  it("keeps the parentheses of a bare address", () => {
    expect(hrefs(page("See https://en.wikipedia.org/wiki/Foo_(bar)."))).toEqual([
      "https://en.wikipedia.org/wiki/Foo_(bar)",
    ]);
  });

  it("leaves no empty line where a comment stood alone inside a paragraph", () => {
    const holder = page("one\n <!-- c --> \ntwo");
    expect([...holder.querySelectorAll("p")].map((one) => one.textContent)).toEqual(["one", "two"]);
  });

  it("gives every row as many cells as the header", () => {
    const holder = page("| a | b |\n| --- | --- |\n| 1 |\n| 1 | 2 | 3 |");
    expect([...holder.querySelectorAll("tbody tr")].map((one) => one.children.length)).toEqual([
      2, 2,
    ]);
  });
});
