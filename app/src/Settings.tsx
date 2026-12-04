import { invoke } from "@tauri-apps/api/core";
import { useCallback, useEffect, useRef, useState } from "react";
import { type Key, type Language, REFERENCE, Speaking, spoken, useSpoken, useWords } from "./i18n";
import { platform } from "./platform";
import { saidPlainly } from "./refusal";
import About from "./settings/About";
import Appearance from "./settings/Appearance";
import Application from "./settings/Application";
import Browsers from "./settings/Browsers";
import Maintenance from "./settings/Maintenance";
import News from "./settings/News";
import { Card, Line, Section, Switch } from "./settings/parts";
import Rules from "./settings/Rules";
import { RELEASES, useUpdate } from "./settings/update";
import { type Health, type SystemState, useChooseUs } from "./system";

type Spoken = { language: string };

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

type Page = "links" | "rules" | "browsers" | "app" | "appearance" | "care" | "about";

type Entry = { id: Page; label: Key; icon: React.ReactNode };

const PAGES: Entry[] = [
  {
    id: "app",
    label: "navApp",
    icon: (
      <>
        <circle cx="12" cy="12" r="3" />
        <path d="M12 2v3M12 19v3M2 12h3M19 12h3M4.9 4.9l2.2 2.2M16.9 16.9l2.2 2.2M19.1 4.9l-2.2 2.2M7.1 16.9l-2.2 2.2" />
      </>
    ),
  },
  {
    id: "appearance",
    label: "navAppearance",
    icon: (
      <>
        <circle cx="12" cy="12" r="9" />
        <path d="M12 3a9 9 0 0 1 0 18z" fill="currentColor" stroke="none" />
      </>
    ),
  },
  {
    id: "browsers",
    label: "navBrowsers",
    icon: (
      <>
        <circle cx="12" cy="12" r="9" />
        <path d="M3 12h18M12 3a15 15 0 0 1 0 18M12 3a15 15 0 0 0 0 18" />
      </>
    ),
  },
  { id: "rules", label: "navRules", icon: <path d="M4 6h16M4 12h11M4 18h7" /> },
  {
    id: "links",
    label: "navLinks",
    icon: (
      <>
        <path d="M10 13a5 5 0 0 0 7.5.5l3-3a5 5 0 0 0-7-7l-1.7 1.7" />
        <path d="M14 11a5 5 0 0 0-7.5-.5l-3 3a5 5 0 0 0 7 7l1.7-1.7" />
      </>
    ),
  },
  {
    id: "care",
    label: "navCare",
    icon: (
      <>
        <path d="M14.7 6.3a1 1 0 0 0 0 1.4l1.6 1.6a1 1 0 0 0 1.4 0l3.8-3.8a6 6 0 0 1-7.9 7.9l-6.9 6.9a2.1 2.1 0 0 1-3-3l6.9-6.9a6 6 0 0 1 7.9-7.9l-3.8 3.8z" />
      </>
    ),
  },
];

/// Kept out of the list and pinned to the foot of the bar: it is where a person looks for it,
/// and it is the one page that is about the program rather than about what it does.
const ABOUT: Entry = {
  id: "about",
  label: "navAbout",
  icon: (
    <>
      <circle cx="12" cy="12" r="9" />
      <path d="M12 16v-4M12 8h.01" />
    </>
  ),
};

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

const CASKS = ["tabear", "tabear-beta"];

function BrewRename() {
  const t = useWords();
  const [cask, setCask] = useState<string | null>(null);

  useEffect(() => {
    if (!platform().findsLeftovers) return;
    void invoke<string | null>("bundle_reinstall")
      .then((said) => setCask(said && CASKS.includes(said) ? said : null))
      .catch(noop);
  }, []);

  if (!cask) return null;

  return (
    <div role="status" className="rounded-lg border border-caution/30 bg-caution/[0.07] p-3.5">
      <p className="text-md font-semibold text-caution">{t("brewTitle")}</p>
      <p className="mt-1 text-sm text-ink-2">{t("brewBody")}</p>
      <p className="mt-2 rounded-md bg-black/[0.05] px-2.5 py-1.5 font-mono text-xs select-all dark:bg-white/[0.06]">
        brew update && brew reinstall --cask {cask}
      </p>
      <button
        type="button"
        onClick={() => setCask(null)}
        className="mt-2.5 rounded-md border border-black/[0.12] px-3 py-1.5 text-sm dark:border-white/[0.12]"
      >
        {t("brewLater")}
      </button>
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

function Links({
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
  const held = state?.associations.filter((a) => a.held).length ?? 0;
  const total = state?.associations.length ?? 0;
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
                onClick={() => run("system_open_default_apps")}
                className="shrink-0 rounded-md border border-black/[0.12] px-3 py-1.5 text-sm dark:border-white/[0.12]"
              >
                {t("chooseGo")}
              </button>
            </Line>
          </Card>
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

export default function Settings() {
  const [language, setLanguage] = useState<Language>(REFERENCE);

  useEffect(() => {
    void invoke<Spoken>("prefs_get")
      .then(({ language }) => setLanguage(spoken(language)))
      .catch(noop);
  }, []);

  useEffect(() => {
    const painted = setTimeout(() => {
      void invoke("settings_painted").catch(noop);
    }, 0);
    return () => clearTimeout(painted);
  }, []);

  // A screen reader picks its voice from this, so leaving it at the document's
  // default reads Spanish with an English engine.
  useEffect(() => {
    document.documentElement.lang = language;
  }, [language]);

  return (
    <Speaking value={language}>
      <Shell onLanguage={setLanguage} />
    </Speaking>
  );
}

function Shell({ onLanguage }: { onLanguage: (next: Language) => void }) {
  const t = useWords();
  const language = useSpoken();
  const { ready, nothingNewer, step, look, settled } = useUpdate();
  const [page, setPage] = useState<Page>(() => asked() ?? "app");
  // Opened on its own, it starts on Links while they are missing; a page already chosen wins.
  const placed = useRef(asked() !== null);
  const pick = useCallback((next: Page) => {
    placed.current = true;
    setPage(next);
  }, []);
  useEffect(() => {
    const follow = () => {
      const next = asked();
      if (next) pick(next);
    };
    window.addEventListener("hashchange", follow);
    return () => window.removeEventListener("hashchange", follow);
  }, [pick]);
  const [state, setState] = useState<SystemState | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  const [starring, setStarring] = useState(false);

  useEffect(() => {
    if (!state || placed.current) return;
    placed.current = true;
    if (!state.is_default) setPage("links");
  }, [state]);

  // Choosing the default browser happens in Windows, not here, so the answer to «does Windows
  // send links our way» changes while this window is in the background. Asked again every time
  // it comes back, or it keeps showing what was true when it opened.
  useEffect(() => {
    const ask = () => {
      void invoke<SystemState>("system_state").then(setState).catch(noop);
    };
    ask();
    window.addEventListener("focus", ask);
    return () => window.removeEventListener("focus", ask);
  }, []);

  useEffect(() => {
    void invoke<boolean>("star_due").then(setStarring).catch(noop);
  }, []);

  const change = useCallback(
    (command: string, enabled: boolean) => {
      setProblem(null);
      void invoke<SystemState>(command, { enabled })
        .then(setState)
        .catch((e: unknown) => setProblem(saidPlainly(language, e)));
    },
    [language],
  );

  const run = useCallback(
    (command: string, args?: Record<string, unknown>) => {
      setProblem(null);
      void (args ? invoke<SystemState | null>(command, args) : invoke<SystemState | null>(command))
        .then((next) => {
          if (next) setState(next);
        })
        .catch((e: unknown) => setProblem(saidPlainly(language, e)));
    },
    [language],
  );

  return (
    <div className="flex h-full bg-panel text-ink">
      <nav
        aria-label={t("navLabel")}
        className="flex w-44 shrink-0 flex-col gap-0.5 border-r border-hair bg-black/[0.02] p-2 dark:bg-white/[0.02]"
      >
        {PAGES.map((p) => (
          <Tab
            key={p.id}
            tab={p}
            on={page}
            onPick={pick}
            flagged={p.id === "links" && state !== null && !state.is_default}
          />
        ))}
        <div className="mt-auto flex flex-col gap-0.5">
          {ready && (
            <button
              type="button"
              onClick={() => pick("about")}
              aria-label={`${t("navAbout")} · ${t("updateWaiting")}`}
              className="flex items-center gap-1.5 rounded-md bg-accent/[0.11] px-2.5 py-1.5 text-xs font-medium text-accent dark:bg-accent/[0.16]"
            >
              <span aria-hidden="true" className="h-1.5 w-1.5 rounded-full bg-current" />
              {t("updateGoTo", { version: ready.version })}
            </button>
          )}
          <Tab tab={ABOUT} on={page} onPick={pick} />
        </div>
      </nav>

      <main className="scroller flex min-w-0 flex-1 flex-col gap-4 p-5">
        {page !== "about" && (
          <h1 className="text-lg font-semibold">
            {t(PAGES.find((p) => p.id === page)?.label ?? "navLinks")}
          </h1>
        )}
        {problem && (
          <p className="rounded-md bg-danger/10 px-3 py-2 text-sm text-danger">{problem}</p>
        )}
        <BrewRename />
        {page === "links" && <Links state={state} onState={setState} change={change} run={run} />}
        {page === "rules" && <Rules />}
        {page === "browsers" && <Browsers />}
        {page === "app" && (
          <Application
            startsWithSystem={state?.starts_with_system ?? false}
            startupIsOurs={state?.startup_is_ours ?? true}
            onSystem={change}
            onLanguage={onLanguage}
          />
        )}
        {page === "appearance" && <Appearance />}
        {page === "care" && <Maintenance />}
        {page === "about" && (
          <About
            ready={ready}
            nothingNewer={nothingNewer}
            step={step}
            starring={starring}
            onStarSettled={() => setStarring(false)}
            onSettled={settled}
            onLook={look}
          />
        )}
      </main>
      <News />
    </div>
  );
}

/// The resident opens settings on the browsers, with `#browsers`, to add one.
function asked(): Page | null {
  const said = window.location.hash.slice(1);
  return [...PAGES, ABOUT].some((p) => p.id === said) ? (said as Page) : null;
}

function Tab({
  tab,
  on,
  onPick,
  flagged = false,
}: {
  tab: Entry;
  on: Page;
  onPick: (next: Page) => void;
  flagged?: boolean;
}) {
  const t = useWords();
  const here = tab.id === on;
  return (
    <button
      type="button"
      aria-current={here ? "page" : undefined}
      onClick={() => onPick(tab.id)}
      className={`flex items-center gap-2.5 rounded-md px-2.5 py-[7px] text-left text-md transition ${
        here
          ? "bg-accent/[0.11] font-semibold text-accent dark:bg-accent/[0.16]"
          : "text-muted hover:bg-black/[0.04] hover:text-inherit dark:hover:bg-white/[0.06]"
      }`}
    >
      <svg
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        strokeWidth="1.8"
        strokeLinecap="round"
        className="h-[15px] w-[15px] shrink-0"
        aria-hidden="true"
      >
        {tab.icon}
      </svg>
      <span className="flex-1">{t(tab.label)}</span>
      {flagged && (
        <span aria-hidden="true" className="size-[7px] shrink-0 rounded-full bg-caution" />
      )}
    </button>
  );
}

function noop() {}
