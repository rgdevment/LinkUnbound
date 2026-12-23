import { invoke } from "@tauri-apps/api/core";
import { type ReactNode, useEffect, useId, useLayoutEffect, useRef, useState } from "react";
import { type Key, useSpoken, useWords } from "../i18n";
import { saidPlainly } from "../refusal";
import { focusFirst, focusIsLost, focusTitle } from "./focus";
import KeepFocus from "./KeepFocus";
import {
  BareInput,
  Button,
  Card,
  Framed,
  IconButton,
  PageHead,
  Problem,
  Select,
  Text,
} from "./parts";
import Glyph from "./rules/Glyph";
import { ignoreHeldEnter } from "./rules/held";
import ProbeAnswer from "./rules/ProbeAnswer";
import { looksLikeLink, useProbe } from "./rules/probe";
import RuleForm, { type Draft, draftOf } from "./rules/RuleForm";
import RuleRow, { type Verdict } from "./rules/RuleRow";
import {
  type BrowserView,
  covers,
  type Destination,
  destinationsOf,
  FAMILY_LABEL,
  familyOf,
  grouped,
  offeredFor,
  type Removal,
  type Removed,
  type RuleView,
  unnamed,
} from "./rules/types";
import { useToast } from "./Toasts";

type Form = { start: Draft; editing?: RuleView; openedBy: "add" | "answer" | "row" };

/// Where focus goes once what is about to change is drawn.
type Landing = "add" | "search" | "answer" | { row: string; part: "edit" | "delete" };

/// Undo outlives the page: the notice stays while the person goes elsewhere in Settings, or comes
/// back to a list drawn anew, so whichever is on screen hears about it.
const RESTORED = "rule-restored";
type Restored = { rules: RuleView[]; id: string };

function RuleGroup({
  label,
  caution,
  rows,
}: Readonly<{ label: Key; caution?: boolean; rows: ReactNode }>) {
  const t = useWords();
  const id = useId();
  return (
    <section aria-labelledby={id} className="border-hair not-first:border-t">
      <Text
        as="h2"
        id={id}
        kind={caution ? "caution" : "note"}
        className="border-b border-hair px-3.5 pt-[7px] pb-[5px]"
      >
        {t(label)}
      </Text>
      <ul>{rows}</ul>
    </section>
  );
}

export default function Rules() {
  const t = useWords();
  const language = useSpoken();
  const toast = useToast();
  const [rules, setRules] = useState<RuleView[] | null>(null);
  const [choices, setChoices] = useState<Destination[]>([]);
  const [problem, setProblem] = useState<string | null>(null);
  const [refusal, setRefusal] = useState<string | null>(null);
  const [form, setForm] = useState<Form | null>(null);
  const [added, setAdded] = useState<string[]>([]);
  const [query, setQuery] = useState("");
  const [from, setFrom] = useState("");

  const link = looksLikeLink(query) ? query.trim() : null;
  const apps = [...new Set((rules ?? []).flatMap((r) => (r.source_app ? [r.source_app] : [])))];
  // An app whose last rule went away is no longer offered, so it is no longer asked about.
  const fromApp = apps.includes(from) ? from : "";
  const answer = useProbe(link, fromApp, rules);

  const page = useRef<HTMLDivElement>(null);
  const addButton = useRef<HTMLButtonElement>(null);
  const search = useRef<HTMLInputElement>(null);
  const landing = useRef<Landing | null>(null);
  const saving = useRef(false);

  // On every render, because what it waits for may come with any of them.
  useLayoutEffect(() => {
    const to = landing.current;
    landing.current = null;
    if (!to) return;
    const all = [...(page.current?.querySelectorAll<HTMLElement>("[data-row]") ?? [])];
    const place = {
      add: () => addButton.current,
      search: () => search.current,
      answer: () => page.current?.querySelector<HTMLElement>("output button"),
    };
    const found =
      typeof to === "string"
        ? place[to]()
        : all
            .find((row) => row.dataset.row === to.row)
            ?.querySelector<HTMLElement>(`[data-part="${to.part}"]`);
    if (!focusFirst([found]) && focusIsLost()) focusTitle();
  });

  useEffect(() => {
    void invoke<RuleView[]>("rules_list")
      .then(setRules)
      .catch((e: unknown) => setProblem(saidPlainly(language, e)));
  }, [language]);

  useEffect(() => {
    void invoke<BrowserView[]>("browsers_list")
      .then((all) => setChoices(destinationsOf(all)))
      .catch(() => setChoices([]));
  }, []);

  const writing = form !== null;
  useEffect(() => {
    const restored = (event: Event) => {
      const { rules: next, id } = (event as CustomEvent<Restored>).detail;
      if (!writing) landing.current = { row: id, part: "delete" };
      setRules(next);
      setRefusal(null);
    };
    window.addEventListener(RESTORED, restored);
    return () => window.removeEventListener(RESTORED, restored);
  }, [writing]);

  if (problem) {
    return (
      <>
        <PageHead title={t("navRules")} />
        <Problem>{problem}</Problem>
      </>
    );
  }

  if (rules === null) return <PageHead title={t("navRules")} />;

  // A refused change keeps the list on screen and says why above it.
  const refused = (e: unknown) => setRefusal(saidPlainly(language, e));
  const changed = (next: RuleView[]) => {
    setRules(next);
    setRefusal(null);
  };

  const retarget = (rule: RuleView, key: string) =>
    void invoke<RuleView[]>("rules_retarget", { id: rule.id, ...unnamed(key) })
      .then(changed)
      .catch(refused);

  const restore = (removed: Removed, id: string) =>
    void invoke<RuleView[]>("rules_restore", { removed })
      .then((next) => {
        const detail: Restored = { rules: next, id };
        window.dispatchEvent(new CustomEvent(RESTORED, { detail }));
      })
      .catch((e: unknown) => toast({ title: saidPlainly(language, e) }));

  const remove = (rule: RuleView) =>
    void invoke<Removal>("rules_remove", { id: rule.id })
      .then(({ rules: next, removed }) => {
        changed(next);
        if (!removed) return;
        toast({
          title: t("ruleDeleted", { target: covers(rule) || t("kindAny") }),
          note: t("ruleDeletedNote"),
          undo: () => restore(removed, rule.id),
        });
      })
      .catch(refused);

  // The answer of a save closes the form it came from, or says there why it was refused.
  const open = (next: Form) => {
    if (!saving.current) setForm(next);
  };
  const onSaving = (now: boolean) => {
    saving.current = now;
  };

  const cancel = () => {
    if (form?.editing) landing.current = { row: form.editing.id, part: "edit" };
    else if (form) landing.current = form.openedBy === "answer" ? "answer" : "add";
    setForm(null);
  };

  const saved = (next: RuleView[]) => {
    // What a rule covers is its id, so one that covers something else comes back under another.
    const fresh = next.map(({ id }) => id).filter((id) => !rules.some((old) => old.id === id));
    if (form?.editing) {
      const { id } = form.editing;
      const row = next.some((rule) => rule.id === id) ? id : (fresh[0] ?? id);
      landing.current = { row, part: "edit" };
    } else {
      setAdded(fresh);
      if (!link) setQuery("");
      // The answer is about to change, and its button to go.
      landing.current = form?.openedBy === "answer" ? "search" : "add";
    }
    changed(next);
    setForm(null);
    toast({ title: t("ruleSaved") });
  };

  const clear = () => {
    setQuery("");
    setFrom("");
    search.current?.focus();
  };

  const winner = answer.probe?.winner?.id;
  const matches = new Set([winner, ...(answer.probe?.also ?? []).map((rule) => rule.id)]);
  const verdictOf = (rule: RuleView): Verdict => {
    if (!matches.has(rule.id)) return null;
    return rule.id === winner ? "wins" : "also";
  };

  // Everything the search looks at: what a rule covers, its kind, the app, the browser, the profile.
  const said = (rule: RuleView) => {
    const kind = rule.kind === "any" ? familyOf(rule) : rule.kind;
    const { source_app, browser, profile } = rule;
    const shownAs = offeredFor(rule, choices)?.label;
    return [covers(rule), t(FAMILY_LABEL[kind]), source_app, browser, profile, shownAs];
  };
  const typed = query.trim().toLocaleLowerCase();
  const editing = form?.editing?.id;
  const shown = rules.filter(
    (rule) =>
      !typed ||
      rule.id === editing ||
      matches.has(rule.id) ||
      said(rule).some((one) => one?.toLocaleLowerCase().includes(typed)),
  );
  const broken = shown.filter((rule) => !rule.resolved);
  const groups = grouped(shown.filter((rule) => rule.resolved));
  const count =
    shown.length === rules.length
      ? t("rules", { count: rules.length })
      : t("rulesSome", { shown: shown.length, total: rules.length });

  const rowOf = (rule: RuleView) =>
    form && rule.id === editing ? (
      <li key={rule.id} data-row={rule.id} className="border-hair not-first:border-t">
        <RuleForm
          choices={choices}
          start={form.start}
          editing={rule}
          onSaving={onSaving}
          onSaved={saved}
          onCancel={cancel}
        />
      </li>
    ) : (
      <RuleRow
        key={rule.id}
        rule={rule}
        query={query}
        verdict={verdictOf(rule)}
        isNew={added.includes(rule.id)}
        choices={choices}
        onRetarget={(key) => retarget(rule, key)}
        onEdit={() => open({ start: draftOf(rule), editing: rule, openedBy: "row" })}
        onRemove={() => remove(rule)}
      />
    );

  return (
    <>
      <PageHead
        title={t("navRules")}
        note={rules.length > 0 ? `${count}. ${t("rulesOrder")}` : undefined}
      >
        <Button
          ref={addButton}
          kind="primary"
          small
          onClick={() => open({ start: { kind: "site", value: "" }, openedBy: "add" })}
          onKeyDown={ignoreHeldEnter}
        >
          <Glyph name="plus" />
          {t("ruleAdd")}
        </Button>
      </PageHead>
      <Text as="span" kind="note" role="status" className="sr-only">
        {typed && count}
      </Text>
      <div ref={page} className="flex flex-col gap-3">
        {form && !form.editing && (
          <Card open>
            <RuleForm
              key={`${form.start.kind}:${form.start.value}`}
              choices={choices}
              start={form.start}
              onSaving={onSaving}
              onSaved={saved}
              onCancel={cancel}
            />
          </Card>
        )}
        {refusal && <Problem role="alert">{refusal}</Problem>}
        {rules.length > 0 && (
          <div className="flex flex-wrap gap-2">
            <div className="min-w-[240px] flex-1">
              <Framed>
                <Glyph name="search" tone="mut" />
                <BareInput
                  ref={search}
                  type="search"
                  spellCheck={false}
                  aria-label={t("rulesSearch")}
                  placeholder={t("rulesSearchHint")}
                  value={query}
                  onChange={(e) => setQuery(e.target.value)}
                  onKeyDown={(e) => {
                    if (e.key !== "Escape") return;
                    e.preventDefault();
                    clear();
                  }}
                />
                {query && (
                  <IconButton aria-label={t("rulesSearchClear")} onClick={clear} className="-my-1">
                    <Glyph name="x" size={12} />
                  </IconButton>
                )}
              </Framed>
            </div>
            {link && apps.length > 0 && (
              <Select
                aria-label={t("probeFrom")}
                value={fromApp}
                onChange={(e) => setFrom(e.target.value)}
              >
                <option value="">{t("probeFromAny")}</option>
                {apps.map((app) => (
                  <option key={app} value={app}>
                    {t("probeFromApp", { app })}
                  </option>
                ))}
              </Select>
            )}
          </div>
        )}
        {link && rules.length > 0 && (
          <ProbeAnswer
            answer={answer}
            choices={choices}
            onCreate={(start) => open({ start, openedBy: "answer" })}
          />
        )}
        <KeepFocus>
          {broken.length > 0 && (
            <Card open>
              <RuleGroup label="rulesBroken" caution rows={broken.map(rowOf)} />
            </Card>
          )}
          {groups.length > 0 && (
            <Card open>
              {groups.map((group) => (
                <RuleGroup key={group.label} label={group.label} rows={group.rules.map(rowOf)} />
              ))}
            </Card>
          )}
          {rules.length === 0 && (
            <Card>
              <div className="flex flex-col items-center gap-3 px-5 py-7 text-center">
                <Glyph name="rules" size={20} tone="brand" />
                <div>
                  <Text kind="title">{t("rulesEmptyTitle")}</Text>
                  <Text kind="note" className="mt-1 max-w-[46ch]">
                    {t("rulesEmptyBody")}
                  </Text>
                </div>
              </div>
            </Card>
          )}
          {rules.length > 0 && shown.length === 0 && !link && (
            <Card>
              <Text kind="note" className="px-4 py-5 text-center">
                {t("rulesNoneFound")}
              </Text>
            </Card>
          )}
        </KeepFocus>
      </div>
    </>
  );
}
