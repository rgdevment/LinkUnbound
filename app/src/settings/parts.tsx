import {
  type ComponentProps,
  type HTMLAttributes,
  type KeyboardEvent,
  type ReactNode,
  useLayoutEffect,
  useRef,
} from "react";
import { type Key, useWords } from "../i18n";
import { bare } from "./focus";
import Glyph from "./rules/Glyph";

/// The top of a page: the way back if there is one, its title, what acts on the whole page and a
/// note. The title is where focus.ts leaves the focus once whatever held it is gone.
export function PageHead({
  title,
  note,
  back,
  children,
}: {
  title: string;
  note?: string;
  /// The label says where it leads, since what is drawn is only an arrow.
  back?: { label: string; onBack: () => void };
  children?: ReactNode;
}) {
  return (
    <div className="flex flex-col gap-0.5">
      <div className="flex min-h-[34px] flex-wrap items-center gap-2">
        {back && (
          <IconButton aria-label={back.label} title={back.label} onClick={back.onBack}>
            <Glyph name="back" size={16} />
          </IconButton>
        )}
        <Text as="h1" kind="headline" tabIndex={-1} className="min-w-0 grow basis-40 wrap-anywhere">
          {title}
        </Text>
        {children}
      </div>
      {note && <Text kind="note">{note}</Text>}
    </div>
  );
}

export function Section({
  title,
  aside,
  children,
}: {
  title: string;
  /// What acts on the whole section, beside its title.
  aside?: ReactNode;
  children: ReactNode;
}) {
  return (
    <section className="flex flex-col gap-2">
      <div className="flex flex-wrap items-center gap-2">
        <h2 className="flex-1 text-sm font-semibold text-mut">{title}</h2>
        {aside}
      </div>
      {children}
    </section>
  );
}

/// A card clips what it holds; one whose rows open a menu is drawn open.
export function Card({ open, children }: { open?: boolean; children: ReactNode }) {
  return (
    <div
      className={`rounded-card border border-hair bg-card contrast:border-edge ${open ? "" : "overflow-hidden"}`}
    >
      {children}
    </div>
  );
}

const TEXT_KINDS = {
  display: "text-xl font-semibold",
  headline: "text-lg font-semibold",
  title: "text-md font-medium",
  code: "font-mono text-md font-medium",
  text: "text-sm text-ink2",
  note: "text-sm text-mut",
  data: "font-mono text-xs text-mut",
  good: "text-sm text-good",
  caution: "text-sm text-caution",
  problem: "text-sm text-danger",
} as const;

export function Text({
  kind,
  as: As = "p",
  className = "",
  ...rest
}: HTMLAttributes<HTMLElement> & {
  kind: keyof typeof TEXT_KINDS;
  as?: "p" | "span" | "div" | "li" | "legend" | "h1" | "h2" | "h3" | "dt" | "dd" | "code" | "pre";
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

export function Problem({ role, children }: { role?: "alert"; children: ReactNode }) {
  return (
    <p role={role} className="rounded-ctl bg-danger/10 px-3 py-2 text-sm text-danger">
      {children}
    </p>
  );
}

export function Success({ role, children }: { role?: "status"; children: ReactNode }) {
  return (
    <p role={role} className="rounded-ctl bg-good-soft px-3 py-2 text-sm wrap-anywhere text-good">
      {children}
    </p>
  );
}

/// A window over the page. The caller holds the focus inside it, through the ref.
export function Dialog({
  label,
  describedBy,
  role = "dialog",
  ref,
  children,
}: {
  label: string;
  /// The id of the text that says what is asked, read out with the label.
  describedBy?: string;
  /// An alertdialog asks before something that cannot be undone.
  role?: "dialog" | "alertdialog";
  ref: ComponentProps<"div">["ref"];
  children: ReactNode;
}) {
  return (
    <div className="fixed inset-0 z-50 grid place-items-center bg-black/40 p-6">
      <section
        ref={ref}
        {...{ role, "aria-modal": true }}
        aria-label={label}
        aria-describedby={describedBy}
        className="w-full max-w-md rounded-card border border-hair bg-panel p-6 shadow-xl contrast:border-edge"
      >
        {children}
      </section>
    </div>
  );
}

/// What was just done, said at the foot of the window over the page.
export function Toast({
  title,
  note,
  className = "",
  children,
  ...rest
}: Omit<ComponentProps<"section">, "title"> & { title: string; note?: string }) {
  return (
    <section
      aria-label={title}
      className={`flex items-center gap-3 rounded-card bg-ink py-2.5 pr-2.5 pl-3.5 text-panel shadow-lg ${className}`}
      {...rest}
    >
      <div className="min-w-0 flex-1 wrap-anywhere">
        <Text as="div" kind="title" className="line-clamp-4">
          {title}
        </Text>
        {note && <small className="mt-px block text-sm">{note}</small>}
      </div>
      {children}
    </section>
  );
}

export type Refusal = { id: string; said: string };

/// A refusal takes the place of the note. The control stays where it was: its row keeps the height
/// of the title and the note, and what the refusal needs beyond that grows under it.
export function Line({
  title,
  note,
  refusal,
  children,
}: {
  title: string;
  note?: string;
  refusal?: Refusal;
  children?: ReactNode;
}) {
  const row = useRef<HTMLDivElement>(null);
  const said = refusal?.said;
  // At once and only as far as it takes: one that already fits scrolls nothing.
  useLayoutEffect(() => {
    if (said) row.current?.scrollIntoView?.({ block: "nearest" });
  }, [said]);
  const name = <Text kind="title">{title}</Text>;
  const more = note && (
    <Text kind="note" className="mt-px">
      {note}
    </Text>
  );
  return (
    <div
      ref={row}
      className={`grid min-h-[52px] grid-cols-[minmax(0,1fr)_auto] items-center gap-x-3 border-hair px-3.5 py-[11px] not-first:border-t ${
        refusal ? "grid-rows-[auto_1fr]" : ""
      }`}
    >
      {refusal && (
        <div aria-hidden="true" className="invisible col-start-1 row-start-1 min-h-[30px]">
          {name}
          {more}
        </div>
      )}
      <div className={`col-start-1 row-start-1 ${refusal ? "row-span-2 self-start" : ""}`}>
        {name}
        {refusal ? (
          // Keyed, or the note would turn into the alert in place and might not be read out.
          <Text
            key="refusal"
            kind="problem"
            role="alert"
            id={refusal.id}
            className="mt-px wrap-anywhere"
          >
            {refusal.said}
          </Text>
        ) : (
          more
        )}
      </div>
      <div className="col-start-2 row-start-1 flex items-center gap-3">{children}</div>
    </div>
  );
}

const LANDS = {
  before: "shadow-[inset_0_2px_0_var(--brand)]",
  after: "shadow-[inset_0_-2px_0_var(--brand)]",
} as const;

/// A row of a list the person puts in order: a line shows where the one carried would land.
export function SortedRow({
  carried,
  lands,
  className = "",
  ...rest
}: ComponentProps<"li"> & { carried?: boolean; lands?: keyof typeof LANDS }) {
  return (
    <li
      data-lands={lands}
      className={`flex min-h-[52px] cursor-grab items-center gap-3 border-hair px-3.5 py-[11px] transition-[opacity,box-shadow] duration-150 not-first:border-t active:cursor-grabbing ${
        carried ? "opacity-40" : ""
      } ${lands ? LANDS[lands] : ""} ${className}`}
      {...rest}
    />
  );
}

const BUTTON_KINDS = {
  plain: "border-edge bg-card text-ink enabled:hover:bg-fill-h",
  primary: "border-transparent bg-brand font-semibold text-brand-ink enabled:hover:brightness-110",
  ghost:
    "border-transparent bg-transparent text-brand enabled:hover:bg-fill-h enabled:hover:text-ink",
  danger: "border-transparent bg-transparent text-danger enabled:hover:bg-danger/10",
  destroy: "border-transparent bg-danger font-semibold text-brand-ink enabled:hover:brightness-110",
  /// On a Toast, whose ground is the ink.
  over: "border-current bg-transparent font-semibold text-panel enabled:hover:bg-panel/15",
} as const;

/// One that waits for an answer takes `aria-disabled`: it looks off and does nothing, but keeps the
/// focus, which `disabled` would drop.
export function Button({
  kind = "plain",
  small,
  wrap,
  className = "",
  type = "button",
  onClick,
  ...rest
}: ComponentProps<"button"> & {
  kind?: keyof typeof BUTTON_KINDS;
  small?: boolean;
  /// For words that may need a second line, as in the side bar.
  wrap?: boolean;
}) {
  return (
    <button
      type={type}
      className={`inline-flex items-center gap-1.5 rounded-btn border transition disabled:opacity-40 aria-disabled:pointer-events-none aria-disabled:opacity-40 enabled:cursor-pointer ${
        wrap ? "text-left" : "shrink-0 justify-center whitespace-nowrap"
      } ${
        small ? "px-[9px] py-1 text-sm" : "px-3 py-1.5 text-md"
      } ${BUTTON_KINDS[kind]} ${className}`}
      onClick={(event) => {
        const off = rest["aria-disabled"];
        if (off === true || off === "true") event.preventDefault();
        else onClick?.(event);
      }}
      {...rest}
    />
  );
}

/// A button that is only a drawing: its label is for whoever cannot see it.
export function IconButton({ className = "", type = "button", ...rest }: ComponentProps<"button">) {
  return (
    <button
      type={type}
      className={`grid size-6 shrink-0 place-items-center rounded-btn text-sm text-mut transition enabled:hover:bg-fill-h enabled:hover:text-ink disabled:opacity-25 enabled:cursor-pointer ${className}`}
      {...rest}
    />
  );
}

/// A choice that stays pressed, alone or among others that filter the same list.
export function Pill({
  on,
  className = "",
  type = "button",
  ...rest
}: ComponentProps<"button"> & { on: boolean }) {
  return (
    <button
      type={type}
      aria-pressed={on}
      className={`inline-flex max-w-full items-center gap-1.5 rounded-full border px-2.5 py-0.5 text-sm transition ${
        on
          ? "border-brand bg-brand-soft font-semibold text-ink"
          : "border-hair text-ink2 enabled:hover:bg-fill-h contrast:border-edge"
      } enabled:cursor-pointer ${className}`}
      {...rest}
    />
  );
}

/// A whole card that is one button.
export function CardButton({ className = "", type = "button", ...rest }: ComponentProps<"button">) {
  return (
    <button
      type={type}
      className={`flex items-center gap-2.5 rounded-card border border-hair bg-card px-3 py-2.5 text-left transition enabled:hover:bg-fill-h contrast:border-edge enabled:cursor-pointer ${className}`}
      {...rest}
    />
  );
}

export function NavItem({
  on,
  className = "",
  type = "button",
  ...rest
}: ComponentProps<"button"> & { on: boolean }) {
  return (
    <button
      type={type}
      className={`flex items-center gap-2.5 rounded-btn px-2.5 py-[7px] text-left text-md transition ${
        on ? "bg-brand-soft font-semibold text-ink" : "text-mut hover:bg-fill-h hover:text-ink"
      } enabled:cursor-pointer ${className}`}
      {...rest}
    />
  );
}

const INPUT_LOOKS = {
  framed: "px-2.5 py-1.5",
  keyed: "h-7 w-9 shrink-0 px-0 text-center font-mono uppercase",
} as const;

/// Where a word is typed; keyed, the one letter or number that opens a browser.
export function Input({
  look = "framed",
  wrong,
  className = "",
  ...rest
}: ComponentProps<"input"> & { look?: keyof typeof INPUT_LOOKS; wrong?: boolean }) {
  return (
    <input
      className={`min-w-0 rounded-ctl border bg-transparent text-sm text-ink placeholder:text-mut read-only:opacity-60 disabled:opacity-40 ${
        INPUT_LOOKS[look]
      } ${wrong ? "border-danger" : "border-edge"} ${className}`}
      {...rest}
    />
  );
}

/// An input inside a Framed box, which draws the edge and the focus ring for it.
export function BareInput({ className = "", ...rest }: ComponentProps<"input">) {
  return (
    <input
      data-ring="frame"
      className={`min-w-0 flex-1 bg-transparent text-sm text-ink placeholder:text-mut [&::-webkit-search-cancel-button]:appearance-none ${className}`}
      {...rest}
    />
  );
}

/// The edge around a BareInput and what goes beside it.
export function Framed({ children }: { children: ReactNode }) {
  return (
    // biome-ignore lint/a11y/noLabelWithoutControl: the BareInput it holds is its control
    <label className="flex min-w-0 items-center gap-2 rounded-ctl border border-edge px-2.5 py-1.5">
      {children}
    </label>
  );
}

export function Select({ className = "", ...rest }: ComponentProps<"select">) {
  return (
    <select
      className={`shrink-0 rounded-ctl border border-edge bg-card px-2.5 py-1.5 text-sm text-ink ${className}`}
      {...rest}
    />
  );
}

/// What opens a Menu: a select that can hold an icon. Quiet, it shows its edge only when reached.
export function Opener({
  quiet,
  className = "",
  type = "button",
  ...rest
}: ComponentProps<"button"> & { quiet?: boolean }) {
  return (
    <button
      type={type}
      aria-haspopup="listbox"
      className={`flex items-center rounded-ctl border text-left text-sm text-ink disabled:opacity-40 ${
        quiet
          ? "max-w-full gap-1.5 border-transparent px-1.5 py-0.5 group-hover:border-hair hover:border-hair"
          : "min-w-[200px] gap-2 border-edge px-2.5 py-1.5 enabled:hover:border-mut"
      } enabled:cursor-pointer ${className}`}
      {...rest}
    />
  );
}

/// The list an Opener or an Input drops, over whatever is under it.
export function Menu({ className = "", ...rest }: ComponentProps<"div">) {
  return (
    <div
      className={`z-20 rounded-card border border-hair bg-panel p-1 shadow-lg contrast:border-edge ${className}`}
      {...rest}
    />
  );
}

export function Option({
  lit,
  off,
  chosen,
  className = "",
  ...rest
}: ComponentProps<"div"> & { lit: boolean; off?: boolean; chosen?: boolean }) {
  return (
    <div
      role="option"
      tabIndex={-1}
      aria-selected={chosen === true}
      aria-disabled={off || undefined}
      data-lit={lit || undefined}
      className={`flex cursor-default items-center gap-2 rounded-ctl px-2 py-1.5 text-sm text-ink ${
        lit ? "bg-brand-soft" : ""
      } ${chosen ? "font-semibold" : ""} ${off ? "opacity-50" : ""} ${className}`}
      {...rest}
    />
  );
}

/// One of a MenuButton's menu. The one with the focus is the one lit, by the arrows or the mouse.
export function MenuRow({
  chosen,
  className = "",
  type = "button",
  ...rest
}: ComponentProps<"button"> & {
  /// Left out where picking it does something, rather than choosing among the rest.
  chosen?: boolean;
}) {
  return (
    <button
      type={type}
      {...(chosen === undefined
        ? { role: "menuitem" }
        : { role: "menuitemradio", "aria-checked": chosen })}
      tabIndex={-1}
      data-ring="inside"
      className={`flex w-full items-center gap-2 rounded-ctl px-2 py-1.5 text-left text-sm text-ink focus:bg-brand-soft enabled:cursor-pointer disabled:opacity-50 ${
        chosen ? "font-semibold" : ""
      } ${className}`}
      {...rest}
    />
  );
}

export function Kbd({ title, children }: { title?: string; children: ReactNode }) {
  return (
    <kbd
      title={title}
      className="inline-grid h-5 min-w-5 shrink-0 place-items-center rounded-key bg-key-bg px-[5px] text-xs font-semibold text-key-ink shadow-[inset_0_-1px_0_var(--hair)]"
    >
      {children}
    </kbd>
  );
}

/// The words of a text that count the most.
export function Strong({ children }: { children: ReactNode }) {
  return <strong className="font-semibold">{children}</strong>;
}

/// The piece of a text that a search found.
export function Match({ children }: { children: ReactNode }) {
  return <mark className="rounded-key bg-brand-soft text-ink">{children}</mark>;
}

export function Progress({ far, label }: { far: number; label: string }) {
  return (
    <div
      role="progressbar"
      aria-label={label}
      aria-valuenow={far}
      aria-valuemin={0}
      aria-valuemax={100}
      className="mt-1.5 h-1 overflow-hidden rounded-full bg-edge"
    >
      <span
        className="block h-full rounded-full bg-brand transition-[width]"
        style={{ width: `${far}%` }}
      />
    </div>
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
      className={`inline-flex shrink-0 items-center gap-1 rounded-full px-2 py-0.5 text-xs font-semibold whitespace-nowrap ${TAG_TONES[tone]}`}
    >
      {children}
    </span>
  );
}

export function Switch({
  on,
  disabled,
  label,
  describedBy,
  onChange,
}: {
  on: boolean;
  disabled?: boolean;
  label: string;
  describedBy?: string;
  onChange: (next: boolean) => void;
}) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={on}
      aria-label={label}
      aria-describedby={describedBy}
      disabled={disabled}
      onClick={() => onChange(!on)}
      className={`relative h-5 w-9 shrink-0 rounded-full transition enabled:cursor-pointer enabled:hover:ring-4 enabled:hover:ring-brand/20 disabled:opacity-40 ${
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
  wrap,
  onPick,
}: {
  options: { id: T; label: Key }[];
  value: T;
  label: string;
  disabled?: boolean;
  /// For more options than one line holds.
  wrap?: boolean;
  onPick: (next: T) => void;
}) {
  const t = useWords();
  // One stop of Tab, and the arrows inside, is what radios do on their own; the two ends are not.
  const toEnd = (event: KeyboardEvent<HTMLInputElement>) => {
    if (!bare(event) || !["Home", "End"].includes(event.key)) return;
    event.preventDefault();
    const at = event.key === "Home" ? 0 : options.length - 1;
    const radios = event.currentTarget.closest("fieldset")?.querySelectorAll("input");
    radios?.[at]?.focus();
    if (options[at].id !== value) onPick(options[at].id);
  };
  return (
    // Relative, so the hidden radios scroll with the page instead of stretching the window.
    <fieldset
      disabled={disabled}
      className={`relative flex gap-0.5 rounded-[calc(var(--r-ctl)+3px)] bg-track p-[3px] disabled:opacity-40 ${wrap ? "min-w-0 flex-wrap" : "shrink-0"}`}
    >
      <legend className="sr-only">{label}</legend>
      {options.map((o) => {
        const chosen = o.id === value;
        return (
          <label key={o.id} className="contents">
            <input
              type="radio"
              name={label}
              value={o.id}
              data-ring="next"
              className="sr-only"
              checked={chosen}
              onChange={() => onPick(o.id)}
              onKeyDown={toEnd}
            />
            <span
              className={`rounded-ctl px-[11px] py-[5px] text-sm whitespace-nowrap transition ${
                chosen
                  ? "bg-thumb font-semibold text-ink shadow-[0_1px_2px_rgb(0_0_0/0.18)] contrast:ring-1 contrast:ring-edge"
                  : "text-mut"
              } ${disabled || chosen ? "" : "cursor-pointer hover:text-ink"}`}
            >
              {t(o.label)}
            </span>
          </label>
        );
      })}
    </fieldset>
  );
}
