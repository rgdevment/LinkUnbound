import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import bear from "../assets/tabear.svg";
import { type Key, useSpoken, useWords } from "../i18n";
import { platform } from "../platform";
import { saidPlainly } from "../refusal";
import {
  type Association,
  type Health,
  receivesEverything,
  type SystemState,
  useChooseUs,
} from "../system";
import { type AppChoice, OfferedApps, useFileApps } from "./Apps";
import ConfirmDialog from "./ConfirmDialog";
import { Button, Card, Line, Notice, Problem, Section, Tag, Text } from "./parts";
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

  if (away) return null;

  return (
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
  );
}
/// What a type is, in a word, under its own name: the extension says little to most people.
const KIND: Record<string, Key> = {
  http: "defaultsKindLinks",
  https: "defaultsKindLinks",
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

function Steps() {
  const t = useWords();
  return (
    <div className="border-t border-hair px-4 py-3.5">
      <ol className="grid grid-cols-[repeat(auto-fit,minmax(200px,1fr))] gap-2.5">
        {(["defaultsStep1", "defaultsStep2", "defaultsStep3"] as const).map((step, at) => (
          <Text as="li" kind="text" key={step} className="flex items-start gap-2.5">
            <span
              aria-hidden="true"
              className="grid h-[22px] w-[22px] shrink-0 place-items-center rounded-full bg-brand-soft text-xs font-bold text-brand"
            >
              {at + 1}
            </span>
            <span>{t(step)}</span>
          </Text>
        ))}
      </ol>
      <Button
        kind="ghost"
        small
        className="mt-2"
        onClick={() => invoke("welcome_show").catch(noop)}
      >
        {t("pendingGuide")}
      </Button>
    </div>
  );
}

function Row({
  association,
  onChoose,
  offered,
  onOffer,
}: {
  association: Association;
  onChoose: () => void;
  offered?: AppChoice[];
  onOffer: (app: AppChoice) => void;
}) {
  const t = useWords();
  const { scheme, held, owner, optional } = association;
  const kind = KIND[scheme];
  const under = [kind && t(kind), optional && t("defaultsOptional")].filter(Boolean).join(" · ");
  // tabear writes only the links and web pages on macOS and Linux; Windows takes each type in
  // its own panel, so there every row it does not hold can be sent there.
  const choosable = !held && (platform().choosing === "in-system-settings" || !optional);
  return (
    <div className="border-hair px-3.5 py-2.5 not-first:border-t">
      <div className="flex min-h-8 items-center gap-3">
        <div className="w-[150px] shrink-0">
          <Text kind="code">{scheme}</Text>
          {under && <Text kind="note">{under}</Text>}
        </div>
        <div className="flex min-w-0 flex-1 items-center gap-2">
          {held ? (
            <>
              <img src={bear} alt="" className="h-5 w-5 shrink-0" />
              <Text as="span" kind="text" className="truncate">
                {t("defaultsByTabear")}
              </Text>
            </>
          ) : owner ? (
            <>
              {owner.icon ? (
                <img src={owner.icon} alt="" className="h-5 w-5 shrink-0" />
              ) : (
                <span aria-hidden="true" className="h-5 w-5 shrink-0 rounded-ctl bg-fill-h" />
              )}
              <Text as="span" kind="text" className="truncate">
                {t("defaultsOpenedBy", { app: owner.name })}
              </Text>
            </>
          ) : (
            <Text as="span" kind="note" className="truncate">
              {t("defaultsNoOwner")}
            </Text>
          )}
        </div>
        {held ? (
          <Tag tone="good">TaBear</Tag>
        ) : (
          choosable && (
            <Button small onClick={onChoose} aria-label={`${t("defaultsChange")} · ${scheme}`}>
              {t("defaultsChange")}
            </Button>
          )
        )}
      </div>
      {offered && (
        <div className="mt-1.5 pl-[162px]">
          <OfferedApps kind={scheme.slice(1)} apps={offered} onToggle={onOffer} />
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
  if (!noticed || noticed.prefs.edge_warning_dismissed) return null;
  const understood = () => {
    const prefs = { ...noticed.prefs, edge_warning_dismissed: true };
    setNoticed({ prefs });
    void invoke("prefs_set", { prefs }).catch(noop);
  };
  return (
    <Section title={t("defaultsTeamsTitle")}>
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
    </Section>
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

export default function Defaults({
  state,
  onState,
  change,
  run,
}: {
  state: SystemState | null;
  onState: (next: SystemState) => void;
  change: (command: string, enabled: boolean) => void;
  run: (command: string, args?: Record<string, unknown>) => void;
}) {
  const t = useWords();
  // One tree whether the system has answered or not, so the 1.x notice is never mounted twice.
  return (
    <>
      <Text kind="note" className="-mt-2">
        {t("defaultsIntro")}
      </Text>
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
  change: (command: string, enabled: boolean) => void;
  run: (command: string, args?: Record<string, unknown>) => void;
}) {
  const t = useWords();
  const language = useSpoken();
  const system = platform();
  const [leaving, setLeaving] = useState(false);
  const [checked, setChecked] = useState<string | null>(null);
  const chosen = useChooseUs(onState);
  const fileApps = useFileApps();
  const choose = () => {
    setChecked(null);
    chosen.choose(state);
  };
  // Asked here rather than through `run`, so an answer that changes nothing still says so.
  const check = () => {
    setChecked(null);
    invoke<SystemState>("system_state")
      .then((next) => {
        onState(next);
        setChecked(t("defaultsOkNote"));
      })
      .catch((e: unknown) => setChecked(saidPlainly(language, e)));
  };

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
  const givesBack = system.choosing !== "in-system-settings" && (done > 0 || state.is_default);

  return (
    <>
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
        </Notice>
      )}

      <Card>
        <div role="status" className="flex flex-wrap items-center gap-3.5 p-4">
          <span
            aria-hidden="true"
            className={`grid h-11 w-11 shrink-0 place-items-center rounded-full text-lg font-bold ${
              everything ? "bg-good-soft text-good" : "bg-caution-soft text-caution"
            }`}
          >
            {everything ? "✓" : "!"}
          </span>
          <div className="min-w-0 flex-1">
            <Text kind="headline">
              {everything
                ? t("defaultsAll")
                : counted.length > 0
                  ? t("defaultsSome", { done, total: counted.length })
                  : t("pendingTitle")}
            </Text>
            <Text kind="note" className="mt-px">
              {everything
                ? t("defaultsAllNote")
                : counted.length > 0
                  ? t("defaultsMissing", { count: missing })
                  : t("pendingBody")}
            </Text>
          </div>
          {everything ? (
            <Button onClick={check}>{t("defaultsCheck")}</Button>
          ) : (
            asking && (
              <Button kind="primary" onClick={choose}>
                {t("defaultsGo")}
              </Button>
            )
          )}
        </div>
        {asking && <Steps />}
        {everything && checked && (
          <Text kind="note" role="status" className="border-t border-hair px-4 py-2.5">
            {checked}
          </Text>
        )}
      </Card>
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
          {fileApps.problem && <Problem>{fileApps.problem}</Problem>}
          <Card>
            {fileApps.byKind.size > 0 && (
              <Text kind="note" className="px-3.5 py-2.5">
                {t("defaultsAppsNote")}
              </Text>
            )}
            {state.associations.map((a) => (
              <Row
                key={a.scheme}
                association={a}
                onChoose={choose}
                offered={
                  a.scheme.startsWith(".") ? fileApps.byKind.get(a.scheme.slice(1)) : undefined
                }
                onOffer={(app) => fileApps.toggle(a.scheme.slice(1), app)}
              />
            ))}
            <Text kind="note" className="border-t border-hair px-3.5 py-2.5">
              {t("defaultsMailNote")}
            </Text>
          </Card>
        </Section>
      )}

      {/* Only Windows reports Edge: the channel the notice is about exists nowhere else. */}
      {state.edge_installed && <TeamsAndOutlook />}

      {givesBack &&
        (leaving ? (
          <ConfirmDialog
            title={t("unregisterTitle")}
            body={t("unregisterBody")}
            go={t("unregisterGo")}
            onConfirm={() => {
              setLeaving(false);
              change("system_set_registered", false);
            }}
            onCancel={() => setLeaving(false)}
          />
        ) : (
          <div>
            <Button small onClick={() => setLeaving(true)}>
              {t("unregisterTitle")}
            </Button>
          </div>
        ))}
    </>
  );
}

function noop() {}
