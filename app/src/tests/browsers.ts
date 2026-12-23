/// The browsers the tests of this page share, and the stand-in for the backend that answers them.
import { vi } from "vitest";
import { PALETTE } from "../settings/browsers/palette";
import type { BrowserView, ProfileView } from "../settings/browsers/types";

export const invoke = vi.fn();

export const core = { invoke };

function profile(id: string, name: string, extra: Partial<ProfileView> = {}): ProfileView {
  return {
    id,
    name,
    color: "#3b74f2",
    color_from: "browser",
    initial: name[0],
    picture: null,
    is_default: false,
    hidden: false,
    key: null,
    ...extra,
  };
}

export const CHROME = {
  id: "google-chrome",
  name: "Google Chrome",
  short: "Chrome",
  exe: "C:/Program Files/Google/Chrome/chrome.exe",
  profiles_from: "detection" as "detection" | "file" | "saved",
  profiles_file: null as string | null,
  profiles: [
    profile("Default", "Personal", { is_default: true, key: "1" }),
    profile("Profile 1", "Trabajo", { hidden: true, key: "W" }),
  ],
  private: true,
  custom: false,
  hidden: false,
  icon: "data:image/png;base64,iVBORw0KGgo=",
  args: "",
  private_flag: "--incognito",
  icon_path: null,
  profile_names: [
    ["Default", "Personal"],
    ["Profile 1", "Trabajo"],
  ] as [string, string][],
  keys: { "Profile 1": "W" } as Record<string, string>,
  shown_keys: { Default: "1", "Profile 1": "W" } as Record<string, string>,
  hidden_profiles: ["Profile 1"] as string[],
  profiles_guarded: null as "unasked" | "refused" | null,
};

export const EDGE = {
  ...CHROME,
  id: "microsoft-edge",
  name: "Microsoft Edge",
  short: "Edge",
  profiles: [profile("Default", "Personal", { is_default: true })],
  hidden: true,
  profile_names: [["Default", "Personal"]] as [string, string][],
  keys: {},
  shown_keys: {},
};

export const ODD = {
  ...CHROME,
  id: "odd-browser",
  name: "Navegador raro",
  short: "Navegador raro",
  profiles: [] as ProfileView[],
  private: false,
  private_flag: null,
  hidden: false,
  profile_names: [],
  keys: {},
  shown_keys: { "": "2" },
};

export const MINE = {
  id: "custom-1",
  name: "Chrome sin extensiones",
  short: "Chrome sin extensiones",
  exe: "C:/Program Files/Google/Chrome/chrome.exe",
  profiles: [] as ProfileView[],
  profiles_from: "saved" as "detection" | "file" | "saved",
  profiles_file: null as string | null,
  private: false,
  custom: true,
  hidden: false,
  icon: null,
  args: "--disable-extensions",
  private_flag: null,
  icon_path: null,
  profile_names: [] as [string, string][],
  keys: {} as Record<string, string>,
  shown_keys: { "": "3" } as Record<string, string>,
  hidden_profiles: [] as string[],
  profiles_guarded: null as "unasked" | "refused" | null,
};

export const MINE2 = {
  ...MINE,
  id: "custom-2",
  name: "Firefox limpio",
  short: "Firefox limpio",
  exe: "C:/Program Files/Mozilla Firefox/firefox.exe",
  args: "-no-remote",
  shown_keys: { "": "4" } as Record<string, string>,
};

export function answers(list: unknown[], overrides: Record<string, () => Promise<unknown>> = {}) {
  invoke.mockImplementation((cmd: string) => {
    if (cmd in overrides) return overrides[cmd]();
    return Promise.resolve(list);
  });
}

export const aProfile = (over: Partial<ProfileView> = {}): ProfileView => ({
  id: "Default",
  name: "Personal",
  color: PALETTE[0],
  color_from: "tabear",
  initial: "P",
  picture: null,
  is_default: false,
  hidden: false,
  key: null,
  ...over,
});

export const aBrowser = (over: Partial<BrowserView> = {}): BrowserView => ({
  id: "google-chrome",
  name: "Google Chrome",
  short: "Chrome",
  exe: "C:/Program Files/Google/Chrome/chrome.exe",
  profiles: [],
  profiles_from: "detection",
  profiles_file: null,
  private: true,
  custom: false,
  hidden: false,
  icon: null,
  args: "",
  private_flag: null,
  icon_path: null,
  profile_names: [],
  keys: {},
  shown_keys: {},
  hidden_profiles: [],
  profiles_guarded: null,
  ...over,
});

export const PERSONAL = aProfile({ is_default: true, key: "1" });
export const WORK = aProfile({ id: "Profile 1", name: "Trabajo", initial: "T", key: "W" });
export const TWO = aBrowser({ profiles: [PERSONAL, WORK] });
export const KEYED = aBrowser({
  profiles: [PERSONAL, WORK],
  profile_names: [
    ["Default", "Personal"],
    ["Profile 1", "Trabajo"],
  ],
  keys: { "Profile 1": "W" },
  shown_keys: { Default: "1", "Profile 1": "W" },
  args: "--x",
  private_flag: "--incognito",
  icon_path: "C:/i.png",
});
