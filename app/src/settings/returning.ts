import { listen } from "@tauri-apps/api/event";

/// The page and the window tell one return apart by a moment, in either order.
const ONE_RETURN = 500;

const noop = () => {};

/// Calls `back` once each time the person comes back to the window. On macOS the page hears no
/// focus on a return through the Dock until it is clicked, and only the window tells of it.
export function onReturn(back: () => void): () => void {
  let answered = Number.NEGATIVE_INFINITY;
  let here = false;
  const answer = () => {
    if (performance.now() - answered < ONE_RETURN) return;
    answered = performance.now();
    back();
  };
  const page = () => {
    if (!here) answer();
  };
  const heard = [
    listen("tauri://focus", () => {
      here = true;
      answer();
    }),
    listen("tauri://blur", () => {
      here = false;
    }),
  ];
  for (const one of heard) one.catch(noop);
  window.addEventListener("focus", page);
  return () => {
    window.removeEventListener("focus", page);
    for (const one of heard) one.then((stop) => stop()).catch(noop);
  };
}
