import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import {
  CATALOGUES,
  choiceOf,
  type Language,
  type Locale,
  languagesIn,
  SYSTEM,
  spoken,
  useSpoken,
  useWords,
} from "../i18n";
import { platform } from "../platform";
import { saidPlainly } from "../refusal";
import { Card, Line, Section, Switch } from "./parts";

type Preferences = {
  schema_version: number;
  /// Read only: Rust writes it from `language` for versions up to 2.9.
  locale: Locale;
  /// The choice: the code of a file in `locales/`, or `system`. Left out, `locale` decides.
  language?: string | null;
  shortcut: string | null;
  notify_on_rule: boolean;
  looks_for_updates: boolean;
  updates_automatically?: boolean | null;
};

type Settings = {
  prefs: Preferences;
  shortcut_held: string | null;
  shortcut_waits?: "needsConfirmation" | "unsupported" | "refused" | "lost" | null;
  language: string;
  installs_here: boolean;
};

const LANGUAGES = languagesIn(CATALOGUES);
const CODES = LANGUAGES.map(({ code }) => code);

const MODIFIERS = new Set(["Control", "Alt", "Shift", "Meta"]);

const RESIDENT_ANSWERS_WITHIN = 1400;

/// A desktop's own dialog waits on the person, so the answer is looked for this long.
const DESKTOP_ANSWERS_WITHIN = 120_000;

const RESIDENT_COMMAND = "linkunbound-shell";

/// Tauri parses the combination, and it wants `Control`, `Super` and the
/// physical key name rather than whatever the layout produced.
function combinationOf(e: React.KeyboardEvent): string | null {
  if (MODIFIERS.has(e.key)) return null;
  const parts: string[] = [];
  if (e.ctrlKey) parts.push("Control");
  if (e.altKey) parts.push("Alt");
  if (e.shiftKey) parts.push("Shift");
  if (e.metaKey) parts.push("Super");

  const named = /^(F\d{1,2}|Space|Escape|Enter|Tab)$/.exec(e.code);
  const key = named ? e.code : /^(?:Key|Digit)(.)$/.exec(e.code)?.[1];
  if (!key) return null;
  if (parts.length === 0 && !named?.[0]?.startsWith("F")) return null;
  parts.push(key);
  return parts.join("+");
}

export default function Application({
  startsWithSystem,
  startupIsOurs,
  onSystem,
  onLanguage,
}: {
  startsWithSystem: boolean;
  startupIsOurs: boolean;
  onSystem: (command: string, enabled: boolean) => void;
  onLanguage: (next: Language) => void;
}) {
  const t = useWords();
  const language = useSpoken();
  const [settings, setSettings] = useState<Settings | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  const [capturing, setCapturing] = useState(false);
  const [settling, setSettling] = useState(0);
  const [askedAt, setAskedAt] = useState<number | null>(null);

  useEffect(() => {
    if (askedAt === null) return;
    const looking = setInterval(() => {
      if (Date.now() - askedAt > DESKTOP_ANSWERS_WITHIN) {
        setAskedAt(null);
        return;
      }
      void invoke<Settings>("prefs_get")
        .then((next) => {
          setSettings(next);
          if (next.shortcut_held !== null) setAskedAt(null);
        })
        .catch(noop);
    }, RESIDENT_ANSWERS_WITHIN);
    return () => clearInterval(looking);
  }, [askedAt]);

  const apply = (patch: Partial<Preferences>) => {
    if (!settings) return;
    void invoke<Settings>("prefs_set", { prefs: { ...settings.prefs, ...patch } })
      .then((next) => {
        setSettings(next);
        onLanguage(spoken(next.language));
        setProblem(null);
        if ("shortcut" in patch) askAgainOnceTheResidentHasIt();
      })
      .catch((e: unknown) => setProblem(saidPlainly(language, e)))
      .finally(() => setCapturing(false));
  };

  const setAutomatically = (on: boolean) => {
    void invoke<Settings>("updates_automatically_set", { on })
      .then((next) => {
        setSettings(next);
        setProblem(null);
      })
      .catch((e: unknown) => setProblem(saidPlainly(language, e)));
  };

  const askAgainOnceTheResidentHasIt = () => {
    setSettling((pending) => pending + 1);
    setTimeout(() => {
      void invoke<Settings>("prefs_get")
        .then((next) => {
          setSettings(next);
          if (next.shortcut_waits === "needsConfirmation") setAskedAt(Date.now());
        })
        .catch(noop)
        .finally(() => setSettling((pending) => pending - 1));
    }, RESIDENT_ANSWERS_WITHIN);
  };

  const confirmShortcut = () => {
    void invoke<Settings>("prefs_shortcut_confirm")
      .then((next) => {
        setSettings(next);
        setAskedAt(Date.now());
      })
      .catch((e: unknown) => setProblem(saidPlainly(language, e)));
  };

  // The portal can drop the shortcut while this window sits in the background.
  useEffect(() => {
    const read = () => {
      void invoke<Settings>("prefs_get").then(setSettings).catch(noop);
    };
    read();
    window.addEventListener("focus", read);
    return () => window.removeEventListener("focus", read);
  }, []);

  if (!settings) return null;
  const { prefs, shortcut_held } = settings;
  const waits = settings.shortcut_waits ?? null;
  const taken = prefs.shortcut !== null && shortcut_held === null && waits === null;
  const heldAs =
    settling === 0 &&
    waits === null &&
    prefs.shortcut !== null &&
    shortcut_held !== null &&
    shortcut_held !== prefs.shortcut
      ? shortcut_held
      : null;
  const shortcutNote =
    waits === "needsConfirmation"
      ? t("shortcutNeedsConfirmation")
      : waits === "refused"
        ? t("shortcutRefused")
        : waits === "lost"
          ? t("shortcutLost")
          : waits === "unsupported"
            ? t("shortcutUnsupported", { command: RESIDENT_COMMAND })
            : taken
              ? t("shortcutTaken")
              : heldAs
                ? t("shortcutHeldAs", { held: heldAs })
                : prefs.shortcut
                  ? t("shortcutHow")
                  : t("shortcutOff");

  return (
    <>
      {problem && (
        <p className="rounded-md bg-danger/10 px-3 py-2 text-sm text-danger">{problem}</p>
      )}

      <Section title={t("appLanguage")}>
        <Card>
          <Line title={t("appLanguageLine")}>
            <select
              aria-label={t("appLanguageLine")}
              value={choiceOf(prefs, CODES)}
              onChange={(e) => apply({ language: e.target.value })}
              className="shrink-0 rounded-md border border-edge bg-card px-2.5 py-1.5 text-sm text-ink"
            >
              <option value={SYSTEM}>{t("localeAuto")}</option>
              {LANGUAGES.map(({ code, name }) => (
                <option key={code} value={code} lang={code}>
                  {name}
                </option>
              ))}
            </select>
          </Line>
        </Card>
      </Section>

      <Section title={t("appStartup")}>
        <Card>
          <Line
            title={t("startupTitle")}
            note={startupIsOurs ? t("startupOurs") : t("startupWindows")}
          >
            <Switch
              on={startsWithSystem}
              disabled={!startupIsOurs}
              label={t("startupTitle")}
              onChange={(next) => onSystem("system_set_startup", next)}
            />
          </Line>
        </Card>
      </Section>

      <Section title={t("appQuick")}>
        <Card>
          <Line title={t("shortcutTitle")} note={shortcutNote}>
            <div className="flex shrink-0 items-center gap-2">
              {(waits === "needsConfirmation" || waits === "refused" || waits === "lost") && (
                <button
                  type="button"
                  onClick={confirmShortcut}
                  className="rounded-md border border-accent px-3 py-1.5 text-sm text-accent"
                >
                  {waits === "refused"
                    ? t("shortcutTryAgain")
                    : waits === "lost"
                      ? t("shortcutReconnect")
                      : t("shortcutConfirm")}
                </button>
              )}
              {waits === "unsupported" && (
                <button
                  type="button"
                  onClick={() => void navigator.clipboard?.writeText(RESIDENT_COMMAND)}
                  className="rounded-md border border-edge px-3 py-1.5 text-sm"
                >
                  {t("shortcutCopyCommand")}
                </button>
              )}
              <button
                type="button"
                disabled={waits === "unsupported"}
                onKeyDown={(e) => {
                  if (!capturing) return;
                  e.preventDefault();
                  if (e.key === "Escape") {
                    setCapturing(false);
                    return;
                  }
                  const next = combinationOf(e);
                  if (next) apply({ shortcut: next });
                }}
                onClick={() => setCapturing(true)}
                onBlur={() => setCapturing(false)}
                className={`min-w-[124px] rounded-md border px-3 py-1.5 text-sm ${
                  capturing
                    ? "border-accent text-accent"
                    : taken
                      ? "border-danger/40 text-danger"
                      : "border-edge"
                }`}
              >
                {capturing ? t("shortcutPress") : (heldAs ?? prefs.shortcut ?? t("shortcutNone"))}
              </button>
              {prefs.shortcut && (
                <button
                  type="button"
                  onClick={() => apply({ shortcut: null })}
                  className="text-sm text-muted"
                >
                  {t("remove")}
                </button>
              )}
            </div>
          </Line>
        </Card>
      </Section>

      {platform().offersUpdates && (
        <Section title={t("appUpdates")}>
          <Card>
            <Line title={t("looksTitle")} note={t("looksNote")}>
              <Switch
                on={prefs.looks_for_updates}
                label={t("looksTitle")}
                onChange={(looks_for_updates) => apply({ looks_for_updates })}
              />
            </Line>
            {settings.installs_here && (
              <Line
                title={t("automaticTitle")}
                note={prefs.looks_for_updates ? t("automaticNote") : t("automaticNeedsLooking")}
              >
                <Switch
                  on={prefs.updates_automatically === true}
                  disabled={!prefs.looks_for_updates}
                  label={t("automaticTitle")}
                  onChange={setAutomatically}
                />
              </Line>
            )}
          </Card>
        </Section>
      )}

      <Section title={t("appRule")}>
        <Card>
          <Line title={t("notifyTitle")} note={t("notifyNote")}>
            <Switch
              on={prefs.notify_on_rule}
              label={t("notifyTitle")}
              onChange={(notify_on_rule) => apply({ notify_on_rule })}
            />
          </Line>
        </Card>
      </Section>
    </>
  );
}

function noop() {}
