import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import { type Key, useSpoken, useWords } from "../i18n";
import { saidPlainly } from "../refusal";
import ConfirmDialog from "./ConfirmDialog";
import {
  BareInput,
  Button,
  Card,
  Framed,
  IconButton,
  PageHead,
  Pill,
  Problem,
  Section,
  Text,
} from "./parts";
import Glyph from "./rules/Glyph";
import RuleForm, { type Draft, draftOf } from "./rules/RuleForm";
import RuleProbe from "./rules/RuleProbe";
import RuleRow, { KindChip } from "./rules/RuleRow";
import {
  type BrowserView,
  covers,
  type Destination,
  destinationsOf,
  type Family,
  familyOf,
  offeredFor,
  type RuleView,
  unnamed,
} from "./rules/types";

type Filter = "all" | Family | "broken";

const FILTERS: { id: Filter; label: Key }[] = [
  { id: "all", label: "rulesAll" },
  { id: "app", label: "kindFrom" },
  { id: "url", label: "kindUrl" },
  { id: "prefix", label: "kindPrefix" },
  { id: "suffix", label: "kindSuffix" },
  { id: "contains", label: "kindContains" },
  { id: "host", label: "kindHost" },
  { id: "site", label: "kindSite" },
  { id: "file_type", label: "kindFileType" },
];

/// The search looks at everything a row shows: what it covers, the app, the browser, the profile.
function found(rules: RuleView[], query: string, choices: Destination[]): RuleView[] {
  const q = query.trim().toLocaleLowerCase();
  if (!q) return rules;
  return rules.filter((r) =>
    [covers(r), r.source_app, r.browser, r.profile, offeredFor(r, choices)?.label].some((s) =>
      s?.toLocaleLowerCase().includes(q),
    ),
  );
}

function kept(rule: RuleView, filter: Filter): boolean {
  if (filter === "all") return true;
  if (filter === "broken") return !rule.resolved;
  return familyOf(rule) === filter;
}

function RankLine() {
  const t = useWords();
  // The three text kinds share a step: among them the longer text wins.
  const order: Family[][] = [
    ["app"],
    ["url"],
    ["prefix", "suffix", "contains"],
    ["host"],
    ["site"],
  ];
  return (
    <Text kind="note" className="flex flex-wrap items-center gap-1.5">
      <Glyph name="info" />
      <span>{t("rulesRank")}</span>
      {order.map((step, at) => (
        <span key={step.join()} className="flex items-center gap-1.5">
          {at > 0 && <span aria-hidden="true">›</span>}
          {step.map((family) => (
            <KindChip key={family} family={family} />
          ))}
        </span>
      ))}
      <span>{t("rulesRankTie")}</span>
    </Text>
  );
}

export default function Rules() {
  const t = useWords();
  const language = useSpoken();
  const [rules, setRules] = useState<RuleView[] | null>(null);
  const [choices, setChoices] = useState<Destination[]>([]);
  const [problem, setProblem] = useState<string | null>(null);
  const [refusal, setRefusal] = useState<string | null>(null);
  const [asking, setAsking] = useState<RuleView | null>(null);
  const [adding, setAdding] = useState<Draft | null>(null);
  const [editing, setEditing] = useState<string | null>(null);
  const [picking, setPicking] = useState<string | null>(null);
  const [probing, setProbing] = useState(false);
  const [winner, setWinner] = useState<string | null>(null);
  const [query, setQuery] = useState("");
  const [filter, setFilter] = useState<Filter>("all");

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

  // A refused change keeps the list on screen and says why above it.
  const act = (command: string, args: Record<string, unknown>) => {
    void invoke<RuleView[]>(command, args)
      .then((next) => {
        setRules(next);
        setRefusal(null);
      })
      .catch((e: unknown) => setRefusal(saidPlainly(language, e)));
  };

  const head = <PageHead title={t("navRules")} />;

  if (problem) {
    return (
      <>
        {head}
        <Problem>{problem}</Problem>
      </>
    );
  }

  if (rules === null) return head;

  const addButton = (
    <Button kind="primary" small onClick={() => setAdding({ kind: "site", value: "" })}>
      <Glyph name="plus" />
      {t("ruleAdd")}
    </Button>
  );
  const form = adding && (
    <Card open>
      <RuleForm
        key={`${adding.kind}:${adding.value}`}
        choices={choices}
        start={adding}
        onSaved={(next) => {
          setRules(next);
          setAdding(null);
          setRefusal(null);
        }}
        onCancel={() => setAdding(null)}
      />
    </Card>
  );

  if (rules.length === 0) {
    return (
      <>
        {head}
        <div className="flex flex-col gap-3">
          {form}
          {!adding && (
            <Card>
              <div className="flex flex-col items-center gap-3 px-5 py-7 text-center">
                <Glyph name="rules" size={20} tone="brand" />
                <div>
                  <Text kind="title">{t("rulesEmptyTitle")}</Text>
                  <Text kind="note" className="mt-1 max-w-[46ch]">
                    {t("rulesEmptyBody")}
                  </Text>
                </div>
                {addButton}
              </div>
            </Card>
          )}
        </div>
      </>
    );
  }

  const broken = rules.some((r) => !r.resolved);
  // Fixing the last broken rule takes its chip away; the filter must not stay on it.
  const showing = filter === "broken" && !broken ? "all" : filter;
  const searched = found(rules, query, choices);
  const shown = searched.filter((r) => kept(r, showing));
  const count = (f: Filter) => searched.filter((r) => kept(r, f)).length;
  let title = t("rules", { count: rules.length });
  if (shown.length !== rules.length) {
    title = t("rulesSome", { shown: shown.length, total: rules.length });
  }
  const apps = [...new Set(rules.flatMap((r) => (r.source_app ? [r.source_app] : [])))];

  return (
    <>
      {head}
      <div className="flex flex-col gap-3">
        {asking && (
          <ConfirmDialog
            title={t("ruleDeleteTitle", { target: covers(asking) })}
            body={t("ruleDeleteBody")}
            go={t("deleteGo")}
            onConfirm={() => {
              act("rules_remove", { id: asking.id });
              setAsking(null);
            }}
            onCancel={() => setAsking(null)}
          />
        )}
        <Section
          title={title}
          aside={
            <>
              <Button
                small
                aria-pressed={probing}
                onClick={() => {
                  setProbing(!probing);
                  setWinner(null);
                }}
              >
                <Glyph name="flask" />
                {t("probeOpen")}
              </Button>
              {!adding && addButton}
            </>
          }
        >
          <div className="flex flex-col gap-3">
            {probing && (
              <RuleProbe
                rules={rules}
                apps={apps}
                onWinner={setWinner}
                onCreate={setAdding}
                onClose={() => {
                  setProbing(false);
                  setWinner(null);
                }}
              />
            )}
            {form}
            {refusal && <Problem role="alert">{refusal}</Problem>}

            <div className="flex flex-col gap-2">
              <Framed>
                <Glyph name="search" tone="mut" />
                <BareInput
                  type="search"
                  aria-label={t("rulesSearch")}
                  placeholder={t("rulesSearch")}
                  value={query}
                  onChange={(e) => setQuery(e.target.value)}
                />
                {query && (
                  <IconButton
                    aria-label={t("rulesSearchClear")}
                    onClick={() => setQuery("")}
                    className="-my-1"
                  >
                    <Glyph name="x" size={12} />
                  </IconButton>
                )}
              </Framed>
              <fieldset aria-label={t("rulesFilter")} className="flex min-w-0 flex-wrap gap-1">
                {FILTERS.map((f) => (
                  <Pill key={f.id} on={showing === f.id} onClick={() => setFilter(f.id)}>
                    {t(f.label)}
                    <span className="tabular-nums">{count(f.id)}</span>
                  </Pill>
                ))}
                {broken && (
                  <Pill on={showing === "broken"} onClick={() => setFilter("broken")}>
                    <Glyph name="warn" size={12} tone="caution" />
                    {t("rulesBroken")}
                    <span className="tabular-nums">{count("broken")}</span>
                  </Pill>
                )}
              </fieldset>
            </div>
            <RankLine />

            {shown.length === 0 ? (
              <Card>
                <Text kind="note" className="px-4 py-5 text-center">
                  {t("rulesNoneFound")}
                </Text>
              </Card>
            ) : (
              <Card open>
                <ul>
                  {shown.map((rule) =>
                    rule.id === editing ? (
                      <li key={rule.id} className="border-hair not-first:border-t">
                        <RuleForm
                          choices={choices}
                          start={draftOf(rule)}
                          editing={rule}
                          onSaved={(next) => {
                            setRules(next);
                            setEditing(null);
                            setRefusal(null);
                          }}
                          onCancel={() => setEditing(null)}
                        />
                      </li>
                    ) : (
                      <RuleRow
                        key={rule.id}
                        rule={rule}
                        query={query}
                        verdict={rule.id === winner ? "wins" : null}
                        choices={choices}
                        picking={picking === rule.id}
                        onPicking={(open) => setPicking(open ? rule.id : null)}
                        onRetarget={(key) =>
                          act("rules_retarget", { id: rule.id, ...unnamed(key) })
                        }
                        onEdit={() => setEditing(rule.id)}
                        onRemove={() => setAsking(rule)}
                      />
                    ),
                  )}
                </ul>
              </Card>
            )}

            <Text kind="note">{t("rulesFooter")}</Text>
          </div>
        </Section>
      </div>
    </>
  );
}
