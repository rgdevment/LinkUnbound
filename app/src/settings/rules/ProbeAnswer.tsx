import { useWords } from "../../i18n";
import { Button, Card, Problem, Text } from "../parts";
import Glyph from "./Glyph";
import { ignoreHeldEnter } from "./held";
import type { Answer } from "./probe";
import type { Draft } from "./RuleForm";
import { Where } from "./RuleRow";
import {
  covers,
  type Destination,
  FAMILY_LABEL,
  familyOf,
  type Probe,
  type RuleView,
} from "./types";

/// Where the link in the search would open, and why.
export default function ProbeAnswer({
  answer: { probe, refusal },
  choices,
  onCreate,
}: Readonly<{ answer: Answer; choices: Destination[]; onCreate: (draft: Draft) => void }>) {
  const t = useWords();

  const named = (rule: RuleView) =>
    [t(FAMILY_LABEL[familyOf(rule)]), covers(rule)].filter(Boolean).join(" · ");
  const reason = (winner: RuleView, why: Probe["why"], next: RuleView | undefined) => {
    if (why === "origin") return t("probeWhyOrigin", { rule: named(winner) });
    if (why === "narrower" && next)
      return t("probeWhyNarrower", { rule: named(winner), other: named(next) });
    if (why === "earlier" && next)
      return t("probeWhyEarlier", { rule: named(winner), other: named(next) });
    return t("probeWhyAlone", { rule: named(winner) });
  };

  const create = t("probeCreate", {
    target: probe?.file_type ? `.${probe.file_type}` : (probe?.site ?? ""),
  });

  // Drawn before the answer is in: a region that arrives with its text is often not read out.
  return (
    <output className="flex flex-col">
      {refusal && <Problem>{refusal}</Problem>}
      {probe && (
        <Card>
          <div className="flex flex-col gap-1 px-3.5 py-2.5">
            {probe.winner ? (
              <>
                <Text as="span" kind="title" className="flex flex-wrap items-center gap-2">
                  {probe.winner.resolved ? (
                    <>
                      {t("probeOpensIn")}
                      <span className="flex items-center gap-1.5">
                        <Where rule={probe.winner} choices={choices} />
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
                      {probe.winner.browser === null
                        ? t("probeGoneUnnamed")
                        : t("probeGone", { browser: probe.winner.browser })}
                    </>
                  )}
                </Text>
                <Text as="span" kind="note" className="wrap-anywhere">
                  {reason(probe.winner, probe.why, probe.also[0])}
                </Text>
              </>
            ) : (
              <>
                <Text as="span" kind="title" className="flex items-center gap-2">
                  <Glyph name="info" size={16} />
                  {t("probeNone")}
                </Text>
                <div className="flex flex-wrap items-center gap-x-2">
                  <Text as="span" kind="note">
                    {t("probeNoneBody")}
                  </Text>
                  <Button
                    kind="ghost"
                    small
                    title={create}
                    onKeyDown={ignoreHeldEnter}
                    onClick={() =>
                      onCreate(
                        probe.file_type
                          ? { kind: "file_type", value: probe.file_type }
                          : { kind: "site", value: probe.site },
                      )
                    }
                    className="max-w-full"
                  >
                    <span className="truncate">{create}</span>
                  </Button>
                </div>
              </>
            )}
          </div>
        </Card>
      )}
    </output>
  );
}
