import { invoke } from "@tauri-apps/api/core";
import { type ReactNode, useCallback, useEffect, useId, useState } from "react";
import bear from "../assets/tabear.svg";
import { type Key, useSpoken, useWords } from "../i18n";
import { platform } from "../platform";
import { saidPlainly } from "../refusal";
import {
  type Association,
  type Health,
  type Owner,
  receivesEverything,
  type SystemState,
  useChooseUs,
} from "../system";
import { type FileApps, OfferedApps, useFileApps } from "./Apps";
import ConfirmDialog from "./ConfirmDialog";
import KeepFocus from "./KeepFocus";
import {
  Button,
  Card,
  IconButton,
  Line,
  Notice,
  PageHead,
  Problem,
  Section,
  Tag,
  Text,
} from "./parts";
import { useToast } from "./Toasts";
import { downloadPage } from "./update";

/// Only the one field this screen touches; the rest travels back untouched.
type Noticed = { prefs: { edge_warning_dismissed: boolean } & Record<string, unknown> };

type Legacy = { path: string; version: string | null };

type Remedy = { label: Key; note?: Key } & {
  command: string;
  args?: Record<string, unknown>;
  download?: boolean;
};

/// Every ailment names what a person can do about it; the one that has no remedy at all is a
/// copy run from the disk image, whose remedy is the drag the text describes.
const AILMENT: Partial<Record<Health, { what: Key; remedy: Remedy | null }>> = {
  stale: { what: "healthStale", remedy: { label: "healthRepair", command: "system_repair" } },
  build_tree: {
    what: "healthBuildTree",
    remedy: {
      label: "healthRegisterAnyway",
      note: "healthRegisterAnywayNote",
      command: "system_register_anyway",
    },
  },
  wrong_binary: {
    what: "healthWrongBinary",
    remedy: { label: "healthRepair", command: "system_repair" },
  },
  // Not opened the ordinary way: the default browser is the very resident that is missing.
  no_resident: {
    what: "healthNoResident",
    remedy: { label: "healthReinstall", command: "system_open_elsewhere", download: true },
  },
  mounted: { what: "healthMounted", remedy: null },
};

/// A path breaks after each separator and nowhere inside a name — and what is copied off the
/// screen is the path itself, with nothing invisible in it.
function Wrappable({ path }: { path: string }) {
  const pieces = path.split(/(?<=[\\/])/);
  let sofar = "";
  return (
    <>
      {pieces.map((piece, at) => {
        sofar += piece;
        return (
          <span key={sofar} className="whitespace-nowrap">
            {piece}
            {at < pieces.length - 1 && <wbr />}
          </span>
        );
      })}
    </>
  );
}

function Legacy1x({ onRetired }: { onRetired: () => void }) {
  const t = useWords();
  const language = useSpoken();
  const [found, setFound] = useState<Legacy | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  const [retired, setRetired] = useState(false);
  const [away, setAway] = useState(false);

  useEffect(() => {
    if (!platform().findsLeftovers) return;
    void invoke<Legacy | null>("system_legacy")
      .then((said) => setFound(said?.path ? said : null))
      .catch(noop);
  }, []);

  const retire = () => {
    setProblem(null);
    void invoke("system_retire_legacy")
      .then(() => {
        setFound(null);
        setRetired(true);
        onRetired();
      })
      .catch((e: unknown) => setProblem(saidPlainly(language, e)));
  };

  return (
    <KeepFocus>
      {!away && (
        <div role="status">
          {found && (
            <Notice title={t("legacyTitle", { version: found.version ?? "1.x" })}>
              <Text kind="text" className="mt-1">
                {t("legacyBody")}
              </Text>
              <Text kind="data" className="mt-1 break-words">
                <Wrappable path={found.path} />
              </Text>
              <div className="mt-2.5 flex flex-wrap items-center gap-x-3 gap-y-1">
                <Button kind="primary" small onClick={retire}>
                  {t("legacyGo")}
                </Button>
                <Button small onClick={() => setAway(true)}>
                  {t("legacyLater")}
                </Button>
              </div>
              {problem && (
                <div className="mt-2.5">
                  <Text kind="problem">{problem}</Text>
                  <Button
                    small
                    className="mt-1.5"
                    onClick={() => invoke("system_reveal_legacy").catch(noop)}
                  >
                    {t("legacyReveal")}
                  </Button>
                </div>
              )}
            </Notice>
          )}
          {retired && <Text kind="good">{t("legacyGone")}</Text>}
        </div>
      )}
    </KeepFocus>
  );
}

/// What a type is, in a word, under its own name: the extension says little to most people.
const KIND: Record<string, Key> = {
  ".htm": "defaultsKindWebFile",
  ".html": "defaultsKindWebFile",
  ".shtml": "defaultsKindWebFile",
  ".xht": "defaultsKindWebFile",
  ".xhtml": "defaultsKindWebFile",
  ".mht": "defaultsKindWebFile",
  ".mhtml": "defaultsKindWebFile",
  ".svg": "defaultsKindImage",
  ".webp": "defaultsKindPicture",
  ".avif": "defaultsKindPicture",
  ".pdf": "defaultsKindDocument",
};

type Group = { id: "links" | "pages" | "optional"; title: Key; types: Association[] };

/// The types by what they are to a person: what is clicked, what is saved, and what can be left out.
function groupsOf(associations: Association[]): Group[] {
  const groupOf = (a: Association): Group["id"] => {
    if (a.optional) return "optional";
    return a.scheme.startsWith(".") ? "pages" : "links";
  };
  const groups: Omit<Group, "types">[] = [
    { id: "links", title: "defaultsKindLinks" },
    { id: "pages", title: "defaultsPages" },
    { id: "optional", title: "defaultsOptionals" },
  ];
  return groups
    .map((group) => ({ ...group, types: associations.filter((a) => groupOf(a) === group.id) }))
    .filter((group) => group.types.length > 0);
}

/// The one application that opens every type of the list, if it is a single one.
function onlyOwner(types: Association[]): Owner | null {
  const owner = types[0]?.owner ?? null;
  return types.every((a) => !a.held && a.owner && a.owner.name === owner?.name) ? owner : null;
}

function Guide() {
  const t = useWords();
  return (
    <div className="border-t border-hair px-4 py-3">
      <Text kind="text">{t("defaultsHow")}</Text>
      <Button
        kind="ghost"
        small
        className="mt-1 -ml-[9px]"
        onClick={() => invoke("welcome_show").catch(noop)}
      >
        {t("pendingGuide")}
      </Button>
    </div>
  );
}

function OpenedBy({ owner }: { owner: Owner }) {
  const t = useWords();
  return (
    <span className="flex min-w-0 items-center gap-2">
      {owner.icon ? (
        <img src={owner.icon} alt="" className="h-5 w-5 shrink-0" />
      ) : (
        <span aria-hidden="true" className="h-5 w-5 shrink-0 rounded-ctl bg-fill-h" />
      )}
      <Text as="span" kind="text" className="truncate">
        {t("defaultsOpenedBy", { app: owner.name })}
      </Text>
    </span>
  );
}

function WhoOpens({ types }: { types: Association[] }) {
  const t = useWords();
  const owner = onlyOwner(types);
  if (types.every((a) => a.held)) return <Tag tone="good">{t("defaultsByTabear")}</Tag>;
  if (owner) return <OpenedBy owner={owner} />;
  const nobody = types.every((a) => !a.held && !a.owner);
  return (
    <Text as="span" kind="note">
      {t(nobody ? "defaultsNoOwner" : "defaultsMixed")}
    </Text>
  );
}

function TypeRow({ association, children }: { association: Association; children?: ReactNode }) {
  const t = useWords();
  const { scheme, held, owner } = association;
  const kind = KIND[scheme];
  return (
    <li className="py-1.5">
      <div className="flex min-h-7 items-center gap-3">
        <div className="w-[150px] shrink-0">
          <Text kind="code">{scheme}</Text>
          {kind && <Text kind="note">{t(kind)}</Text>}
        </div>
        {held && (
          <span className="flex min-w-0 items-center gap-2">
            <img src={bear} alt="" className="h-5 w-5 shrink-0" />
            <Text as="span" kind="text" className="truncate">
              {t("defaultsByTabear")}
            </Text>
          </span>
        )}
        {!held && owner && <OpenedBy owner={owner} />}
        {!held && !owner && (
          <Text as="span" kind="note" className="truncate">
            {t("defaultsNoOwner")}
          </Text>
        )}
      </div>
      {children && <div className="mt-1 pl-[162px]">{children}</div>}
    </li>
  );
}

function GroupRow({ group, fileApps }: { group: Group; fileApps: FileApps }) {
  const t = useWords();
  const [open, setOpen] = useState(false);
  const inside = useId();
  const title = t(group.title);
  const offeredFor = (scheme: string) =>
    scheme.startsWith(".") ? fileApps.byKind.get(scheme.slice(1)) : undefined;
  const offers = group.types.some((a) => offeredFor(a.scheme));
  return (
    <div className="border-hair not-first:border-t">
      <div className="flex min-h-[52px] items-center gap-3 px-3.5 py-[11px]">
        <div className="min-w-0 flex-1">
          <Text kind="title">{title}</Text>
          <div className="mt-1 flex flex-wrap gap-1">
            {group.types.map((a) => (
              <Tag key={a.scheme} tone={a.held ? "good" : "plain"}>
                {a.scheme}
              </Tag>
            ))}
          </div>
        </div>
        <WhoOpens types={group.types} />
        <IconButton
          aria-expanded={open}
          aria-controls={open ? inside : undefined}
          aria-label={t("defaultsEachType", { group: title })}
          onClick={() => setOpen(!open)}
        >
          <svg
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth="2"
            strokeLinecap="round"
            strokeLinejoin="round"
            aria-hidden="true"
            className="size-4"
          >
            <path d={open ? "m6 9 6 6 6-6" : "m9 6 6 6-6 6"} />
          </svg>
        </IconButton>
      </div>
      {open && (
        <div id={inside} className="border-t border-hair px-3.5 py-2">
          {offers && (
            <Text kind="note" className="py-1">
              {t("defaultsAppsNote")}
            </Text>
          )}
          <ul>
            {group.types.map((a) => {
              const apps = offeredFor(a.scheme);
              const kind = a.scheme.slice(1);
              return (
                <TypeRow key={a.scheme} association={a}>
                  {apps && (
                    <OfferedApps
                      kind={kind}
                      apps={apps}
                      problem={fileApps.problem?.kind === kind ? fileApps.problem.said : null}
                      onToggle={(app) => fileApps.toggle(kind, app)}
                    />
                  )}
                </TypeRow>
              );
            })}
          </ul>
        </div>
      )}
    </div>
  );
}

/// Teams and Outlook hand their links to Edge by a channel of their own: said once, short, and
/// explained in full only to whoever asks how.
function TeamsAndOutlook() {
  const t = useWords();
  const [open, setOpen] = useState(false);
  // Read once and remembered, the way 1.x did: somebody who read why Edge gets the links is not
  // told again every time they open this page.
  const [noticed, setNoticed] = useState<Noticed | null>(null);
  useEffect(() => {
    void invoke<Noticed>("prefs_get").then(setNoticed).catch(noop);
  }, []);
  const understood = () => {
    if (!noticed) return;
    const prefs = { ...noticed.prefs, edge_warning_dismissed: true };
    setNoticed({ prefs });
    void invoke("prefs_set", { prefs }).catch(noop);
  };
  return (
    <KeepFocus>
      {noticed && !noticed.prefs.edge_warning_dismissed && (
        <Card>
          <Line title={t("defaultsTeamsLine")} note={t("defaultsTeamsNote")}>
            <Button small aria-expanded={open} onClick={() => setOpen(!open)}>
              {t("defaultsTeamsHow")}
            </Button>
          </Line>
          {open && (
            <Text as="div" kind="text" className="border-t border-hair px-3.5 py-3 leading-relaxed">
              <p>{t("edgeBody")}</p>
              <p className="mt-2">{t("edgeRelief")}</p>
              <Button small className="mt-3" onClick={understood}>
                {t("edgeUnderstood")}
              </Button>
            </Text>
          )}
        </Card>
      )}
    </KeepFocus>
  );
}

/// Whether the links arrive here, as this page and the tab's dot both tell it: every type a
/// browser is asked to carry, optional ones apart; a system that names no such type is judged by
/// whether it sends the links here at all.
export function linksArrive(state: SystemState): boolean {
  return state.associations.some((a) => !a.optional)
    ? receivesEverything(state.associations)
    : state.is_default;
}

type Refused = (why: string) => void;
type Change = (command: string, enabled: boolean, refused?: Refused) => void;
type Run = (command: string, args?: Record<string, unknown>, refused?: Refused) => void;

export default function Defaults({
  state,
  onState,
  change,
  run,
}: {
  state: SystemState | null;
  onState: (next: SystemState) => void;
  change: Change;
  run: Run;
}) {
  const t = useWords();
  // One tree whether the system has answered or not, so the 1.x notice is never mounted twice.
  return (
    <>
      <PageHead title={t("navDefaults")} note={t("defaultsIntro")} />
      <Legacy1x onRetired={() => run("system_state")} />
      {state && <Known state={state} onState={onState} change={change} run={run} />}
    </>
  );
}

function Known({
  state,
  onState,
  change,
  run,
}: {
  state: SystemState;
  onState: (next: SystemState) => void;
  change: Change;
  run: Run;
}) {
  const t = useWords();
  const language = useSpoken();
  const system = platform();
  const toast = useToast();
  const [leaving, setLeaving] = useState(false);
  const [progress, setProgress] = useState<"idle" | "choosing" | "waiting" | "checking">("idle");
  const [unchecked, setUnchecked] = useState<string | null>(null);
  const inItsPanel = system.choosing === "in-system-settings";
  const answered = useCallback(
    (next: SystemState) => {
      onState(next);
      setProgress(inItsPanel ? "waiting" : "idle");
    },
    [onState, inItsPanel],
  );
  const chosen = useChooseUs(answered);
  const [refused, setRefused] = useState<{ at: "remedy" | "leave"; said: string } | null>(null);
  // Emptied before asking, so the same refusal said twice is read out twice.
  const refusing = (at: "remedy" | "leave"): Refused => {
    setRefused(null);
    return (said) => setRefused({ at, said });
  };
  const choosing = progress === "choosing" && chosen.problem === null;
  const waiting = choosing || progress === "waiting";
  const fileApps = useFileApps();
  const choose = () => {
    setUnchecked(null);
    setProgress("choosing");
    chosen.choose(state);
  };
  const check = () => {
    setUnchecked(null);
    setProgress("checking");
    invoke<SystemState>("system_state")
      .then((next) => {
        onState(next);
        if (linksArrive(next)) toast({ title: t("defaultsOkTitle"), note: t("defaultsOkNote") });
      })
      .catch((e: unknown) => setUnchecked(saidPlainly(language, e)))
      .finally(() => setProgress("idle"));
  };

  // Asked here too, though the window asks on every return: the wait ends with the answer, not before.
  useEffect(() => {
    if (progress !== "waiting") return;
    const back = () => {
      void invoke<SystemState>("system_state")
        .then(onState)
        .catch(noop)
        .finally(() => setProgress((was) => (was === "waiting" ? "idle" : was)));
    };
    window.addEventListener("focus", back);
    return () => window.removeEventListener("focus", back);
  }, [progress, onState]);

  // Optional types never decide whether the links arrive here, as in `receivesEverything`.
  const counted = state.associations.filter((a) => !a.optional);
  const done = counted.filter((a) => a.held).length;
  const missing = counted.length - done;
  const everything = linksArrive(state);
  const ailment = AILMENT[state.health];
  // Launch Services registers bundles, not binaries: a build tree on a Mac has no way in.
  const remedy =
    ailment && !(state.health === "build_tree" && !system.buildTreeRegisters)
      ? ailment.remedy
      : null;
  // A broken registration has its own remedy: choosing a copy that cannot take links misleads.
  const asking = !everything && !ailment;
  // What tabear holds on macOS and Linux it can give back; Windows takes it back in its panel. Being
  // registered is not holding anything: an installed Linux package always is.
  const givesBack = !inItsPanel && (done > 0 || state.is_default);
  const groups = groupsOf(state.associations);

  const headline = () => {
    if (everything) return t("defaultsAll");
    if (waiting) return t("welcomeLinkWaiting");
    if (counted.length === 0) return t("pendingTitle");
    return t("defaultsSome", { done, total: counted.length });
  };
  const note = () => {
    if (everything) return t("defaultsAllNote");
    if (waiting) return t("defaultsWaitingNote");
    if (counted.length === 0) return t("pendingBody");
    const lacking = groups.filter((g) => g.id !== "optional" && !g.types.every((a) => a.held));
    const owner = lacking.length === 1 ? onlyOwner(lacking[0].types) : null;
    if (!owner) return t("defaultsMissing", { count: missing });
    const whose = lacking[0].id === "links" ? "defaultsLinksBy" : "defaultsPagesBy";
    return t(whose, { app: owner.name });
  };

  return (
    <KeepFocus>
      <div className="flex flex-col gap-4">
        {ailment && (
          <Notice title={t("healthTitle")}>
            <Text kind="text" className="mt-1">
              {t(ailment.what)}
            </Text>
            {state.registered_path && (
              <Text kind="data" className="mt-1 break-words">
                {t("healthPointsAt")}
                <Wrappable path={state.registered_path} />
              </Text>
            )}
            {remedy && (
              <div className="mt-2.5 flex flex-wrap items-center gap-x-3 gap-y-1">
                <Button
                  kind="primary"
                  small
                  onClick={() =>
                    run(
                      remedy.command,
                      remedy.download ? { url: downloadPage(language) } : remedy.args,
                      refusing("remedy"),
                    )
                  }
                >
                  {t(remedy.label)}
                </Button>
                {remedy.note && (
                  <Text as="span" kind="note">
                    {t(remedy.note)}
                  </Text>
                )}
              </div>
            )}
            {refused?.at === "remedy" && (
              <Text kind="problem" role="alert" className="mt-2">
                {refused.said}
              </Text>
            )}
          </Notice>
        )}

        <Card>
          <div className="flex flex-wrap items-center gap-3.5 p-4">
            <span
              aria-hidden="true"
              className={`grid h-11 w-11 shrink-0 place-items-center rounded-full text-lg font-bold ${
                everything ? "bg-good-soft text-good" : "bg-caution-soft text-caution"
              }`}
            >
              {everything ? "✓" : "!"}
            </span>
            <div role="status" className="min-w-0 flex-[1_1_220px]">
              <Text kind="headline">{headline()}</Text>
              <Text kind="note" className="mt-px">
                {note()}
              </Text>
            </div>
            {/* One button for both, so it keeps the focus when what it does changes under it. */}
            {(everything || asking) && (
              <Button
                kind={everything ? "plain" : "primary"}
                aria-disabled={choosing || progress === "checking"}
                onClick={everything ? check : choose}
              >
                {t(everything ? "defaultsCheck" : "defaultsGo")}
              </Button>
            )}
          </div>
          {asking && <Guide />}
        </Card>
        {unchecked && <Problem role="alert">{unchecked}</Problem>}
        {chosen.problem && (
          <div className="flex flex-wrap items-center gap-x-3 gap-y-1">
            <Text kind="problem" role="alert">
              {chosen.problem}
            </Text>
            {/* System Settings is the second way on a Mac, offered once the prompt did not do it. */}
            {system.choosing === "by-its-own-prompt" && (
              <Button small onClick={() => run("system_open_default_apps")}>
                {t("chooseGo")}
              </Button>
            )}
          </div>
        )}

        {state.associations.length > 0 && (
          <Section title={t("defaultsTypesTitle")}>
            {fileApps.problem?.kind === null && <Problem>{fileApps.problem.said}</Problem>}
            <Card>
              {groups.map((group) => (
                <GroupRow key={group.id} group={group} fileApps={fileApps} />
              ))}
            </Card>
            <Text kind="note">{t("defaultsMailNote")}</Text>
          </Section>
        )}

        {/* Only Windows reports Edge: the channel the notice is about exists nowhere else. */}
        {state.edge_installed && <TeamsAndOutlook />}

        {givesBack && (
          <div>
            <Button small onClick={() => setLeaving(true)}>
              {t("unregisterTitle")}
            </Button>
            {refused?.at === "leave" && (
              <Text kind="problem" role="alert" className="mt-1.5">
                {refused.said}
              </Text>
            )}
          </div>
        )}
        {leaving && (
          <ConfirmDialog
            title={t("unregisterTitle")}
            body={t("unregisterBody")}
            go={t("unregisterGo")}
            onConfirm={() => {
              setLeaving(false);
              change("system_set_registered", false, refusing("leave"));
            }}
            onCancel={() => setLeaving(false)}
          />
        )}
      </div>
    </KeepFocus>
  );
}

function noop() {}
