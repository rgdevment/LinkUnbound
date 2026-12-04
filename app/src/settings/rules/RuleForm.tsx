import { invoke } from "@tauri-apps/api/core";
import { useEffect, useRef, useState } from "react";
import { type Key, useSpoken, useWords } from "../../i18n";
import { saidPlainly } from "../../refusal";
import AppPicker from "./AppPicker";
import DestinationPicker from "./DestinationPicker";
import Glyph, { BrowserIcon } from "./Glyph";
import { covers, type Destination, isApp, named, type RuleView, unnamed } from "./types";

export type FormKind =
  | "site"
  | "host"
  | "prefix"
  | "suffix"
  | "contains"
  | "url"
  | "app"
  | "file_type";

const KINDS: { id: FormKind; label: Key; hint: Key }[] = [
  { id: "site", label: "ruleNewKindSite", hint: "ruleNewValueSite" },
  { id: "host", label: "ruleNewKindHost", hint: "ruleNewValueHost" },
  { id: "prefix", label: "ruleNewKindPrefix", hint: "ruleNewValuePrefix" },
  { id: "suffix", label: "ruleNewKindSuffix", hint: "ruleNewValueSuffix" },
  { id: "contains", label: "ruleNewKindContains", hint: "ruleNewValueContains" },
  { id: "url", label: "ruleNewKindUrl", hint: "ruleNewValueUrl" },
  { id: "app", label: "ruleNewKindApp", hint: "ruleNewValueApp" },
  { id: "file_type", label: "ruleNewKindFileType", hint: "ruleNewValueFileType" },
];

export type Draft = { kind: FormKind; value: string };

type AppChoice = { id: string; name: string; icon: string | null };

/// A type of document can also go to an app Windows offers for it, after the browsers.
function useAppsFor(kind: FormKind, value: string): Destination[] {
  const [apps, setApps] = useState<Destination[]>([]);
  useEffect(() => {
    if (kind !== "file_type" || value.trim() === "") {
      setApps([]);
      return;
    }
    let current = true;
    const asked = setTimeout(() => {
      void invoke<AppChoice[]>("rules_apps", { kind: value })
        .then((found) => {
          if (!current) return;
          setApps(
            (found ?? []).map((app) => ({
              browserId: app.id,
              profileId: null,
              label: app.name,
              icon: app.icon,
              opensPrivately: false,
            })),
          );
        })
        .catch(() => current && setApps([]));
    }, 200);
    return () => {
      current = false;
      clearTimeout(asked);
    };
  }, [kind, value]);
  return apps;
}

export function draftOf(rule: RuleView): Draft {
  if (rule.source_app && rule.kind === "any") return { kind: "app", value: rule.source_app };
  return { kind: rule.kind === "any" ? "site" : rule.kind, value: rule.covers };
}

export default function RuleForm({
  choices,
  start,
  editing,
  onSaved,
  onCancel,
}: Readonly<{
  choices: Destination[];
  start?: Draft;
  editing?: RuleView;
  onSaved: (rules: RuleView[]) => void;
  onCancel: () => void;
}>) {
  const t = useWords();
  const language = useSpoken();
  const [kind, setKind] = useState<FormKind>(start?.kind ?? "site");
  const [kindChosen, setKindChosen] = useState(false);
  const [value, setValue] = useState(start?.value ?? "");
  const [where, setWhere] = useState(() => {
    if (editing) return named(editing.browser_id, editing.profile_id);
    return choices[0] ? named(choices[0].browserId, choices[0].profileId) : "";
  });
  const [isPrivate, setPrivate] = useState(editing?.private ?? false);
  const [saving, setSaving] = useState(false);
  const [refusal, setRefusal] = useState<string | null>(null);
  const hint = KINDS.find((k) => k.id === kind)?.hint ?? "ruleNewValueSite";
  const apps = useAppsFor(kind, value);
  const offered = kind === "file_type" ? [...choices, ...apps] : choices;
  const destination = offered.find((c) => named(c.browserId, c.profileId) === where);
  // A browser with no private window cannot be asked for one: the box is greyed rather than the
  // rule refused after the fact.
  const opensPrivately = destination?.opensPrivately ?? true;

  // The catalogue is read off the registry and may land after the form opened.
  useEffect(() => {
    if (where === "" && choices[0]) setWhere(named(choices[0].browserId, choices[0].profileId));
  }, [choices, where]);

  // Only a type of document can go to an app: another kind falls back to the first browser.
  useEffect(() => {
    if (kind !== "file_type" && isApp(unnamed(where).browserId) && choices[0]) {
      setWhere(named(choices[0].browserId, choices[0].profileId));
    }
  }, [kind, where, choices]);

  const valueBox = useRef<HTMLInputElement>(null);
  useEffect(() => valueBox.current?.focus(), []);
  // Choosing «from an app» opens its list, and the arrows have to walk that list, not the kinds.
  useEffect(() => {
    if (kindChosen && kind === "app") valueBox.current?.focus();
  }, [kind, kindChosen]);

  const field =
    "rounded-md border border-(--hair) bg-panel px-2.5 py-1.5 text-sm focus-visible:outline-2 focus-visible:outline-offset-1 focus-visible:outline-accent";

  return (
    <form
      aria-label={editing ? t("ruleEdit", { target: covers(editing) }) : t("ruleNewTitle")}
      className={
        editing
          ? "flex flex-col gap-2.5 rounded-[inherit] bg-panel p-3 shadow-[inset_0_0_0_1.5px_var(--accent)]"
          : "flex flex-col gap-2.5 rounded-lg border border-(--hair) bg-card p-3.5"
      }
      onSubmit={(e) => {
        e.preventDefault();
        const { browserId, profileId } = unnamed(where);
        setSaving(true);
        setRefusal(null);
        const asked = {
          kind,
          value,
          browserId,
          profileId,
          private: isPrivate && opensPrivately,
        };
        void invoke<RuleView[]>(
          editing ? "rules_edit" : "rules_add",
          editing ? { id: editing.id, ...asked } : asked,
        )
          .then(onSaved)
          .catch((err: unknown) => setRefusal(saidPlainly(language, err)))
          .finally(() => setSaving(false));
      }}
    >
      {!editing && <p className="text-md font-semibold">{t("ruleNewTitle")}</p>}
      <fieldset className="m-0 flex min-w-0 flex-wrap items-center gap-2 border-0 p-0">
        <legend className="float-left mr-2 text-sm text-muted">{t("ruleNewKind")}</legend>
        <div className="flex flex-wrap gap-0.5 rounded-md bg-(--tile) p-0.5">
          {KINDS.map((k) => (
            <label
              key={k.id}
              className={`rounded px-2 py-1 text-sm whitespace-nowrap has-focus-visible:outline-2 has-focus-visible:outline-accent ${
                kind === k.id ? "bg-panel font-semibold shadow-sm" : "text-ink-2 hover:text-ink"
              }`}
            >
              <input
                type="radio"
                name={`rule-kind-${editing?.id ?? "new"}`}
                value={k.id}
                checked={kind === k.id}
                onChange={() => {
                  setKind(k.id);
                  setKindChosen(true);
                }}
                className="sr-only"
              />
              {t(k.label)}
            </label>
          ))}
        </div>
      </fieldset>
      {kind === "app" ? (
        <AppPicker
          label={t(hint)}
          value={value}
          onChange={setValue}
          editingId={editing?.id}
          startOpen={kindChosen}
          inputRef={valueBox}
        />
      ) : (
        <input
          aria-label={t(hint)}
          value={value}
          placeholder={t(hint)}
          onChange={(e) => setValue(e.target.value)}
          ref={valueBox}
          className={`${field} min-w-0`}
        />
      )}
      <div className="flex flex-wrap items-center gap-x-3 gap-y-2">
        <span className="text-sm text-muted">{t("ruleNewBrowser")}</span>
        <DestinationPicker
          label={t("ruleNewBrowser")}
          choices={offered}
          value={where}
          onChange={setWhere}
          face={
            destination ? (
              <>
                <BrowserIcon src={destination.icon} />
                <span className="truncate">{destination.label}</span>
              </>
            ) : (
              <>
                <span className="text-caution">
                  <Glyph name="warn" />
                </span>
                <span className="truncate">{editing?.browser ?? ""}</span>
              </>
            )
          }
        />
        <label className="flex items-center gap-2 text-sm">
          <input
            type="checkbox"
            checked={isPrivate && opensPrivately}
            disabled={!opensPrivately}
            onChange={(e) => setPrivate(e.target.checked)}
          />
          {t("ruleNewPrivate")}
        </label>
      </div>
      {refusal && (
        <p role="alert" className="rounded-md bg-(--danger-soft) px-3 py-2 text-sm text-danger">
          {refusal}
        </p>
      )}
      {choices.length === 0 && <p className="text-sm text-muted">{t("browsersNone")}</p>}
      <div className="flex flex-wrap items-center gap-2">
        <button
          type="submit"
          disabled={saving || choices.length === 0}
          className="rounded-md bg-accent px-3 py-1.5 text-sm font-medium text-on-accent enabled:hover:bg-accent/85 disabled:opacity-50 focus-visible:outline-2 focus-visible:outline-offset-1 focus-visible:outline-accent"
        >
          {t("save")}
        </button>
        <button
          type="button"
          onClick={onCancel}
          className="rounded-md border border-(--hair) px-3 py-1.5 text-sm hover:bg-black/[0.04] dark:hover:bg-white/[0.06] focus-visible:outline-2 focus-visible:outline-offset-1 focus-visible:outline-accent"
        >
          {t("cancel")}
        </button>
        {editing && <p className="ml-auto text-xs text-muted">{t("ruleEditKeeps")}</p>}
      </div>
    </form>
  );
}
