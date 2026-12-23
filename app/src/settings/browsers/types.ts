/// What the settings screen gets for each browser, and what its form sends back.

/// One profile as the redesign shows it, badge and all.
export type ProfileView = {
  id: string;
  name: string;
  color: string;
  /// Where the color comes from, so the screen offers to go back to the browser's own.
  color_from: "person" | "browser" | "tabear";
  initial: string;
  picture: string | null;
  is_default: boolean;
  hidden: boolean;
  key: string | null;
};

export type BrowserView = {
  id: string;
  /// The full name, the one Settings shows.
  name: string;
  /// The name the picker shows: short for a detected browser, as written for one the person named.
  short: string;
  exe: string;
  profiles: ProfileView[];
  /// Where the profiles were read: the browser's own files, the Local State a browser added by
  /// hand opens (`profiles_file`), or tabear's own list.
  profiles_from: "detection" | "file" | "saved";
  profiles_file: string | null;
  private: boolean;
  custom: boolean;
  hidden: boolean;
  icon: string | null;
  args: string;
  private_flag: string | null;
  icon_path: string | null;
  profile_names: [string, string][];
  keys: Record<string, string>;
  shown_keys: Record<string, string>;
  hidden_profiles: string[];
  /// macOS keeps the folder its profiles live in from other apps: unread until the person asks.
  profiles_guarded: "unasked" | "refused" | null;
};

export type Edit = {
  name: string;
  exe: string;
  args: string;
  private_flag: string | null;
  icon_path: string | null;
  keys: Record<string, string>;
};

/// Sends a change and says whether it was done; what was refused is said by the page.
export type Run = (command: string, params?: Record<string, unknown>) => Promise<boolean>;

/// Fails when the change was refused, which is how a sorted list knows its row did not move.
export async function orRefused(done: Promise<boolean>): Promise<void> {
  if (!(await done)) throw new Error("refused");
}

export const BLANK: Edit = {
  name: "",
  exe: "",
  args: "",
  private_flag: null,
  icon_path: null,
  keys: {},
};

/// Each row of a browser in the picker, by the id its key is saved under: one per profile, or the
/// browser itself under "" when it has none.
export function rowsOf(browser?: BrowserView): [string, string][] {
  return browser?.profile_names.length ? browser.profile_names : [["", ""]];
}

/// Everything an update carries, as the browser has it now: saving one field keeps the others,
/// since the update replaces them all.
export function editOf(browser: BrowserView): Edit {
  return {
    name: browser.name,
    exe: browser.exe,
    args: browser.args,
    private_flag: browser.private_flag,
    icon_path: browser.icon_path,
    keys: Object.fromEntries(
      rowsOf(browser).map(([row]) => [row, (browser.keys[row] ?? "").toUpperCase()]),
    ),
  };
}
