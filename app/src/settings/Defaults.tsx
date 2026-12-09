import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import { type Key, useSpoken, useWords } from "../i18n";
import { platform } from "../platform";
import { saidPlainly } from "../refusal";
import { type Health, type SystemState, useChooseUs } from "../system";
import { Card, Line, Section, Switch } from "./parts";
import { RELEASES } from "./update";

/// Only the one field this screen touches; the rest travels back untouched.
type Noticed = { prefs: { edge_warning_dismissed: boolean } & Record<string, unknown> };

type Legacy = { path: string; version: string | null };

type Remedy = { label: Key; note?: Key } & { command: string; args?: Record<string, unknown> };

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
    remedy: { label: "healthReinstall", command: "system_open_elsewhere", args: { url: RELEASES } },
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
        <div className="rounded-lg border border-caution/30 bg-caution/[0.07] p-3.5">
          <p className="text-md font-semibold text-caution">
            {t("legacyTitle", { version: found.version ?? "1.x" })}
          </p>
          <p className="mt-1 text-sm text-ink-2">{t("legacyBody")}</p>
          <p className="mt-1 font-mono text-xs break-words text-muted">
            <Wrappable path={found.path} />
          </p>
          <div className="mt-2.5 flex flex-wrap items-center gap-x-3 gap-y-1">
            <button
              type="button"
              onClick={retire}
              className="rounded-md bg-caution px-3 py-1.5 text-sm font-medium text-on-accent"
            >
              {t("legacyGo")}
            </button>
            <button
              type="button"
              onClick={() => setAway(true)}
              className="rounded-md border border-black/[0.12] px-3 py-1.5 text-sm dark:border-white/[0.12]"
            >
              {t("legacyLater")}
            </button>
          </div>
          {problem && (
            <div className="mt-2.5">
              <p className="text-sm text-caution">{problem}</p>
              <button
                type="button"
                onClick={() => invoke("system_reveal_legacy").catch(noop)}
                className="mt-1.5 rounded-md border border-black/[0.12] px-3 py-1.5 text-sm dark:border-white/[0.12]"
              >
                {t("legacyReveal")}
              </button>
            </div>
          )}
        </div>
      )}
      {retired && <p className="text-sm text-good">{t("legacyGone")}</p>}
    </div>
  );
}

function Pending({ state, onState }: { state: SystemState; onState: (next: SystemState) => void }) {
  const t = useWords();
  const { choose, problem } = useChooseUs(onState);
  return (
    <div className="rounded-lg border border-caution/30 bg-caution/[0.07] p-3.5">
      <p className="text-md font-semibold text-caution">{t("pendingTitle")}</p>
      <p className="mt-1 text-sm text-ink-2">{t("pendingBody")}</p>
      <div className="mt-2.5 flex flex-wrap items-center gap-x-3 gap-y-1">
        <button
          type="button"
          onClick={() => choose(state)}
          className="rounded-md bg-caution px-3 py-1.5 text-sm font-medium text-on-accent"
        >
          {t("welcomeLinkGo")}
        </button>
        <button
          type="button"
          onClick={() => invoke("welcome_show").catch(noop)}
          className="text-sm text-accent hover:underline"
        >
          {t("pendingGuide")}
        </button>
      </div>
      {problem && (
        <p role="alert" className="mt-2 text-sm text-danger">
          {problem}
        </p>
      )}
    </div>
  );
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
  // Optional types never decide whether the links arrive here, as in `receivesEverything`.
  const counted = state?.associations.filter((a) => !a.optional) ?? [];
  const held = counted.filter((a) => a.held).length;
  const total = counted.length;
  const ok = state?.is_default ?? false;
  const ailment = state ? AILMENT[state.health] : undefined;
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
  // Launch Services registers bundles, not binaries: a build tree on a Mac has no way in.
  const remedy =
    ailment && !(state?.health === "build_tree" && !platform().buildTreeRegisters)
      ? ailment.remedy
      : null;
  // With nothing broken, all that is missing is the person's choice: asked for up front.
  const pending = state !== null && !ok && !ailment;
  const chosen = useChooseUs(onState);
  const pickHere = () =>
    platform().choosing === "by-its-own-prompt"
      ? run("system_open_default_apps")
      : chosen.choose(state);

  return (
    <>
      <Legacy1x onRetired={() => run("system_state")} />
      {ailment && (
        <div className="rounded-lg border border-caution/30 bg-caution/[0.07] p-3.5">
          <p className="text-md font-semibold text-caution">{t("healthTitle")}</p>
          <p className="mt-1 text-sm text-ink-2">{t(ailment.what)}</p>
          {state?.registered_path && (
            <p className="mt-1 font-mono text-xs break-words text-muted">
              {t("healthPointsAt")}
              <Wrappable path={state.registered_path} />
            </p>
          )}
          {remedy && (
            <div className="mt-2.5 flex flex-wrap items-center gap-x-3 gap-y-1">
              <button
                type="button"
                onClick={() => run(remedy.command, remedy.args)}
                className="rounded-md bg-caution px-3 py-1.5 text-sm font-medium text-on-accent"
              >
                {t(remedy.label)}
              </button>
              {remedy.note && <span className="text-xs text-muted">{t(remedy.note)}</span>}
            </div>
          )}
        </div>
      )}
      {pending && state && <Pending state={state} onState={onState} />}
      <Section title={t("sectionDefault")}>
        <div className="flex items-center gap-2 rounded-lg border border-black/[0.08] bg-black/[0.02] px-3 py-2.5 text-sm dark:border-white/[0.08] dark:bg-white/[0.02]">
          <span
            className={`h-[7px] w-[7px] shrink-0 rounded-full ${ok ? "bg-good" : "bg-caution"}`}
          />
          <span className="flex-1">{ok ? t("defaultYes") : t("defaultNo")}</span>
          <span className="text-muted">{t("associations", { held, total })}</span>
        </div>
        {platform().choosing === "by-its-own-prompt" ? (
          !ok &&
          !pending && (
            <Card>
              <Line title={t("makeDefaultTitle")} note={t("makeDefaultNote")}>
                <button
                  type="button"
                  onClick={() => change("system_set_registered", true)}
                  className="shrink-0 rounded-md bg-accent px-3 py-1.5 text-sm font-medium text-on-accent"
                >
                  {t("makeDefaultGo")}
                </button>
              </Line>
            </Card>
          )
        ) : (
          <Card>
            <Line title={t("offerTitle")} note={t("offerNote")}>
              <Switch
                on={state?.registered ?? false}
                label={t("offerTitle")}
                onChange={(next) => change("system_set_registered", next)}
              />
            </Line>
          </Card>
        )}
        {!ok && (!pending || platform().choosing === "by-its-own-prompt") && (
          <Card>
            <Line title={t("chooseTitle")} note={t("chooseNote")}>
              <button
                type="button"
                onClick={pickHere}
                className="shrink-0 rounded-md border border-black/[0.12] px-3 py-1.5 text-sm dark:border-white/[0.12]"
              >
                {t("chooseGo")}
              </button>
            </Line>
          </Card>
        )}
        {chosen.problem && (
          <p role="alert" className="text-sm text-danger">
            {chosen.problem}
          </p>
        )}
      </Section>

      {state?.edge_installed && noticed && !noticed.prefs.edge_warning_dismissed && (
        <Section title={t("edgeTitle")}>
          <div className="rounded-lg border border-black/[0.08] bg-black/[0.015] p-3.5 text-sm leading-relaxed text-ink-2 dark:border-white/[0.08] dark:bg-white/[0.02]">
            <p>{t("edgeBody")}</p>
            <p className="mt-2">{t("edgeRelief")}</p>
            <button
              type="button"
              onClick={understood}
              className="mt-3 rounded-md border border-black/[0.12] px-3 py-1.5 text-sm font-medium hover:bg-black/[0.04] dark:border-white/[0.12] dark:hover:bg-white/[0.06]"
            >
              {t("edgeUnderstood")}
            </button>
          </div>
        </Section>
      )}
    </>
  );
}

function noop() {}
