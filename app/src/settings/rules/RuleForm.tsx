import { invoke } from "@tauri-apps/api/core";
import { useEffect, useRef, useState } from "react";
import { type Key, useSpoken, useWords } from "../../i18n";
import { saidPlainly } from "../../refusal";
import DestinationFace from "../DestinationFace";
import MenuButton from "../MenuButton";
import { Button, Input, Problem, Text } from "../parts";
import AppPicker from "./AppPicker";
import DestinationPicker from "./DestinationPicker";
import Glyph from "./Glyph";
import { ignoreHeldEnter } from "./held";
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
  onSaving,
  onSaved,
  onCancel,
}: Readonly<{
  choices: Destination[];
  start?: Draft;
  editing?: RuleView;
  onSaving?: (saving: boolean) => void;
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
  const nowSaving = (now: boolean) => {
    setSaving(now);
    onSaving?.(now);
  };
  const [refusal, setRefusal] = useState<string | null>(null);
  const { label: kindLabel, hint } = KINDS.find((k) => k.id === kind) ?? KINDS[0];
  const apps = useAppsFor(kind, value);
  const offered = kind === "file_type" ? [...choices, ...apps] : choices;
  const destination = offered.find((c) => named(c.browserId, c.profileId) === where);
  // Not offered any more: named as the rule had it, on screen and in the label of its button.
  const lost = editing && !destination ? (editing.browser ?? t("ruleBrowserGone")) : null;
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
  // Choosing «from an app» opens its list, and the arrows have to walk that list.
  useEffect(() => {
    if (kindChosen && kind === "app") valueBox.current?.focus();
  }, [kind, kindChosen]);

  // What is on its way is saved all the same, so there is nothing left to cancel.
  const leave = () => {
    if (!saving) onCancel();
  };

  return (
    <form
      aria-label={editing ? t("ruleEdit", { target: covers(editing) }) : t("ruleNewTitle")}
      className="flex flex-col gap-2.5 p-3.5"
      // A list open inside keeps its own Escape.
      onKeyDown={(e) => {
        // Still held from opening the form or from picking an app: it would send it.
        ignoreHeldEnter(e);
        if (e.key !== "Escape") return;
        e.preventDefault();
        leave();
      }}
      onSubmit={(e) => {
        e.preventDefault();
        if (saving) return;
        const { browserId, profileId } = unnamed(where);
        nowSaving(true);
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
          .finally(() => nowSaving(false));
      }}
    >
      {!editing && <Text kind="title">{t("ruleNewTitle")}</Text>}
      <div className="flex flex-wrap items-center gap-2">
        <Text as="span" kind="note" aria-hidden="true">
          {t("ruleNewKind")}
        </Text>
        <MenuButton
          look="value"
          label={`${t("ruleNewKind")}: ${t(kindLabel)}`}
          items={KINDS.map(({ id, label }) => ({ id, label: t(label), checked: id === kind }))}
          onPick={(id) => {
            setKind(id as FormKind);
            setKindChosen(true);
          }}
        >
          <Text as="span" kind="text">
            {t(kindLabel)}
          </Text>
        </MenuButton>
        <div className="min-w-[220px] flex-1">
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
              className="w-full"
            />
          )}
        </div>
      </div>
      <div className="flex flex-wrap items-center gap-x-3 gap-y-2">
        <Text as="span" kind="note">
          {t("ruleNewBrowser")}
        </Text>
        <DestinationPicker
          label={lost ? `${t("ruleNewBrowser")}: ${lost}` : t("ruleNewBrowser")}
          choices={offered}
          value={where}
          onChange={setWhere}
          face={
            destination ? (
              <DestinationFace {...destination} />
            ) : (
              <>
                <Glyph name="warn" tone="caution" />
                <DestinationFace label={lost ?? ""} icon={null} gone />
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
      <div className="flex justify-end gap-2">
        <Button small aria-disabled={saving} onClick={leave}>
          {t("cancel")}
        </Button>
        <Button
          type="submit"
          kind="primary"
          small
          aria-disabled={saving}
          disabled={choices.length === 0}
        >
          {t("save")}
        </Button>
      </div>
    </form>
  );
}
