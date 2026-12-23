import type { KeyboardEvent } from "react";

/// For what takes the focus while Enter may still be down: its repeat would press it.
export function ignoreHeldEnter(event: KeyboardEvent) {
  if (event.key === "Enter" && event.repeat) event.preventDefault();
}
