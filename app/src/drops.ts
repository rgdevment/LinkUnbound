const typesIn = (target: EventTarget | null) =>
  target instanceof HTMLInputElement || target instanceof HTMLTextAreaElement;

/// A file or a link let go over the window is not for it. A link still lands in a field as text,
/// and what the page carries itself, plain text, is left alone.
export function isStray(e: DragEvent): boolean {
  const kinds = e.dataTransfer?.types ?? [];
  return kinds.includes("Files") || (kinds.includes("text/uri-list") && !typesIn(e.target));
}

function turnAway(e: DragEvent) {
  if (!isStray(e)) return;
  e.preventDefault();
  if (e.dataTransfer) e.dataTransfer.dropEffect = "none";
}

export function turnStrayDropsAway(on: Window = window) {
  on.addEventListener("dragover", turnAway);
  on.addEventListener("drop", turnAway);
}
