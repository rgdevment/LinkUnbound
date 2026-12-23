import { type FocusEvent, type ReactNode, useCallback, useLayoutEffect, useRef } from "react";
import { buttonsIn, steered } from "./focus";

/// A list of places where Tab stops once, on the one that is open; the arrows, Home and End walk
/// it, and Enter opens. The buttons can sit at any depth.
export default function OneStop({
  label,
  className,
  children,
}: {
  label: string;
  className?: string;
  children: ReactNode;
}) {
  const box = useRef<HTMLElement>(null);

  const stopAt = useCallback((asked: Element | null) => {
    const all = buttonsIn(box.current);
    const stop =
      all.find((one) => one === asked) ??
      all.find((one) => one.hasAttribute("aria-current")) ??
      all[0];
    for (const one of all) one.tabIndex = one === stop ? 0 : -1;
  }, []);

  useLayoutEffect(() => stopAt(document.activeElement));

  return (
    <nav
      ref={box}
      aria-label={label}
      className={className}
      onFocus={(event: FocusEvent) => stopAt(event.target)}
      onBlur={(event: FocusEvent) => {
        if (!event.currentTarget.contains(event.relatedTarget)) stopAt(null);
      }}
      onKeyDown={(event) => {
        const all = buttonsIn(event.currentTarget);
        const next = steered(event, all, all.indexOf(document.activeElement as HTMLElement));
        if (!next) return;
        event.preventDefault();
        next.focus();
      }}
    >
      {children}
    </nav>
  );
}
