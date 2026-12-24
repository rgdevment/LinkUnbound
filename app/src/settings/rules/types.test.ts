import { describe, expect, it } from "vitest";
import {
  type BrowserView,
  covers,
  destinationsOf,
  FAMILY_LABEL,
  familyOf,
  grouped,
  named,
  type RuleView,
  unnamed,
} from "./types";

const rule = (over: Partial<RuleView>): RuleView => ({
  id: "r",
  browser_id: "chrome",
  profile_id: null,
  kind: "site",
  covers: "github.com",
  browser: "Chrome",
  profile: null,
  icon: null,
  private: false,
  source_app: null,
  resolved: true,
  profile_gone: false,
  private_gone: false,
  ...over,
});

describe("rule kinds", () => {
  it("files a rule under «From» whenever an app is named, whatever else it covers", () => {
    expect(familyOf(rule({ kind: "any", covers: "", source_app: "teams" }))).toBe("app");
    expect(familyOf(rule({ kind: "site", source_app: "teams" }))).toBe("app");
  });

  it("files the others under the kind of address they cover", () => {
    expect(familyOf(rule({ kind: "url" }))).toBe("url");
    expect(familyOf(rule({ kind: "host" }))).toBe("host");
    expect(familyOf(rule({ kind: "prefix", covers: "https://github.com/a" }))).toBe("prefix");
    expect(familyOf(rule({ kind: "suffix", covers: ".pdf" }))).toBe("suffix");
    expect(familyOf(rule({ kind: "contains", covers: "utm" }))).toBe("contains");
    expect(familyOf(rule({ kind: "site" }))).toBe("site");
    expect(familyOf(rule({ kind: "any" }))).toBe("any");
    expect(familyOf(rule({ kind: "file_type", covers: "pdf" }))).toBe("file_type");
  });

  it("reads a rule for an app as the app, and any other as what it covers", () => {
    expect(covers(rule({ kind: "any", covers: "", source_app: "teams" }))).toBe("teams");
    expect(covers(rule({ kind: "site", source_app: "teams" }))).toBe("github.com");
    expect(covers(rule({}))).toBe("github.com");
    expect(covers(rule({ kind: "file_type", covers: "pdf" }))).toBe(".pdf");
  });

  it("reads a prefix, an ending and a piece as the text they were written with", () => {
    expect(covers(rule({ kind: "prefix", covers: "https://github.com/a" }))).toBe(
      "https://github.com/a",
    );
    expect(covers(rule({ kind: "suffix", covers: ".pdf" }))).toBe(".pdf");
    expect(covers(rule({ kind: "contains", covers: "utm" }))).toBe("utm");
  });

  it("labels the new kinds with their own words", () => {
    expect(FAMILY_LABEL.prefix).toBe("kindPrefix");
    expect(FAMILY_LABEL.suffix).toBe("kindSuffix");
    expect(FAMILY_LABEL.contains).toBe("kindContains");
  });
});

describe("rule groups", () => {
  const all = [
    rule({ id: "any", kind: "any", covers: "" }),
    rule({ id: "file", kind: "file_type", covers: "pdf" }),
    rule({ id: "z", kind: "site", covers: "z.test" }),
    rule({ id: "host", kind: "host" }),
    rule({ id: "contains", kind: "contains" }),
    rule({ id: "a", kind: "site", covers: "a.test" }),
    rule({ id: "url", kind: "url" }),
    rule({ id: "prefix", kind: "prefix" }),
    rule({ id: "app", source_app: "teams" }),
    rule({ id: "suffix", kind: "suffix" }),
  ];

  it("go from the ones that win to the ones that give way, each in the order it came", () => {
    expect(grouped(all).map((g) => [g.label, g.rules.map((r) => r.id)])).toEqual([
      ["groupApp", ["app"]],
      ["groupUrl", ["url"]],
      ["groupText", ["contains", "prefix", "suffix"]],
      ["groupHost", ["host"]],
      ["groupSite", ["z", "a"]],
      ["groupFileType", ["file"]],
      ["kindAny", ["any"]],
    ]);
  });

  it("leave out the ones that hold nothing", () => {
    expect(grouped([rule({})]).map((g) => g.label)).toEqual(["groupSite"]);
    expect(grouped([])).toEqual([]);
  });
});

describe("destinations", () => {
  it("travel as one string that gives back the browser and the profile", () => {
    expect(unnamed(named("chrome", "Profile 2"))).toEqual({
      browserId: "chrome",
      profileId: "Profile 2",
    });
    expect(unnamed(named("firefox", null))).toEqual({
      browserId: "firefox",
      profileId: null,
    });
  });

  const view = (over: Partial<BrowserView>): BrowserView => ({
    id: "b",
    name: "B",
    short: "B",
    profiles: [],
    profile_names: [],
    private: true,
    hidden: false,
    icon: null,
    ...over,
  });

  it("are one per profile, and one for a browser without profiles", () => {
    const all = destinationsOf([
      view({
        id: "chrome",
        name: "Google Chrome",
        short: "Chrome",
        profiles: [
          { id: "Default", color: "#1a73e8", initial: "C", picture: null },
          { id: "P2", color: "#188038", initial: "T", picture: null },
        ],
        profile_names: [
          ["Default", "Casa"],
          ["P2", "Trabajo"],
        ],
        icon: "data:x",
      }),
      view({ id: "plain", name: "Plain Viewer", short: "Plain", private: false }),
    ]);
    expect(all).toEqual([
      {
        browserId: "chrome",
        profileId: "Default",
        label: "Chrome · Casa",
        icon: "data:x",
        profile: { id: "Default", color: "#1a73e8", initial: "C", picture: null },
        opensPrivately: true,
      },
      {
        browserId: "chrome",
        profileId: "P2",
        label: "Chrome · Trabajo",
        icon: "data:x",
        profile: { id: "P2", color: "#188038", initial: "T", picture: null },
        opensPrivately: true,
      },
      {
        browserId: "plain",
        profileId: null,
        label: "Plain",
        icon: null,
        opensPrivately: false,
      },
    ]);
  });

  /// Both come out as «Opera», and a list with it twice sends the links to the wrong one.
  it("go by the full name when two browsers shorten to the same", () => {
    const all = destinationsOf([
      view({ id: "a", name: "Opera Stable", short: "Opera" }),
      view({ id: "b", name: "Opera Internet Browser", short: "Opera" }),
      view({ id: "c", name: "Mozilla Firefox", short: "Firefox" }),
      view({ id: "d", name: "Firefox", short: "Firefox", hidden: true }),
    ]);
    expect(all.map((one) => one.label)).toEqual([
      "Opera Stable",
      "Opera Internet Browser",
      "Firefox",
    ]);
  });

  it("leave out the browsers the person hid", () => {
    expect(destinationsOf([view({ hidden: true })])).toEqual([]);
  });
});
