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
  effect?: string;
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
    role: "window title",
    at: "Text As",
    when: "display",
    look: { size: "text-xl", weight: "font-semibold" },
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
    role: "caution",
    at: "Text As",
    when: "caution",
    look: { size: "text-sm", color: "text-caution" },
  },
  {
    role: "problem",
    at: "Text As",
    when: "problem",
    look: { size: "text-sm", color: "text-danger" },
  },

  { role: "strong words", at: "Strong strong", look: { weight: "font-semibold" } },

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
    role: "success notice",
    at: "Success p",
    look: {
      size: "text-sm",
      color: "text-good",
      radius: "rounded-ctl",
      background: "bg-good-soft",
      padding: "px-3 py-2",
    },
  },

  {
    role: "dialog's backdrop",
    at: "Dialog div",
    look: { background: "bg-black/40", padding: "p-6" },
  },
  {
    role: "dialog",
    at: "Dialog section",
    look: {
      radius: "rounded-card",
      background: "bg-panel",
      border: "border border-hair",
      shadow: "shadow-xl",
      padding: "p-6",
    },
  },

  {
    role: "toast",
    at: "Toast section",
    look: {
      color: "text-panel",
      radius: "rounded-card",
      background: "bg-ink",
      shadow: "shadow-lg",
      padding: "py-2.5 pr-2.5 pl-3.5",
    },
  },
  { role: "toast's note", at: "Toast small", look: { size: "text-sm" } },

  {
    role: "card",
    at: "Card div",
    look: { radius: "rounded-card", background: "bg-card", border: "border border-hair" },
  },
  { role: "row", at: "Line div", look: { border: "border-hair", padding: "px-3.5 py-[11px]" } },

  {
    role: "sorted row",
    at: "SortedRow li",
    look: { border: "border-hair", padding: "px-3.5 py-[11px]" },
  },
  {
    role: "row being carried",
    at: "SortedRow li",
    when: "carried",
    look: { effect: "opacity-40" },
  },
  {
    role: "row it would land before",
    at: "SortedRow li",
    when: "before",
    look: { shadow: "shadow-[inset_0_2px_0_var(--brand)]" },
  },
  {
    role: "row it would land after",
    at: "SortedRow li",
    when: "after",
    look: { shadow: "shadow-[inset_0_-2px_0_var(--brand)]" },
  },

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
    role: "danger button",
    at: "Button button",
    when: "danger",
    look: {
      color: "text-danger",
      background: "bg-transparent",
      border: "border border-transparent",
    },
  },
  {
    role: "destroy button",
    at: "Button button",
    when: "destroy",
    look: {
      weight: "font-semibold",
      color: "text-brand-ink",
      background: "bg-danger",
      border: "border border-transparent",
    },
  },
  {
    role: "button over a toast",
    at: "Button button",
    when: "over",
    look: {
      weight: "font-semibold",
      color: "text-panel",
      background: "bg-transparent",
      border: "border border-current",
    },
  },
  {
    role: "icon button",
    at: "IconButton button",
    look: { size: "text-sm", color: "text-mut", radius: "rounded-btn" },
  },
  {
    role: "card button",
    at: "CardButton button",
    look: {
      radius: "rounded-card",
      background: "bg-card",
      border: "border border-hair",
      padding: "px-3 py-2.5",
    },
  },

  {
    role: "pill",
    at: "Pill button",
    look: { size: "text-sm", radius: "rounded-full", padding: "px-2.5 py-0.5" },
  },
  {
    role: "pressed pill",
    at: "Pill button",
    when: "on",
    look: {
      weight: "font-semibold",
      color: "text-ink",
      background: "bg-brand-soft",
      border: "border border-brand",
    },
  },
  {
    role: "pill not pressed",
    at: "Pill button",
    when: "not on",
    look: { color: "text-ink2", border: "border border-hair" },
  },

  {
    role: "tab",
    at: "NavItem button",
    look: { size: "text-md", radius: "rounded-btn", padding: "px-2.5 py-[7px]" },
  },
  {
    role: "open tab",
    at: "NavItem button",
    when: "on",
    look: { weight: "font-semibold", color: "text-ink", background: "bg-brand-soft" },
  },
  { role: "tab not open", at: "NavItem button", when: "not on", look: { color: "text-mut" } },

  {
    role: "field",
    at: "Input input",
    look: {
      size: "text-sm",
      color: "text-ink",
      radius: "rounded-ctl",
      background: "bg-transparent",
    },
  },
  { role: "field", at: "Input input", when: "framed", look: { padding: "px-2.5 py-1.5" } },
  {
    role: "key field",
    at: "Input input",
    when: "keyed",
    look: { font: "font-mono", effect: "uppercase", padding: "px-0" },
  },
  {
    role: "wrong field",
    at: "Input input",
    when: "wrong",
    look: { border: "border border-danger" },
  },
  { role: "field", at: "Input input", when: "not wrong", look: { border: "border border-edge" } },
  {
    role: "bare field",
    at: "BareInput input",
    look: { size: "text-sm", color: "text-ink", background: "bg-transparent" },
  },
  {
    role: "frame of a field",
    at: "Framed label",
    look: { radius: "rounded-ctl", border: "border border-edge", padding: "px-2.5 py-1.5" },
  },
  {
    role: "select",
    at: "Select select",
    look: {
      size: "text-sm",
      color: "text-ink",
      radius: "rounded-ctl",
      background: "bg-card",
      border: "border border-edge",
      padding: "px-2.5 py-1.5",
    },
  },
  {
    role: "opener",
    at: "Opener button",
    look: { size: "text-sm", color: "text-ink", radius: "rounded-ctl" },
  },
  {
    role: "quiet opener",
    at: "Opener button",
    when: "quiet",
    look: { border: "border border-transparent", padding: "px-1.5 py-0.5" },
  },
  {
    role: "opener",
    at: "Opener button",
    when: "not quiet",
    look: { border: "border border-edge", padding: "px-2.5 py-1.5" },
  },
  {
    role: "menu",
    at: "Menu div",
    look: {
      radius: "rounded-card",
      background: "bg-panel",
      border: "border border-hair",
      shadow: "shadow-lg",
      padding: "p-1",
    },
  },
  {
    role: "menu option",
    at: "Option div",
    look: { size: "text-sm", color: "text-ink", radius: "rounded-ctl", padding: "px-2 py-1.5" },
  },
  { role: "lit option", at: "Option div", when: "lit", look: { background: "bg-brand-soft" } },
  {
    role: "chosen menu option",
    at: "Option div",
    when: "chosen",
    look: { weight: "font-semibold" },
  },
  { role: "option turned off", at: "Option div", when: "off", look: { effect: "opacity-50" } },

  {
    role: "row of a button's menu",
    at: "MenuRow button",
    look: { size: "text-sm", color: "text-ink", radius: "rounded-ctl", padding: "px-2 py-1.5" },
  },
  {
    role: "chosen row of a button's menu",
    at: "MenuRow button",
    when: "chosen",
    look: { weight: "font-semibold" },
  },

  {
    role: "key",
    at: "Kbd kbd",
    look: {
      size: "text-xs",
      weight: "font-semibold",
      color: "text-key-ink",
      radius: "rounded-key",
      background: "bg-key-bg",
      shadow: "shadow-[inset_0_-1px_0_var(--hair)]",
      padding: "px-[5px]",
    },
  },
  {
    role: "match",
    at: "Match mark",
    look: { color: "text-ink", radius: "rounded-key", background: "bg-brand-soft" },
  },
  {
    role: "progress",
    at: "Progress div",
    look: { radius: "rounded-full", background: "bg-edge" },
  },
  {
    role: "progress so far",
    at: "Progress span",
    look: { radius: "rounded-full", background: "bg-brand" },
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
    when: "chosen",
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
    when: "not chosen",
    look: { color: "text-mut" },
  },
];

/// The texts a common component draws through Text, in order.
export const INSIDE: Record<string, string[]> = { Line: ["title", "note"], Toast: ["title"] };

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
    file: "Settings.tsx",
    tag: "h-full bg-panel",
    allows: ["text-ink", "box"],
    why: "the window itself, which gives the page its ground and its ink",
  },
  {
    file: "Settings.tsx",
    tag: "navLabel",
    allows: ["box"],
    why: "the window's side bar",
  },
  {
    file: "Welcome.tsx",
    tag: "h-full flex-col bg-panel",
    allows: ["text-ink", "box"],
    why: "the window itself, which gives the page its ground and its ink",
  },
  {
    file: "settings/OneStop.tsx",
    tag: "aria-label={label}",
    allows: ["unreadable"],
    why: "what it wears is checked where it is written, in Settings.tsx",
  },
  {
    file: "settings/FontPicker.tsx",
    tag: "style={lettersOf(current)}",
    allows: ["style"],
    why: "a font is chosen by seeing its letters",
  },
  {
    file: "settings/FontPicker.tsx",
    tag: "style={lettersOf(one)}",
    allows: ["style"],
    why: "a font is chosen by seeing its letters",
  },
  {
    file: "settings/FontPicker.tsx",
    tag: "style={open}",
    allows: ["style"],
    why: "where the menu drops, measured on the button",
  },
  {
    file: "settings/DestinationFace.tsx",
    tag: "src={profile.picture}",
    allows: ["box"],
    why: "a ring of the card's colour parts the badge from the browser's icon",
  },
  {
    file: "settings/DestinationFace.tsx",
    tag: "fill={profile.color",
    allows: ["fill"],
    why: "the colour a profile has in its browser",
  },
  {
    file: "settings/DestinationFace.tsx",
    tag: 'textAnchor="middle"',
    allows: ["fill", "text"],
    why: "a profile's initial on that colour, a drawing with the name written beside it",
  },
  {
    file: "settings/browsers/Detail.tsx",
    tag: "style={profile.color",
    allows: ["style", "text-sm", "font-semibold", "text-white", "text"],
    why: "a profile's initial on the colour its browser gives it",
  },
  {
    file: "settings/browsers/Detail.tsx",
    tag: "profilesColorChange",
    allows: ["<button>"],
    why: "the button is the profile's own picture",
  },
  {
    file: "settings/browsers/List.tsx",
    tag: "-ml-1",
    allows: ["shadow-[0_0_0_2px_var(--card)]", "box"],
    why: "a ring of the card's colour parts one picture from the next",
  },
  {
    file: "settings/browsers/List.tsx",
    tag: "style={{ background: profile.color }}",
    allows: ["style", "text-xs", "font-bold", "text-white", "text", "box"],
    why: "a profile's initial on the colour its browser gives it",
  },
  {
    file: "settings/browsers/List.tsx",
    tag: "{...carry(b)}",
    allows: [
      "spread",
      "shadow-[inset_0_2px_0_var(--brand)]",
      "shadow-[inset_0_-2px_0_var(--brand)]",
      "box",
    ],
    why: "a row that is dragged, with a line where it would land",
  },
  {
    file: "settings/rules/RuleForm.tsx",
    tag: "checked={isPrivate",
    allows: ["<input>"],
    why: "a tick that is sent with its form, not a setting that acts at once",
  },
  {
    file: "settings/rules/RuleRow.tsx",
    tag: "first:rounded-t-card",
    allows: ["box"],
    why: "a row says it wins or is broken with its ground, in a card that cannot clip its menu",
  },
  {
    file: "settings/Defaults.tsx",
    tag: "h-11 w-11",
    allows: ["text-lg", "font-bold", "text-good", "text-caution", "text"],
    why: "a mark drawn with a letter, hidden from readers, not a text",
  },
  {
    file: "settings/Defaults.tsx",
    tag: "h-[22px] w-[22px]",
    allows: ["text-xs", "font-bold", "text-brand"],
    why: "the number of a step, drawn as a mark",
  },
  {
    file: "settings/Defaults.tsx",
    tag: "key={sofar}",
    allows: ["text"],
    why: "a piece of a path, inside the text that holds the whole of it",
  },
  {
    file: "settings/Appearance.tsx",
    tag: "checked={chosen}",
    allows: ["<input>"],
    why: "the picker's looks are chosen from drawings, which Choice does not hold",
  },
  {
    file: "settings/Appearance.tsx",
    tag: "rounded-card border p-1.5",
    allows: ["box"],
    why: "the drawing's own frame, which shows the one chosen",
  },
];

/// Classes of index.css any screen may wear: a scrollbar, a picture, and the licences, a document
/// that comes whole and that the sheet dresses.
export const PLACES = new Set(["scroller", "bear", "notices"]);

/// The styles of the sheet that belong to the files below.
export const APART_STYLES = /\.look-/;

/// Files drawn apart from the standard, and why.
export const APART: Record<string, string> = {
  "settings/LookPreview.tsx": "the picker in miniature, with the picker's own measures",
};
