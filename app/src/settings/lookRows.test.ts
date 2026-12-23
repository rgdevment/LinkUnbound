import { describe, expect, it } from "vitest";
import { CHROME, MINE, ODD } from "../tests/browsers";
import type { PickerStyle } from "./look";
import { columnsOf, marksOf, placesOf, type Row, rowsOf, sampleRows } from "./lookRows";

const [PERSONAL, WORK] = CHROME.profiles;
const TWO = { ...CHROME, profiles: [PERSONAL, { ...WORK, hidden: false }] };

const many = (count: number) =>
  Array.from({ length: count }, (_, at) => ({ ...MINE, id: `mine-${at}` }));

const withProfiles = (count: number) => ({
  ...CHROME,
  profiles: Array.from({ length: count }, (_, at) => ({ ...PERSONAL, id: `p${at}` })),
});

const shape = (rows: Row[], style: PickerStyle, grouped = true) =>
  placesOf(rows, style, grouped).map(({ own, others }) => [own.id, others.length]);

describe("rowsOf", () => {
  it("leaves out a hidden browser and one with every profile hidden", () => {
    const hidden = { ...ODD, hidden: true };
    const unused = {
      ...CHROME,
      id: "unused",
      profiles: CHROME.profiles.map((one) => ({ ...one, hidden: true })),
    };
    expect(rowsOf([hidden, unused, MINE]).map((row) => row.id)).toEqual(["custom-1"]);
  });

  it("leaves out a hidden profile", () => {
    expect(rowsOf([CHROME, MINE]).map((row) => row.under)).toEqual(["Personal", ""]);
  });

  it("takes a profile's own key, and the empty one of shown_keys without profiles", () => {
    const keyed = {
      ...TWO,
      shown_keys: { Default: "X", "Profile 1": "Y" } as Record<string, string>,
    };
    expect(rowsOf([keyed, ODD]).map((row) => row.key)).toEqual(["1", "W", "2"]);
  });

  it("has no key where none is given", () => {
    const bare = { ...ODD, shown_keys: {} };
    const unkeyed = { ...CHROME, profiles: [{ ...PERSONAL, key: null }] };
    expect(rowsOf([bare, unkeyed]).map((row) => row.key)).toEqual(["", ""]);
  });

  it("titles each row with the profile when there is one browser alone", () => {
    expect(rowsOf([TWO]).map(({ title, under, alone }) => [title, under, alone])).toEqual([
      ["Personal", "Chrome", true],
      ["Trabajo", "Chrome", true],
    ]);
  });

  it("titles each row with the browser when there are more", () => {
    expect(rowsOf([TWO, MINE]).map(({ title, under, said }) => [title, under, said])).toEqual([
      ["Chrome", "Personal", "Chrome · Personal"],
      ["Chrome", "Trabajo", "Chrome · Trabajo"],
      ["Chrome sin extensiones", "", "Chrome sin extensiones"],
    ]);
  });
});

describe("placesOf", () => {
  const rows = rowsOf([TWO, MINE]);
  const together = [
    ["google-chrome Default", 1],
    ["custom-1", 0],
  ];
  const apart = [
    ["google-chrome Default", 0],
    ["google-chrome Profile 1", 0],
    ["custom-1", 0],
  ];

  it.each(["bear", "classic", "sheet", "text"] as const)("groups a browser in %s", (style) => {
    expect(shape(rows, style)).toEqual(together);
    expect(shape(rows, style, false)).toEqual(apart);
  });

  it.each(["keys", "compact"] as const)("never groups in %s", (style) => {
    expect(shape(rows, style)).toEqual(apart);
  });

  it("gives each profile of a lone browser its own place", () => {
    expect(shape(rowsOf([TWO]), "bear").map(([, others]) => others)).toEqual([0, 0]);
  });

  it.each([
    ["bear", 12],
    ["sheet", 12],
    ["classic", 9],
    ["keys", 9],
    ["text", 9],
    ["compact", 30],
  ] as const)("shows at most the places %s has room for", (style, most) => {
    expect(placesOf(rowsOf(many(30)), style, true)).toHaveLength(most);
  });

  it("makes tall only the line that carries profiles", () => {
    const list = rowsOf([...many(3), TWO, ...many(2).map((one) => ({ ...one, id: `z${one.id}` }))]);
    const tall = placesOf(list, "bear", true).map((place) => place.tall);
    expect(tall).toEqual([false, false, false, true, true, true]);
  });
});

describe("columnsOf", () => {
  it.each([
    ["bear", 1, 3],
    ["bear", 12, 3],
    ["sheet", 0, 1],
    ["sheet", 2, 2],
    ["sheet", 7, 4],
    ["classic", 7, 1],
    ["compact", 7, 1],
    ["keys", 7, 1],
    ["text", 7, 1],
  ] as const)("puts %s with %i places in %i columns", (style, places, columns) => {
    expect(columnsOf(style, places)).toBe(columns);
  });
});

describe("marksOf", () => {
  it.each([
    [0, 0, 0],
    [1, 1, 0],
    [3, 3, 0],
    [4, 2, 2],
    [7, 2, 5],
  ])("draws %i other profiles as %i marks and %i more", (others, drawn, more) => {
    const rows = others === 0 ? [] : rowsOf([withProfiles(others)]);
    const marks = marksOf(rows);
    expect(marks.drawn).toEqual(rows.slice(0, drawn));
    expect(marks.more).toBe(more);
  });
});

describe("sampleRows", () => {
  it("draws three browsers with keys, one of them with the profile it is given", () => {
    expect(sampleRows("Oficina").map((row) => [row.said, row.key])).toEqual([
      ["Firefox", "1"],
      ["Chrome · Oficina", "2"],
      ["Edge", "3"],
    ]);
  });
});
