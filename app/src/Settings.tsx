import { invoke } from "@tauri-apps/api/core";
import { useCallback, useEffect, useRef, useState } from "react";
import { type Key, type Language, REFERENCE, Speaking, spoken, useSpoken, useWords } from "./i18n";
import { platform } from "./platform";
import { saidPlainly } from "./refusal";
import About from "./settings/About";
import Appearance from "./settings/Appearance";
import Application from "./settings/Application";
import Browsers from "./settings/Browsers";
import Defaults, { linksArrive } from "./settings/Defaults";
import Maintenance from "./settings/Maintenance";
import News from "./settings/News";
import Rules from "./settings/Rules";
import { useUpdate } from "./settings/update";
import type { SystemState } from "./system";

type Spoken = { language: string };

type Page = "defaults" | "rules" | "browsers" | "app" | "appearance" | "care" | "about";

type Entry = { id: Page; label: Key; icon: React.ReactNode };

const PAGES: Entry[] = [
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
    id: "defaults",
    label: "navDefaults",
    icon: (
      <>
        <path d="M10 13a5 5 0 0 0 7.5.5l3-3a5 5 0 0 0-7-7l-1.7 1.7" />
        <path d="M14 11a5 5 0 0 0-7.5-.5l-3 3a5 5 0 0 0 7 7l1.7-1.7" />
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
  const [page, setPage] = useState<Page>(() => asked() ?? "browsers");
  // Opened on its own, it starts on Defaults while the links are missing; a page already chosen wins.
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
    if (!linksArrive(state)) setPage("defaults");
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
            flagged={p.id === "defaults" && state !== null && !linksArrive(state)}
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

      {/* A card clips what it holds, so in a full column it would shrink instead of scrolling. */}
      {/* Relative, so nothing placed absolutely inside a page anchors to the window and stretches it. */}
      <main className="scroller relative flex min-w-0 flex-1 flex-col gap-4 p-5 [&>*]:shrink-0">
        {page !== "about" && (
          <h1 className="text-lg font-semibold">
            {t(PAGES.find((p) => p.id === page)?.label ?? "navDefaults")}
          </h1>
        )}
        {problem && (
          <p className="rounded-md bg-danger/10 px-3 py-2 text-sm text-danger">{problem}</p>
        )}
        <BrewRename />
        {page === "defaults" && (
          <Defaults state={state} onState={setState} change={change} run={run} />
        )}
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
      {/* The flag sits on the icon's corner: beside a long name it pushed past the edge on macOS. */}
      <span className="relative shrink-0">
        <svg
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          strokeWidth="1.8"
          strokeLinecap="round"
          className="block h-[15px] w-[15px]"
          aria-hidden="true"
        >
          {tab.icon}
        </svg>
        {flagged && (
          <span
            aria-hidden="true"
            className="absolute -top-0.5 -right-0.5 size-[7px] rounded-full bg-caution"
          />
        )}
      </span>
      <span className="min-w-0 flex-1">{t(tab.label)}</span>
    </button>
  );
}

function noop() {}
