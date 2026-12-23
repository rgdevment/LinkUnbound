import { type RefObject, useEffect, useRef, useState } from "react";

const REACHABLE = [
  "button:not(:disabled)",
  "input:not(:disabled)",
  "select:not(:disabled)",
  "textarea:not(:disabled)",
  "summary",
  "a[href]",
  '[tabindex]:not([tabindex="-1"])',
].join(",");

export function reachable(box: ParentNode): HTMLElement[] {
  return [...box.querySelectorAll<HTMLElement>(REACHABLE)];
}

export function buttonsIn(box: ParentNode | null): HTMLElement[] {
  return [...(box?.querySelectorAll<HTMLElement>("button:not(:disabled)") ?? [])];
}

const rowsIn = (box: ParentNode) => [...box.querySelectorAll<HTMLElement>("[data-row]")];

/// Where focus is, kept so a place near it can be found once that element is gone. A row says who
/// it is with `data-row`, and what repeats in every row, as its delete button, with `data-part`.
export type Spot = {
  at: HTMLElement;
  row: string | null;
  part: string | null;
  /// The rows of the same list, nearest first: the ones below, then the ones above.
  near: string[];
};

export function spotOf(at: Element | null): Spot | null {
  if (!(at instanceof HTMLElement) || at === document.body) return null;
  const row = at.closest<HTMLElement>("[data-row]");
  const rows = row ? rowsIn(row.closest("[data-rows]") ?? document) : [];
  const here = row ? rows.indexOf(row) : -1;
  const near = [...rows.slice(here + 1), ...rows.slice(0, Math.max(here, 0)).reverse()];
  return {
    at,
    row: row?.dataset.row ?? null,
    part: at.closest<HTMLElement>("[data-part]")?.dataset.part ?? null,
    near: near.map((one) => one.dataset.row ?? ""),
  };
}

function inRow(id: string, part: string | null): HTMLElement[] {
  const row = rowsIn(document).find((one) => one.dataset.row === id);
  if (!row) return [];
  const all = reachable(row);
  return [...all.filter((one) => part !== null && one.dataset.part === part), ...all];
}

/// A disabled or hidden element refuses focus without a word, so what counts is where it ended.
export function focusFirst(places: (HTMLElement | null | undefined)[]): boolean {
  return places.some((place) => {
    if (!place?.isConnected) return false;
    place.focus();
    return document.activeElement === place;
  });
}

export function focusTitle(): boolean {
  const title = document.querySelector<HTMLElement>("main h1, main h2");
  if (!title) return false;
  if (!title.hasAttribute("tabindex")) title.tabIndex = -1;
  // WebKit focuses no button that is clicked, so a dialog opened that way ends here, page unmoved.
  title.focus({ preventScroll: true });
  return document.activeElement === title;
}

/// Back to the same element, to the same part of its row, of the nearest row left, or the title.
export function returnTo(spot: Spot | null): boolean {
  if (!spot) return focusTitle();
  const rows = spot.row === null ? [] : [spot.row, ...spot.near];
  return focusFirst([spot.at, ...rows.flatMap((id) => inRow(id, spot.part))]) || focusTitle();
}

export function focusIsLost(): boolean {
  const at = document.activeElement;
  return at === null || at === document.body;
}

/// For what opens over the page: once it closes, focus goes back to where it was, unless the
/// person or the page already took it somewhere else.
export function useFocusBack() {
  // Read while rendering: by the first effect, what opened may already hold the focus.
  const [came] = useState(() => spotOf(document.activeElement));
  useEffect(
    () => () => {
      if (focusIsLost()) returnTo(came);
    },
    [came],
  );
}

/// Keeps Tab inside a dialog, both ways, and gives Escape to it wherever focus is.
export function useTrap(box: RefObject<HTMLElement | null>, onEscape: () => void) {
  const leave = useRef(onEscape);
  leave.current = onEscape;
  useEffect(() => {
    const held = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        event.preventDefault();
        leave.current();
        return;
      }
      // Still held from opening the dialog, or from an answer that is on its way.
      if (event.key === "Enter" && event.repeat) event.preventDefault();
      if (event.key !== "Tab" || !box.current) return;
      const all = reachable(box.current);
      const at = document.activeElement;
      const outside = !box.current.contains(at);
      const edge = event.shiftKey ? all[0] : all.at(-1);
      if (at !== edge && !outside) return;
      event.preventDefault();
      focusFirst([event.shiftKey ? all.at(-1) : all[0]]);
    };
    // A click on nothing would take focus out of the dialog.
    const clicked = (event: MouseEvent) => {
      if (!(event.target instanceof Element && event.target.closest(REACHABLE)))
        event.preventDefault();
    };
    document.addEventListener("keydown", held);
    document.addEventListener("mousedown", clicked);
    return () => {
      document.removeEventListener("keydown", held);
      document.removeEventListener("mousedown", clicked);
    };
  }, [box]);
}

type Keys = {
  key: string;
  ctrlKey: boolean;
  altKey: boolean;
  metaKey: boolean;
  shiftKey: boolean;
};

export const bare = (event: Keys) =>
  !(event.ctrlKey || event.altKey || event.metaKey || event.shiftKey);

/// The one the arrows, Home or End lead to, going round at the ends; null for any other key.
export function steered<T>(event: Keys, all: T[], from: number): T | null {
  if (!bare(event) || all.length === 0) return null;
  const last = all.length - 1;
  switch (event.key) {
    case "ArrowDown":
      return all[from >= last ? 0 : from + 1];
    case "ArrowUp":
      return all[from <= 0 ? last : from - 1];
    case "Home":
      return all[0];
    case "End":
      return all[last];
    default:
      return null;
  }
}
