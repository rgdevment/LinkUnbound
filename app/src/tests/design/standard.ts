/// What each role wears. The common components in settings/parts.tsx draw it, the views only name
/// it, and the check beside this file holds both to it.
export type Look = {
  size?: string;
  weight?: string;
  color?: string;
  font?: string;
  radius?: string;
  background?: string;
  border?: string;
  shadow?: string;
  padding?: string;
};

export type Row = {
  role: string;
  /// The component and the element inside it that draws the role.
  at: string;
  /// The kind, tone or condition that turns this row on; without one it always applies.
  when?: string;
  look: Look;
};

export const STANDARD: Row[] = [
  {
    role: "section title",
    at: "Section h2",
    look: { size: "text-sm", weight: "font-semibold", color: "text-mut" },
  },

  {
    role: "headline",
    at: "Text As",
    when: "headline",
    look: { size: "text-lg", weight: "font-semibold" },
  },
  {
    role: "row title",
    at: "Text As",
    when: "title",
    look: { size: "text-md", weight: "font-medium" },
  },
  {
    role: "row title in the fixed font",
    at: "Text As",
    when: "code",
    look: { size: "text-md", weight: "font-medium", font: "font-mono" },
  },
  { role: "text", at: "Text As", when: "text", look: { size: "text-sm", color: "text-ink2" } },
  { role: "note", at: "Text As", when: "note", look: { size: "text-sm", color: "text-mut" } },
  {
    role: "data",
    at: "Text As",
    when: "data",
    look: { size: "text-xs", color: "text-mut", font: "font-mono" },
  },
  { role: "good news", at: "Text As", when: "good", look: { size: "text-sm", color: "text-good" } },
  {
    role: "problem",
    at: "Text As",
    when: "problem",
    look: { size: "text-sm", color: "text-danger" },
  },

  {
    role: "notice",
    at: "Notice div",
    look: {
      radius: "rounded-card",
      background: "bg-caution-soft",
      border: "border border-caution/30",
      padding: "p-3.5",
    },
  },
  {
    role: "notice title",
    at: "Notice p",
    look: { size: "text-md", weight: "font-semibold", color: "text-caution" },
  },
  {
    role: "problem notice",
    at: "Problem p",
    look: {
      size: "text-sm",
      color: "text-danger",
      radius: "rounded-ctl",
      background: "bg-danger/10",
      padding: "px-3 py-2",
    },
  },

  {
    role: "card",
    at: "Card div",
    look: { radius: "rounded-card", background: "bg-card", border: "border border-hair" },
  },
  { role: "row", at: "Line div", look: { border: "border-hair", padding: "px-3.5 py-[11px]" } },

  { role: "button", at: "Button button", look: { radius: "rounded-btn" } },
  {
    role: "button",
    at: "Button button",
    when: "not small",
    look: { size: "text-md", padding: "px-3 py-1.5" },
  },
  {
    role: "small button",
    at: "Button button",
    when: "small",
    look: { size: "text-sm", padding: "px-[9px] py-1" },
  },
  {
    role: "plain button",
    at: "Button button",
    when: "plain",
    look: { color: "text-ink", background: "bg-card", border: "border border-edge" },
  },
  {
    role: "primary button",
    at: "Button button",
    when: "primary",
    look: {
      weight: "font-semibold",
      color: "text-brand-ink",
      background: "bg-brand",
      border: "border border-transparent",
    },
  },
  {
    role: "ghost button",
    at: "Button button",
    when: "ghost",
    look: {
      color: "text-brand",
      background: "bg-transparent",
      border: "border border-transparent",
    },
  },

  {
    role: "tag",
    at: "Tag span",
    look: {
      size: "text-xs",
      weight: "font-semibold",
      radius: "rounded-full",
      padding: "px-2 py-0.5",
    },
  },
  {
    role: "plain tag",
    at: "Tag span",
    when: "plain",
    look: { color: "text-ink2", background: "bg-fill-h" },
  },
  {
    role: "good tag",
    at: "Tag span",
    when: "good",
    look: { color: "text-good", background: "bg-good-soft" },
  },
  {
    role: "caution tag",
    at: "Tag span",
    when: "caution",
    look: { color: "text-caution", background: "bg-caution-soft" },
  },

  { role: "switch", at: "Switch button", look: { radius: "rounded-full" } },
  { role: "switch on", at: "Switch button", when: "on", look: { background: "bg-brand" } },
  { role: "switch off", at: "Switch button", when: "not on", look: { background: "bg-edge" } },
  { role: "switch thumb", at: "Switch span", look: { radius: "rounded-full" } },
  {
    role: "switch thumb on",
    at: "Switch span",
    when: "on",
    look: { background: "bg-white", shadow: "shadow-[0_1px_2px_rgb(0_0_0/0.3)]" },
  },
  { role: "switch thumb off", at: "Switch span", when: "not on", look: { background: "bg-mut" } },

  {
    role: "choice",
    at: "Choice fieldset",
    look: {
      radius: "rounded-[calc(var(--r-ctl)+3px)]",
      background: "bg-track",
      padding: "p-[3px]",
    },
  },
  {
    role: "option",
    at: "Choice span",
    look: { size: "text-sm", radius: "rounded-ctl", padding: "px-[11px] py-[5px]" },
  },
  {
    role: "chosen option",
    at: "Choice span",
    when: "o.id === value",
    look: {
      weight: "font-semibold",
      color: "text-ink",
      background: "bg-thumb",
      shadow: "shadow-[0_1px_2px_rgb(0_0_0/0.18)]",
    },
  },
  {
    role: "option not chosen",
    at: "Choice span",
    when: "not o.id === value",
    look: { color: "text-mut" },
  },
];

/// The texts a common component draws through Text, in order.
export const INSIDE: Record<string, string[]> = { Line: ["title", "note"] };

/// Names from before the redesign, still in the theme for the screens not covered yet.
export const RETIRED: Record<string, string> = {
  "ink-2": "ink2",
  muted: "mut",
  accent: "brand",
  "on-accent": "brand-ink",
};

export type Exception = {
  file: string;
  /// A piece of the opening tag that only the excused element has.
  tag: string;
  allows: string[];
  why: string;
};

/// Each one names exactly what it lets through, and the check fails once it is no longer needed.
export const EXCEPTIONS: Exception[] = [
  {
    file: "Defaults.tsx",
    tag: "h-11 w-11",
    allows: ["text-lg", "font-bold", "text-good", "text-caution", "text"],
    why: "a mark drawn with a letter, hidden from readers, not a text",
  },
  {
    file: "Defaults.tsx",
    tag: "h-[22px] w-[22px]",
    allows: ["text-xs", "font-bold", "text-brand"],
    why: "the number of a step, drawn as a mark",
  },
  {
    file: "Defaults.tsx",
    tag: "key={sofar}",
    allows: ["text"],
    why: "a piece of a path, inside the text that holds the whole of it",
  },
  {
    file: "Appearance.tsx",
    tag: "checked={chosen}",
    allows: ["<input>"],
    why: "the picker's looks are chosen from drawings, which Choice does not hold",
  },
  {
    file: "Appearance.tsx",
    tag: "peer-focus-visible:outline-brand",
    allows: ["box"],
    why: "the drawing's own frame, which shows the one chosen",
  },
];
