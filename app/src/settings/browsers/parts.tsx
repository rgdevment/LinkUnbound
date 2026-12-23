import type { ReactNode, Ref } from "react";
import { useWords } from "../../i18n";
import { IconButton, Text } from "../parts";
import type { BrowserView } from "./types";

export function Icon({ browser }: { browser: BrowserView }) {
  if (browser.icon) return <img src={browser.icon} alt="" className="h-[18px] w-[18px] shrink-0" />;
  return (
    <svg
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.7"
      className="h-[18px] w-[18px] shrink-0 text-mut"
      aria-hidden="true"
    >
      <rect x="3" y="4" width="18" height="16" rx="3" />
      <path d="M3 9h18" />
    </svg>
  );
}

const POINTS = { left: "m15 6-6 6 6 6", right: "m9 6 6 6-6 6" } as const;

export function Chevron({ to }: { to: keyof typeof POINTS }) {
  return (
    <svg
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="2"
      strokeLinecap="round"
      strokeLinejoin="round"
      className="h-4 w-4 shrink-0"
      aria-hidden="true"
    >
      <path d={POINTS[to]} />
    </svg>
  );
}

/// The one title of the screen, with the way back when it has one and what acts on all of it.
export function Head({
  title,
  onBack,
  back,
  children,
}: {
  title: string;
  onBack?: () => void;
  back?: Ref<HTMLButtonElement>;
  children: ReactNode;
}) {
  const t = useWords();
  return (
    <div className="flex items-center gap-2">
      {onBack && (
        <IconButton ref={back} aria-label={t("browserBack")} onClick={onBack} className="-ml-1.5">
          <Chevron to="left" />
        </IconButton>
      )}
      <Text as="h1" kind="headline" className="min-w-0 flex-1 truncate" title={title}>
        {title}
      </Text>
      {children}
    </div>
  );
}
