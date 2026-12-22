import { afterEach, beforeAll, describe, expect, it } from "vitest";
import { turnStrayDropsAway } from "./drops";

function letGo(kind: "dragover" | "drop", types: string[], on: Element = document.body) {
  const event = new Event(kind, { bubbles: true, cancelable: true });
  const dataTransfer = { types, dropEffect: "copy" };
  Object.defineProperty(event, "dataTransfer", { value: dataTransfer });
  on.dispatchEvent(event);
  return { refused: event.defaultPrevented, effect: dataTransfer.dropEffect };
}

describe("what is let go over the window", () => {
  beforeAll(() => turnStrayDropsAway());
  afterEach(() => {
    document.body.innerHTML = "";
  });

  it.each(["dragover", "drop"] as const)("turns a file and a link away on %s", (kind) => {
    for (const types of [["Files"], ["text/uri-list", "text/plain"]]) {
      expect(letGo(kind, types)).toEqual({ refused: true, effect: "none" });
    }
  });

  it("leaves what the page carries itself alone", () => {
    expect(letGo("drop", ["text/plain"])).toEqual({ refused: false, effect: "copy" });
  });

  it("lets a link land in a field as text, and never a file", () => {
    const field = document.body.appendChild(document.createElement("input"));
    expect(letGo("drop", ["text/uri-list", "text/plain"], field).refused).toBe(false);
    expect(letGo("drop", ["Files"], field).refused).toBe(true);
  });

  it("leaves a row the page carries alone, even by an icon that brings a link", () => {
    const row = document.body.appendChild(document.createElement("div"));
    row.dispatchEvent(new Event("dragstart", { bubbles: true }));
    expect(letGo("dragover", ["text/uri-list", "Files", "text/plain"], row)).toEqual({
      refused: false,
      effect: "copy",
    });
    row.dispatchEvent(new Event("dragend", { bubbles: true }));
    expect(letGo("dragover", ["text/uri-list"], row).refused).toBe(true);
  });
});
