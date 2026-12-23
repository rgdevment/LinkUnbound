import type { ButtonHTMLAttributes, HTMLAttributes, ReactNode } from "react";
import { type Key, useWords } from "../i18n";

export function Section({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section className="flex flex-col gap-2">
      <h2 className="text-sm font-semibold text-mut">{title}</h2>
      {children}
    </section>
  );
}

export function Card({ children }: { children: ReactNode }) {
  return (
    <div className="overflow-hidden rounded-card border border-hair bg-card contrast:border-edge">
      {children}
    </div>
  );
}

const TEXT_KINDS = {
  headline: "text-lg font-semibold",
  title: "text-md font-medium",
  code: "font-mono text-md font-medium",
  text: "text-sm text-ink2",
  note: "text-sm text-mut",
  data: "font-mono text-xs text-mut",
  good: "text-sm text-good",
  problem: "text-sm text-danger",
} as const;

export function Text({
  kind,
  as: As = "p",
  className = "",
  ...rest
}: HTMLAttributes<HTMLElement> & {
  kind: keyof typeof TEXT_KINDS;
  as?: "p" | "span" | "div" | "li" | "legend";
}) {
  return <As className={`${TEXT_KINDS[kind]} ${className}`} {...rest} />;
}

/// Something is wrong and the person can put it right from here.
export function Notice({ title, children }: { title: string; children: ReactNode }) {
  return (
    <div className="rounded-card border border-caution/30 bg-caution-soft p-3.5">
      <p className="text-md font-semibold text-caution">{title}</p>
      {children}
    </div>
  );
}

export function Problem({ children }: { children: ReactNode }) {
  return <p className="rounded-ctl bg-danger/10 px-3 py-2 text-sm text-danger">{children}</p>;
}

export function Line({
  title,
  note,
  children,
}: {
  title: string;
  note?: string;
  children?: ReactNode;
}) {
  return (
    <div className="flex min-h-[52px] items-center gap-3 border-hair px-3.5 py-[11px] not-first:border-t">
      <div className="min-w-0 flex-1">
        <Text kind="title">{title}</Text>
        {note && (
          <Text kind="note" className="mt-px">
            {note}
          </Text>
        )}
      </div>
      {children}
    </div>
  );
}

const BUTTON_KINDS = {
  plain: "border-edge bg-card text-ink enabled:hover:bg-fill-h",
  primary: "border-transparent bg-brand font-semibold text-brand-ink enabled:hover:brightness-110",
  ghost: "border-transparent bg-transparent text-brand enabled:hover:bg-fill-h",
} as const;

export function Button({
  kind = "plain",
  small,
  className = "",
  type = "button",
  ...rest
}: ButtonHTMLAttributes<HTMLButtonElement> & {
  kind?: keyof typeof BUTTON_KINDS;
  small?: boolean;
}) {
  return (
    <button
      type={type}
      className={`shrink-0 rounded-btn border whitespace-nowrap transition focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-brand enabled:cursor-pointer disabled:opacity-40 ${
        small ? "px-[9px] py-1 text-sm" : "px-3 py-1.5 text-md"
      } ${BUTTON_KINDS[kind]} ${className}`}
      {...rest}
    />
  );
}

// No brand tone: brand text on brand-soft reads below 4.5:1 on the light theme.
const TAG_TONES = {
  plain: "bg-fill-h text-ink2",
  good: "bg-good-soft text-good",
  caution: "bg-caution-soft text-caution",
} as const;

export function Tag({
  tone = "plain",
  children,
}: {
  tone?: keyof typeof TAG_TONES;
  children: ReactNode;
}) {
  return (
    <span
      className={`shrink-0 rounded-full px-2 py-0.5 text-xs font-semibold whitespace-nowrap ${TAG_TONES[tone]}`}
    >
      {children}
    </span>
  );
}

export function Switch({
  on,
  disabled,
  label,
  onChange,
}: {
  on: boolean;
  disabled?: boolean;
  label: string;
  onChange: (next: boolean) => void;
}) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={on}
      aria-label={label}
      disabled={disabled}
      onClick={() => onChange(!on)}
      className={`relative h-5 w-9 shrink-0 rounded-full transition focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-brand enabled:cursor-pointer enabled:hover:ring-4 enabled:hover:ring-brand/20 disabled:opacity-40 ${
        on ? "bg-brand" : "bg-edge"
      }`}
    >
      <span
        className={`absolute top-[3px] block h-3.5 w-3.5 rounded-full transition-all ${
          on ? "left-[19px] bg-white shadow-[0_1px_2px_rgb(0_0_0/0.3)]" : "left-[3px] bg-mut"
        }`}
      />
    </button>
  );
}

export function Choice<T extends string>({
  options,
  value,
  label,
  disabled,
  onPick,
}: {
  options: { id: T; label: Key }[];
  value: T;
  label: string;
  disabled?: boolean;
  onPick: (next: T) => void;
}) {
  const t = useWords();
  return (
    // Relative, so the hidden radios scroll with the page instead of stretching the window.
    <fieldset
      disabled={disabled}
      className="relative flex shrink-0 gap-0.5 rounded-[calc(var(--r-ctl)+3px)] bg-track p-[3px] disabled:opacity-40"
    >
      <legend className="sr-only">{label}</legend>
      {options.map((o) => (
        <label key={o.id} className="contents">
          <input
            type="radio"
            name={label}
            className="peer sr-only"
            checked={o.id === value}
            onChange={() => onPick(o.id)}
          />
          <span
            className={`rounded-ctl px-[11px] py-[5px] text-sm whitespace-nowrap transition peer-focus-visible:outline-2 peer-focus-visible:outline-offset-1 peer-focus-visible:outline-brand ${
              o.id === value
                ? "bg-thumb font-semibold text-ink shadow-[0_1px_2px_rgb(0_0_0/0.18)] contrast:ring-1 contrast:ring-edge"
                : "text-mut"
            } ${disabled || o.id === value ? "" : "cursor-pointer hover:text-ink"}`}
          >
            {t(o.label)}
          </span>
        </label>
      ))}
    </fieldset>
  );
}
