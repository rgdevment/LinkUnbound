import type { BrowserView } from "./browsers/types";
import type { PickerStyle } from "./look";

/// One destination of the picker, named as `Listed` in `crates/linkunbound-shell/src/row.rs`.
export type Row = {
  id: string;
  title: string;
  under: string;
  /// What the sentence at the foot calls it.
  said: string;
  profile: { name: string; initial: string; color: string; picture: string | null } | null;
  icon: string | null;
  key: string;
  first: boolean;
  alone: boolean;
};

/// A card or a line: the row it opens with, and the browser's other profiles offered beside it.
export type Place = { own: Row; others: Row[]; tall: boolean };

type Listed = Pick<BrowserView, "id" | "short" | "hidden" | "icon" | "shown_keys" | "profiles">;

export function rowsOf(browsers: readonly Listed[]): Row[] {
  const shown = browsers
    .map((browser) => ({ browser, profiles: browser.profiles.filter((one) => !one.hidden) }))
    .filter(({ browser, profiles }) => {
      return !browser.hidden && (profiles.length > 0 || browser.profiles.length === 0);
    });
  const alone = shown.length === 1;
  return shown.flatMap(({ browser, profiles }): Row[] => {
    const { id, short, icon } = browser;
    if (profiles.length === 0) {
      const key = browser.shown_keys[""] ?? "";
      return [
        { id, title: short, under: "", said: short, profile: null, icon, key, first: true, alone },
      ];
    }
    return profiles.map((profile, at) => ({
      id: `${id} ${profile.id}`,
      title: alone ? profile.name : short,
      under: alone ? short : profile.name,
      said: `${short} · ${profile.name}`,
      profile,
      icon,
      key: profile.key ?? "",
      first: at === 0,
      alone,
    }));
  });
}

/// What the preview shows while there is no browser of the person's to draw.
export function sampleRows(work: string): Row[] {
  return ["Firefox", "Chrome", "Edge"].map((short, at) => {
    const profile =
      at === 1 ? { name: work, initial: work.charAt(0), color: "#3b74f2", picture: null } : null;
    return {
      id: short,
      title: short,
      under: profile?.name ?? "",
      said: profile ? `${short} · ${profile.name}` : short,
      profile,
      icon: null,
      key: `${at + 1}`,
      first: true,
      alone: false,
    };
  });
}

/// How many cards go side by side; the other looks draw one line under another.
export function columnsOf(style: PickerStyle, places: number): number {
  if (style === "bear") return 3;
  return style === "sheet" ? Math.min(Math.max(places, 1), 4) : 1;
}

/// The lines the picker shows before it scrolls. Compact has a single one, however long.
const LINES: Record<PickerStyle, number> = {
  bear: 4,
  classic: 9,
  sheet: 3,
  compact: Number.POSITIVE_INFINITY,
  keys: 9,
  text: 9,
};

/// As `groups.rs`: Keys and Compact give each profile its own place, and so does a lone browser.
export function placesOf(rows: readonly Row[], style: PickerStyle, wanted: boolean): Place[] {
  const together =
    wanted && style !== "keys" && style !== "compact" && !rows.some((row) => row.alone);
  const places: Place[] = [];
  for (const row of rows) {
    const last = places.at(-1);
    if (together && !row.first && last) last.others.push(row);
    else places.push({ own: row, others: [], tall: false });
  }
  const columns = columnsOf(style, places.length);
  const line = (at: number) => Math.floor(at / columns);
  return places
    .map((place, at) => ({
      ...place,
      tall: places.some((other, its) => line(its) === line(at) && other.others.length > 0),
    }))
    .slice(0, LINES[style] * columns);
}

/// The marks a place has room for; past three, two and «+N».
export function marksOf(others: readonly Row[]): { drawn: readonly Row[]; more: number } {
  const drawn = others.length <= 3 ? others : others.slice(0, 2);
  return { drawn, more: others.length - drawn.length };
}
