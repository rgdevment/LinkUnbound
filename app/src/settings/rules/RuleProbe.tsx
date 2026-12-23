import { invoke } from "@tauri-apps/api/core";
import { useEffect, useId, useRef, useState } from "react";
import { useSpoken, useWords } from "../../i18n";
import { saidPlainly } from "../../refusal";
import { Button, Card, IconButton, Input, Problem, Select, Text } from "../parts";
import Glyph from "./Glyph";
import type { Draft } from "./RuleForm";
import RuleRow, { Where } from "./RuleRow";
import { covers, FAMILY_LABEL, familyOf, type Probe, type RuleView } from "./types";

/// The resident asks the same `RuleSet`, so the answer here cannot drift from what it does.
export default function RuleProbe({
  rules,
  apps,
  onWinner,
  onCreate,
  onClose,
}: Readonly<{
  rules: RuleView[];
  apps: string[];
  onWinner: (id: string | null) => void;
  onCreate: (draft: Draft) => void;
  onClose: () => void;
}>) {
  const t = useWords();
  const language = useSpoken();
  const [url, setUrl] = useState("");
  const [from, setFrom] = useState("");
  const [probe, setProbe] = useState<Probe | null>(null);
  const [refusal, setRefusal] = useState<string | null>(null);
  // An app whose last rule went away is no longer offered, so it is no longer asked about.
  const fromApp = apps.includes(from) ? from : "";
  const box = useRef<HTMLInputElement>(null);
  const origin = useId();
  useEffect(() => box.current?.focus(), []);

  // `rules` is a dependency on purpose: a rule added or edited changes the answer.
  // biome-ignore lint/correctness/useExhaustiveDependencies: see above
  useEffect(() => {
    let current = true;
    if (!url.trim()) {
      setProbe(null);
      setRefusal(null);
      onWinner(null);
      return;
    }
    const asking = setTimeout(() => {
      void invoke<Probe>("rules_probe", { url, fromApp: fromApp || null })
        .then((answer) => {
          if (!current) return;
          setProbe(answer);
          setRefusal(null);
          onWinner(answer.winner?.id ?? null);
        })
        .catch((err: unknown) => {
          if (!current) return;
          setProbe(null);
          setRefusal(saidPlainly(language, err));
          onWinner(null);
        });
    }, 200);
    return () => {
      current = false;
      clearTimeout(asking);
    };
  }, [url, fromApp, rules, language]);

  const named = (rule: RuleView) => `${t(FAMILY_LABEL[familyOf(rule)])} · ${covers(rule)}`;
  const reason = (winner: RuleView, why: Probe["why"], next: RuleView | undefined) => {
    if (why === "origin") return t("probeWhyOrigin", { rule: named(winner) });
    if (why === "narrower" && next)
      return t("probeWhyNarrower", { rule: named(winner), other: named(next) });
    if (why === "earlier" && next)
      return t("probeWhyEarlier", { rule: named(winner), other: named(next) });
    return t("probeWhyAlone", { rule: named(winner) });
  };

  return (
    <section aria-label={t("probeOpen")}>
      <Card>
        <div className="flex flex-col gap-2.5 px-3.5 py-3">
          <div className="flex items-center gap-2">
            <Glyph name="flask" size={15} />
            <Text kind="title" className="flex-1">
              {t("probeOpen")}
            </Text>
            <IconButton aria-label={t("probeClose")} onClick={onClose}>
              <Glyph name="x" size={13} />
            </IconButton>
          </div>
          <div className="flex flex-wrap gap-2">
            <Input
              ref={box}
              aria-label={t("probeUrl")}
              placeholder={t("probePlaceholder")}
              value={url}
              onChange={(e) => setUrl(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === "Escape") onClose();
              }}
              className="min-w-[240px] flex-1"
            />
            {apps.length > 0 && (
              <label htmlFor={origin} className="flex items-center gap-2">
                <Text as="span" kind="note">
                  {t("kindFrom")}
                </Text>
                <Select id={origin} value={fromApp} onChange={(e) => setFrom(e.target.value)}>
                  <option value="">{t("probeFromAny")}</option>
                  {apps.map((app) => (
                    <option key={app} value={app}>
                      {app}
                    </option>
                  ))}
                </Select>
              </label>
            )}
          </div>
          {refusal && <Problem>{refusal}</Problem>}
          {probe && (
            <output className="flex flex-col gap-1 border-t border-hair pt-2.5">
              {probe.winner ? (
                <>
                  <Text as="span" kind="title" className="flex flex-wrap items-center gap-2">
                    {probe.winner.resolved ? (
                      <>
                        {t("probeOpensIn")}
                        <span className="flex items-center gap-1.5">
                          <Where rule={probe.winner} />
                        </span>
                        {probe.winner.private && (
                          <Text as="span" kind="note">
                            {t("rulePrivate")}
                          </Text>
                        )}
                      </>
                    ) : (
                      <>
                        <Glyph name="warn" size={16} tone="caution" />
                        {t("probeGone", { browser: probe.winner.browser })}
                      </>
                    )}
                  </Text>
                  <Text as="span" kind="note" className="block">
                    {reason(probe.winner, probe.why, probe.also[0])}
                  </Text>
                </>
              ) : (
                <>
                  <Text as="span" kind="title" className="flex items-center gap-2">
                    <Glyph name="info" size={16} />
                    {t("probeNone")}
                  </Text>
                  <Text as="span" kind="note" className="block">
                    {t("probeNoneBody")}{" "}
                    <Button
                      kind="ghost"
                      small
                      onClick={() =>
                        onCreate(
                          probe.file_type
                            ? { kind: "file_type", value: probe.file_type }
                            : { kind: "site", value: probe.site },
                        )
                      }
                    >
                      {t("probeCreate", {
                        target: probe.file_type ? `.${probe.file_type}` : probe.site,
                      })}
                    </Button>
                  </Text>
                </>
              )}
            </output>
          )}
          {probe?.winner && (
            <ul aria-label={t("probeMatches")} className="-mx-3.5 -mb-3 border-t border-hair">
              <RuleRow rule={probe.winner} verdict="wins" />
              {probe.also.map((rule) => (
                <RuleRow key={rule.id} rule={rule} verdict="also" />
              ))}
            </ul>
          )}
        </div>
      </Card>
    </section>
  );
}
