import { invoke } from "@tauri-apps/api/core";
import { useEffect, useRef, useState } from "react";
import { type Key, useSpoken, useWords } from "../../i18n";
import { saidPlainly } from "../../refusal";
import { Button, Choice, Input, Problem, Text } from "../parts";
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

  return (
    <form
      aria-label={editing ? t("ruleEdit", { target: covers(editing) }) : t("ruleNewTitle")}
      className={`flex flex-col gap-2.5 ${editing ? "p-3" : "p-3.5"}`}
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
      {!editing && <Text kind="title">{t("ruleNewTitle")}</Text>}
      <div className="flex min-w-0 flex-wrap items-center gap-2">
        <Text as="span" kind="note" aria-hidden="true">
          {t("ruleNewKind")}
        </Text>
        <Choice
          wrap
          options={KINDS}
          value={kind}
          label={t("ruleNewKind")}
          onPick={(next) => {
            setKind(next);
            setKindChosen(true);
          }}
        />
      </div>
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
        <Input
          aria-label={t(hint)}
          value={value}
          placeholder={t(hint)}
          onChange={(e) => setValue(e.target.value)}
          ref={valueBox}
        />
      )}
      <div className="flex flex-wrap items-center gap-x-3 gap-y-2">
        <Text as="span" kind="note">
          {t("ruleNewBrowser")}
        </Text>
        <DestinationPicker
          label={t("ruleNewBrowser")}
          choices={offered}
          value={where}
          onChange={setWhere}
          face={
            destination ? (
              <>
                <BrowserIcon src={destination.icon} />
                <Text as="span" kind="text" className="truncate">
                  {destination.label}
                </Text>
              </>
            ) : (
              <>
                <Glyph name="warn" tone="caution" />
                <Text as="span" kind="text" className="truncate">
                  {editing?.browser ?? ""}
                </Text>
              </>
            )
          }
        />
        <label className="flex items-center gap-2">
          <input
            type="checkbox"
            checked={isPrivate && opensPrivately}
            disabled={!opensPrivately}
            onChange={(e) => setPrivate(e.target.checked)}
          />
          <Text as="span" kind="text">
            {t("ruleNewPrivate")}
          </Text>
        </label>
      </div>
      {refusal && <Problem role="alert">{refusal}</Problem>}
      {choices.length === 0 && <Text kind="note">{t("browsersNone")}</Text>}
      <div className="flex flex-wrap items-center gap-2">
        <Button type="submit" kind="primary" small disabled={saving || choices.length === 0}>
          {t("save")}
        </Button>
        <Button small onClick={onCancel}>
          {t("cancel")}
        </Button>
        {editing && (
          <Text kind="note" className="ml-auto">
            {t("ruleEditKeeps")}
          </Text>
        )}
      </div>
    </form>
  );
}
