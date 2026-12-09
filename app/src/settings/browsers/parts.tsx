import type { BrowserView } from "./types";

export const GHOST =
  "grid h-6 w-6 shrink-0 place-items-center rounded text-muted hover:bg-black/[0.06] disabled:opacity-25 dark:hover:bg-white/[0.08]";

export function Icon({ browser }: { browser: BrowserView }) {
  if (browser.icon) return <img src={browser.icon} alt="" className="h-[18px] w-[18px] shrink-0" />;
  return (
    <svg
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.7"
      className="h-[18px] w-[18px] shrink-0 text-muted"
      aria-hidden="true"
    >
      <rect x="3" y="4" width="18" height="16" rx="3" />
      <path d="M3 9h18" />
    </svg>
  );
}
