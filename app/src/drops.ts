const typesIn = (target: EventTarget | null) =>
  target instanceof HTMLInputElement || target instanceof HTMLTextAreaElement;

/// A file or a link let go over the window is not for it. A link still lands in a field as text,
/// and what the page carries itself, a row it moves or an icon on it, is left alone.
export function isStray(e: DragEvent, carriedHere = false): boolean {
  if (carriedHere) return false;
  const kinds = e.dataTransfer?.types ?? [];
  return kinds.includes("Files") || (kinds.includes("text/uri-list") && !typesIn(e.target));
}

export function turnStrayDropsAway(on: Window = window) {
  let carriedHere = false;
  const turnAway = (e: DragEvent) => {
    if (!isStray(e, carriedHere)) return;
    e.preventDefault();
    if (e.dataTransfer) e.dataTransfer.dropEffect = "none";
  };
  on.addEventListener("dragstart", () => {
    carriedHere = true;
  });
  on.addEventListener("dragend", () => {
    carriedHere = false;
  });
  on.addEventListener("dragover", turnAway);
  on.addEventListener("drop", turnAway);
}
