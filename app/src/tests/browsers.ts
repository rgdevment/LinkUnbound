/// The browsers the tests of this page share, and the stand-in for the backend that answers them.
import { vi } from "vitest";
import type { ProfileView } from "../settings/browsers/types";

export const invoke = vi.fn();

// The apps section below the browsers asks for its own list; these tests are about the browsers.
export const core = {
  invoke: (command: string, ...a: unknown[]) =>
    command === "apps_list" ? Promise.resolve([]) : invoke(command, ...a),
};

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
