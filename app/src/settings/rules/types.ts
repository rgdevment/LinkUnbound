import type { Key } from "../../i18n";
import type { ProfileMark } from "../DestinationFace";

/// A browser with profiles is one destination per profile, as the picker offers them.
export type Destination = {
  browserId: string;
  profileId: string | null;
  label: string;
  icon: string | null;
  profile?: ProfileMark;
  opensPrivately: boolean;
};

export type BrowserView = {
  id: string;
  name: string;
  /// What the picker calls it, and with it every place that says where a link opens.
  short: string;
  profiles: (ProfileMark & { id: string })[];
  profile_names: [string, string][];
  private: boolean;
  hidden: boolean;
  icon: string | null;
  hidden_profiles?: string[];
};

export type RuleView = {
  id: string;
  browser_id: string;
  profile_id: string | null;
  kind: "any" | "url" | "prefix" | "suffix" | "contains" | "host" | "site" | "file_type";
  covers: string;
  /// Null for one added by hand and since removed: its name is not kept.
  browser: string | null;
  profile: string | null;
  icon: string | null;
  private: boolean;
  source_app: string | null;
  resolved: boolean;
  profile_gone: boolean;
  private_gone: boolean;
};

export type Why = "alone" | "origin" | "narrower" | "earlier";

export type Probe = {
  winner: RuleView | null;
  why: Why | null;
  also: RuleView[];
  site: string;
  file_type: string | null;
};

/// A rule just deleted, as the disk had it: only to be handed back, never read.
export type Removed = { at: number; rule: unknown };

export type Removal = { rules: RuleView[]; removed: Removed | null };

/// «From» whenever an app is named, whatever else the rule covers.
export type Family =
  "app" | "url" | "prefix" | "suffix" | "contains" | "host" | "site" | "file_type" | "any";

export function familyOf(rule: RuleView): Family {
  return rule.source_app ? "app" : rule.kind;
}

export const FAMILY_LABEL: Record<Family, Key> = {
  app: "kindFrom",
  url: "kindUrl",
  prefix: "kindPrefix",
  suffix: "kindSuffix",
  contains: "kindContains",
  host: "kindHost",
  site: "kindSite",
  file_type: "kindFileType",
  any: "kindAny",
};

/// From the rules that win over the rest to the ones that give way. A site and a type of file weigh
/// the same and never meet: a document has no site.
const GROUPS: { label: Key; holds: Family[] }[] = [
  { label: "groupApp", holds: ["app"] },
  { label: "groupUrl", holds: ["url"] },
  { label: "groupText", holds: ["prefix", "suffix", "contains"] },
  { label: "groupHost", holds: ["host"] },
  { label: "groupSite", holds: ["site"] },
  { label: "groupFileType", holds: ["file_type"] },
  { label: "kindAny", holds: ["any"] },
];

export type Group = { label: Key; rules: RuleView[] };

/// Rules come ranked, and each group keeps that order.
export function grouped(rules: RuleView[]): Group[] {
  return GROUPS.map(({ label, holds }) => ({
    label,
    rules: rules.filter((rule) => holds.includes(familyOf(rule))),
  })).filter((group) => group.rules.length > 0);
}

export function covers(rule: RuleView): string {
  if (rule.source_app && rule.kind === "any") return rule.source_app;
  if (rule.kind === "file_type") return `.${rule.covers}`;
  return rule.covers;
}

/// A rule's destination is an app, not a browser, when its id says so.
export function isApp(browserId: string): boolean {
  return browserId.startsWith("app:");
}

/// NUL separates the pair because no browser id or profile id can contain one.
const SPLIT = "\0";

export function named(browserId: string, profileId: string | null): string {
  return `${browserId}${SPLIT}${profileId ?? ""}`;
}

export function unnamed(key: string): { browserId: string; profileId: string | null } {
  const [browserId, profileId] = key.split(SPLIT);
  return { browserId, profileId: profileId || null };
}

/// What the catalogue offers for a rule, unless it is gone or hidden.
export function offeredFor(rule: RuleView, choices: Destination[]): Destination | undefined {
  if (!rule.resolved) return undefined;
  return choices.find((c) => c.browserId === rule.browser_id && c.profileId === rule.profile_id);
}

export function destinationsOf(all: BrowserView[]): Destination[] {
  const shown = all.filter((b) => !b.hidden);
  const same = (a: string, b: string) => a.toLowerCase() === b.toLowerCase();
  // Two that shorten to the same name, as two channels of Opera, go by their full one.
  const called = (b: BrowserView) =>
    shown.some((o) => o.id !== b.id && same(o.short, b.short)) ? b.name : b.short;
  return shown.flatMap<Destination>((b) =>
    b.profile_names.length > 0
      ? b.profile_names
          .filter(([id]) => !b.hidden_profiles?.includes(id))
          .map(([id, name]) => ({
            browserId: b.id,
            profileId: id,
            label: `${called(b)} · ${name}`,
            icon: b.icon,
            profile: b.profiles.find((p) => p.id === id),
            opensPrivately: b.private,
          }))
      : [
          {
            browserId: b.id,
            profileId: null,
            label: called(b),
            icon: b.icon,
            opensPrivately: b.private,
          },
        ],
  );
}
