import { act } from "@testing-library/react";

const told = new Map<string, Set<() => void>>();

/// Stands in for `@tauri-apps/api/event`: what the page hears from its own window.
export const events = {
  listen: (name: string, tell: () => void) => {
    const all = told.get(name) ?? new Set();
    told.set(name, all.add(tell));
    return Promise.resolve(() => void all.delete(tell));
  },
};

/// The window comes to the front and the page is told no `focus`, as from the macOS Dock.
export async function comeBackByTheDock() {
  await act(async () => {
    for (const name of ["tauri://blur", "tauri://focus"]) {
      for (const tell of [...(told.get(name) ?? [])]) tell();
    }
  });
}
