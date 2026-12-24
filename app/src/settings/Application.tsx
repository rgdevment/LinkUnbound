import { invoke } from "@tauri-apps/api/core";
import { useEffect, useId, useRef, useState } from "react";
import {
  CATALOGUES,
  choiceOf,
  type Key,
  type Language,
  type Locale,
  languagesIn,
  SYSTEM,
  spoken,
  useSpoken,
  useWords,
  type Words,
} from "../i18n";
import { platform } from "../platform";
import { saidPlainly } from "../refusal";
import KeepFocus from "./KeepFocus";
import { useTell } from "./Live";
import {
  Button,
  Card,
  Input,
  Line,
  PageHead,
  type Refusal,
  Section,
  Select,
  Switch,
  Text,
} from "./parts";
import { onReturn } from "./returning";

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
  update_source?: string | null;
};

type Waits = "needsConfirmation" | "unsupported" | "refused" | "lost";

type Settings = {
  prefs: Preferences;
  shortcut_held: string | null;
  shortcut_waits?: Waits | null;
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

/// What the desktop still waits for, said on the shortcut's line.
const WAITING_NOTES: Record<Exclude<Waits, "unsupported">, Key> = {
  needsConfirmation: "shortcutNeedsConfirmation",
  refused: "shortcutRefused",
  lost: "shortcutLost",
};

/// The button that asks the desktop again, worded for why it has to.
const ASKING_AGAIN: Partial<Record<Waits, Key>> = {
  needsConfirmation: "shortcutConfirm",
  refused: "shortcutTryAgain",
  lost: "shortcutReconnect",
};

type ShortcutState = {
  capturing: boolean;
  shortcut: string | null;
  waits: Waits | null;
  taken: boolean;
  heldAs: string | null;
};

function shortcutNoteOf(
  t: Words,
  { shortcut, waits, taken, heldAs, capturing }: ShortcutState,
): string | undefined {
  if (capturing) return t("shortcutCapturing");
  if (waits === "unsupported") return t("shortcutUnsupported", { command: RESIDENT_COMMAND });
  if (waits) return t(WAITING_NOTES[waits]);
  if (taken) return t("shortcutTaken");
  if (heldAs) return t("shortcutHeldAs", { held: heldAs });
  return shortcut ? undefined : t("shortcutOff");
}

/// The key the desktop holds, when it took another than the one asked for.
function heldAsOf(settings: Settings, settling: number): string | null {
  const held = settings.shortcut_held;
  const wanted = settings.prefs.shortcut;
  const differs = wanted !== null && held !== null && held !== wanted;
  return settling === 0 && !settings.shortcut_waits && differs ? held : null;
}

/// What was asked for and refused: its line says why.
type Spot = "language" | "startup" | "shortcut" | "notify" | "looks" | "automatic" | "source";

function ShortcutLine({
  state,
  refusal,
  setCapturing,
  apply,
  askAgain,
}: {
  state: ShortcutState;
  refusal?: Refusal;
  setCapturing: (on: boolean) => void;
  apply: (patch: Partial<Preferences>) => void;
  askAgain: () => void;
}) {
  const t = useWords();
  const tell = useTell();
  const { shortcut, waits, taken, heldAs, capturing } = state;
  const asking = waits ? ASKING_AGAIN[waits] : undefined;
  const name = heldAs ?? shortcut ?? t("shortcutNone");
  return (
    <Line title={t("shortcutTitle")} note={shortcutNoteOf(t, state)} refusal={refusal}>
      {/* A row, so the button that leaves once it is pressed hands its focus to the next one. */}
      <fieldset
        data-row="shortcut"
        aria-label={t("shortcutTitle")}
        className="flex shrink-0 items-center gap-2"
      >
        {asking && (
          <Button small onClick={askAgain}>
            {t(asking)}
          </Button>
        )}
        {waits === "unsupported" && (
          <Button small onClick={() => void navigator.clipboard?.writeText(RESIDENT_COMMAND)}>
            {t("shortcutCopyCommand")}
          </Button>
        )}
        <Button
          small
          aria-describedby={refusal?.id}
          disabled={waits === "unsupported"}
          onKeyDown={(e) => {
            if (!capturing) return;
            // Tab goes on to the next control; with Ctrl or Alt it is a combination like any other.
            if (e.key === "Tab" && !(e.ctrlKey || e.altKey || e.metaKey)) {
              setCapturing(false);
              return;
            }
            e.preventDefault();
            if (e.key === "Escape") {
              setCapturing(false);
              return;
            }
            const next = combinationOf(e);
            if (next) apply({ shortcut: next });
          }}
          onClick={() => {
            setCapturing(true);
            tell(t("shortcutCapturing"));
          }}
          onBlur={() => setCapturing(false)}
          className="min-w-[124px]"
        >
          {capturing ? (
            t("shortcutPress")
          ) : taken ? (
            <Text as="span" kind="problem">
              {name}
            </Text>
          ) : (
            name
          )}
        </Button>
        {shortcut && (
          <Button kind="ghost" small onClick={() => apply({ shortcut: null })}>
            {t("remove")}
          </Button>
        )}
      </fieldset>
    </Line>
  );
}

export default function Application({
  startsWithSystem,
  startupIsOurs,
  onSystem,
  onLanguage,
}: {
  startsWithSystem: boolean;
  startupIsOurs: boolean;
  onSystem: (command: string, enabled: boolean, refused: (why: string) => void) => void;
  onLanguage: (next: Language) => void;
}) {
  const t = useWords();
  const language = useSpoken();
  const [settings, setSettings] = useState<Settings | null>(null);
  const [refused, setRefused] = useState<{ at: Spot; said: string } | null>(null);
  const refusalId = useId();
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

  // Asked again once the resident has had time to claim the new shortcut.
  useEffect(() => {
    if (settling === 0) return;
    let current = true;
    const asking = setTimeout(() => {
      void invoke<Settings>("prefs_get")
        .then((next) => {
          if (!current) return;
          setSettings(next);
          if (next.shortcut_waits === "needsConfirmation") setAskedAt(Date.now());
        })
        .catch(noop)
        .finally(() => current && setSettling(0));
    }, RESIDENT_ANSWERS_WITHIN);
    return () => {
      current = false;
      clearTimeout(asking);
    };
  }, [settling]);

  // Emptied before asking, so the same refusal said twice is read out twice.
  const asking = (at: Spot) => {
    setRefused(null);
    return (e: unknown) => setRefused({ at, said: saidPlainly(language, e) });
  };
  const refusalAt = (at: Spot): Refusal | undefined =>
    refused?.at === at ? { id: refusalId, said: refused.said } : undefined;

  const apply = (at: Spot, patch: Partial<Preferences>) => {
    if (!settings) return;
    const refuse = asking(at);
    void invoke<Settings>("prefs_set", { prefs: { ...settings.prefs, ...patch } })
      .then((next) => {
        setSettings(next);
        onLanguage(spoken(next.language));
        if ("shortcut" in patch) setSettling((change) => change + 1);
      })
      .catch(refuse)
      .finally(() => setCapturing(false));
  };

  const setAutomatically = (on: boolean) => {
    void invoke<Settings>("updates_automatically_set", { on })
      .then(setSettings)
      .catch(asking("automatic"));
  };

  const setSource = (source: string) => {
    void invoke<Settings>("update_source_set", { source: source.trim() || null })
      .then(setSettings)
      .catch(asking("source"));
  };

  const confirmShortcut = () => {
    void invoke<Settings>("prefs_shortcut_confirm")
      .then((next) => {
        setSettings(next);
        setAskedAt(Date.now());
      })
      .catch(asking("shortcut"));
  };

  // The portal can drop the shortcut while this window sits in the background.
  useEffect(() => {
    const read = () => {
      void invoke<Settings>("prefs_get").then(setSettings).catch(noop);
    };
    read();
    return onReturn(read);
  }, []);

  if (!settings) return <PageHead title={t("navApp")} />;
  const { prefs, shortcut_held } = settings;
  const waits = settings.shortcut_waits ?? null;
  const shortcutState: ShortcutState = {
    capturing,
    shortcut: prefs.shortcut,
    waits,
    taken: prefs.shortcut !== null && shortcut_held === null && waits === null,
    heldAs: heldAsOf(settings, settling),
  };

  return (
    <KeepFocus>
      <PageHead title={t("navApp")} />

      <Section title={t("appGeneral")}>
        <Card>
          <Line title={t("appLanguage")} refusal={refusalAt("language")}>
            <Select
              aria-label={t("appLanguageLine")}
              aria-describedby={refusalAt("language")?.id}
              value={choiceOf(prefs, CODES)}
              onChange={(e) => apply("language", { language: e.target.value })}
            >
              <option value={SYSTEM}>{t("localeAuto")}</option>
              {LANGUAGES.map(({ code, name }) => (
                <option key={code} value={code} lang={code}>
                  {name}
                </option>
              ))}
            </Select>
          </Line>
          <Line
            title={t("startupTitle")}
            note={startupIsOurs ? t("startupOurs") : t("startupWindows")}
            refusal={refusalAt("startup")}
          >
            <Switch
              on={startsWithSystem}
              disabled={!startupIsOurs}
              label={t("startupTitle")}
              describedBy={refusalAt("startup")?.id}
              onChange={(next) => onSystem("system_set_startup", next, asking("startup"))}
            />
          </Line>
          <ShortcutLine
            state={shortcutState}
            refusal={refusalAt("shortcut")}
            setCapturing={(on) => {
              // The line has to say what to press, not why the last one was refused.
              if (on) setRefused(null);
              setCapturing(on);
            }}
            apply={(patch) => apply("shortcut", patch)}
            askAgain={confirmShortcut}
          />
          <Line title={t("notifyTitle")} note={t("notifyNote")} refusal={refusalAt("notify")}>
            <Switch
              on={prefs.notify_on_rule}
              label={t("notifyTitle")}
              describedBy={refusalAt("notify")?.id}
              onChange={(notify_on_rule) => apply("notify", { notify_on_rule })}
            />
          </Line>
        </Card>
      </Section>

      {platform().offersUpdates && (
        <Section title={t("appUpdates")}>
          <Card>
            <Line title={t("looksTitle")} note={t("looksNote")} refusal={refusalAt("looks")}>
              <Switch
                on={prefs.looks_for_updates}
                label={t("looksTitle")}
                describedBy={refusalAt("looks")?.id}
                onChange={(looks_for_updates) => apply("looks", { looks_for_updates })}
              />
            </Line>
            {settings.installs_here && (
              <Line
                title={t("automaticLine")}
                note={prefs.looks_for_updates ? t("automaticNote") : t("automaticNeedsLooking")}
                refusal={refusalAt("automatic")}
              >
                <Switch
                  on={prefs.updates_automatically === true}
                  disabled={!prefs.looks_for_updates}
                  label={t("automaticTitle")}
                  describedBy={refusalAt("automatic")?.id}
                  onChange={setAutomatically}
                />
              </Line>
            )}
            <SourceLine
              kept={prefs.update_source ?? ""}
              refusal={refusalAt("source")}
              save={setSource}
              onEdit={() => refusalAt("source") && setRefused(null)}
            />
          </Card>
        </Section>
      )}
    </KeepFocus>
  );
}

function SourceLine({
  kept,
  refusal,
  save,
  onEdit,
}: {
  kept: string;
  refusal?: Refusal;
  save: (source: string) => void;
  onEdit: () => void;
}) {
  const t = useWords();
  const [draft, setDraft] = useState(kept);
  const [seen, setSeen] = useState(kept);
  const field = useRef<HTMLInputElement>(null);
  // Not in an effect: it would run after the first keystroke and undo it.
  if (seen !== kept) {
    setSeen(kept);
    setDraft(kept);
  }
  const changed = draft.trim() !== kept;
  return (
    <Line title={t("sourceTitle")} note={t("sourceNote")} refusal={refusal}>
      <form
        noValidate
        className="flex shrink-0 items-center gap-2"
        onSubmit={(e) => {
          e.preventDefault();
          if (!changed) return;
          // Saved, the button turns off and would drop the focus.
          field.current?.focus();
          save(draft);
        }}
      >
        <Input
          ref={field}
          type="url"
          inputMode="url"
          spellCheck={false}
          aria-label={t("sourceTitle")}
          aria-invalid={refusal !== undefined}
          aria-describedby={refusal?.id}
          wrong={refusal !== undefined}
          placeholder="https://"
          value={draft}
          onChange={(e) => {
            setDraft(e.target.value);
            onEdit();
          }}
          className="w-56"
        />
        <Button type="submit" small disabled={!changed}>
          {t("sourceSave")}
        </Button>
      </form>
    </Line>
  );
}

function noop() {}
