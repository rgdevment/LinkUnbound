import { type FocusEvent, type ReactNode, useLayoutEffect, useRef } from "react";
import { focusIsLost, returnTo, type Spot, spotOf } from "./focus";

/// Around a list whose rows come and go: when the row holding focus leaves, focus goes to the
/// nearest one left, or to the page's title. Rows say who they are with `data-row`.
export default function KeepFocus({ children }: { children: ReactNode }) {
  const last = useRef<Spot | null>(null);

  useLayoutEffect(() => {
    if (!last.current || last.current.at.isConnected || !focusIsLost()) return;
    const was = last.current;
    last.current = null;
    returnTo(was);
  });

  return (
    // biome-ignore lint/a11y/noStaticElementInteractions: it only hears where the focus of its rows is
    <div
      data-rows=""
      className="contents"
      onFocus={(event: FocusEvent) => {
        // A menu opened from a row is drawn elsewhere, and looks after its own focus.
        if (event.currentTarget.contains(event.target)) last.current = spotOf(event.target);
      }}
      // React stays quiet about a blur caused by its own removals, so one it tells is the person's.
      onBlur={(event: FocusEvent) => {
        if (document.activeElement !== event.target) last.current = null;
      }}
    >
      {children}
    </div>
  );
}
