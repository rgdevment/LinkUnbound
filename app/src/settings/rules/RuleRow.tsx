import type { ReactNode } from "react";
import { useWords } from "../../i18n";
import DestinationFace from "../DestinationFace";
import { Button, IconButton, Match, Tag, Text } from "../parts";
import DestinationPicker from "./DestinationPicker";
import Glyph from "./Glyph";
import {
  covers,
  type Destination,
  FAMILY_LABEL,
  type Family,
  familyOf,
  named,
  type RuleView,
} from "./types";

/// As wide as its longest word, so the rules line up under each other.
export function KindChip({
  family,
  tinted,
}: Readonly<{
  family: Family;
  /// On a row with a ground of its own, where only the plain tag reads.
  tinted?: boolean;
}>) {
  const t = useWords();
  return (
    <span className="flex w-[84px] shrink-0 justify-center">
      <Tag tone={family === "app" && !tinted ? "caution" : "plain"}>{t(FAMILY_LABEL[family])}</Tag>
    </span>
  );
}

export function marked(text: string, query: string): ReactNode {
  const q = query.trim().toLocaleLowerCase();
  if (!q) return text;
  const lower = text.toLocaleLowerCase();
  const parts: ReactNode[] = [];
  let from = 0;
  for (let at = lower.indexOf(q); at >= 0; at = lower.indexOf(q, at + q.length)) {
    parts.push(text.slice(from, at), <Match key={at}>{text.slice(at, at + q.length)}</Match>);
    from = at + q.length;
  }
  parts.push(text.slice(from));
  return parts;
}

/// As the catalogue draws it; a rule to a browser it does not offer has only what the rule says.
export function Where({
  rule,
  choices = [],
}: Readonly<{ rule: RuleView; choices?: Destination[] }>) {
  const to = choices.find(
    (c) => c.browserId === rule.browser_id && c.profileId === rule.profile_id,
  );
  if (rule.resolved && to) return <DestinationFace {...to} />;
  const label = rule.profile ? `${rule.browser} · ${rule.profile}` : rule.browser;
  return (
    <>
      {!rule.resolved && <Glyph name="warn" tone="caution" />}
      <DestinationFace label={label} icon={rule.icon} gone={!rule.resolved && !rule.profile_gone} />
    </>
  );
}

export type Verdict = "wins" | "also" | null;

/// The actions stay in sight: hidden until hover, nobody finds them by keyboard or touch.
export default function RuleRow({
  rule,
  query = "",
  verdict = null,
  choices,
  picking = false,
  onPicking,
  onRetarget,
  onEdit,
  onRemove,
}: Readonly<{
  rule: RuleView;
  query?: string;
  verdict?: Verdict;
  choices?: Destination[];
  picking?: boolean;
  onPicking?: (open: boolean) => void;
  onRetarget?: (key: string) => void;
  onEdit?: () => void;
  onRemove?: () => void;
}>) {
  const t = useWords();
  const what = covers(rule);
  // A picker rule can bind an app and a site at once; without its name it reads like any site rule.
  const app = rule.source_app && rule.kind !== "any" ? rule.source_app : null;
  const listed = choices !== undefined;

  return (
    <li
      className={`group flex flex-wrap items-center gap-x-3 gap-y-1.5 border-hair py-[7px] pr-2 pl-3 not-first:border-t first:rounded-t-card last:rounded-b-card ${
        verdict === "wins"
          ? "bg-brand-soft ring-1 ring-brand ring-inset"
          : rule.resolved
            ? "bg-card"
            : "bg-caution-soft"
      }`}
    >
      <KindChip family={familyOf(rule)} tinted={verdict === "wins" || !rule.resolved} />
      <Text
        as="span"
        kind="title"
        title={app ? `${what} · ${app}` : what}
        className="min-w-0 flex-1 truncate"
      >
        {marked(what, query)}
        {app && (
          <Text as="span" kind="note">
            {" "}
            · {marked(t("ruleFromApp", { app }), query)}
          </Text>
        )}
      </Text>
      {verdict && <Tag>{t(verdict === "wins" ? "probeWins" : "probeAlso")}</Tag>}
      <Text as="span" kind="note" aria-hidden="true" className="shrink-0">
        →
      </Text>
      {listed && onRetarget && choices.length > 0 ? (
        <DestinationPicker
          inline
          label={t("ruleBrowser", { target: what })}
          choices={choices}
          value={named(rule.browser_id, rule.profile_id)}
          needsPrivate={rule.private}
          open={picking}
          onOpenChange={onPicking}
          onChange={onRetarget}
          face={<Where rule={rule} choices={choices} />}
        />
      ) : (
        <span className="flex min-w-0 shrink-0 items-center gap-1.5 px-1.5">
          <Where rule={rule} choices={choices} />
        </span>
      )}
      {rule.private && (
        <Tag>
          <Glyph name="mask" size={13} />
          {t("rulePrivate")}
        </Tag>
      )}
      {onEdit && onRemove && (
        <span className="flex shrink-0 gap-0.5">
          <IconButton
            aria-label={t("ruleEdit", { target: what })}
            title={t("ruleEdit", { target: what })}
            onClick={onEdit}
          >
            <Glyph name="pencil" />
          </IconButton>
          <IconButton
            aria-label={t("ruleRemove", { target: what })}
            title={t("ruleRemove", { target: what })}
            onClick={onRemove}
          >
            <Glyph name="trash" />
          </IconButton>
        </span>
      )}
      {listed && !rule.resolved && (
        <div className="flex basis-full flex-wrap items-center gap-x-2.5 gap-y-1 pb-0.5 pl-[96px]">
          <Text as="span" kind="caution" className="min-w-0 flex-1">
            {t(rule.profile_gone ? "ruleProfileGoneNote" : "ruleBrokenNote", {
              browser: rule.browser,
            })}
          </Text>
          {onPicking && choices.length > 0 && (
            <Button kind="primary" small onClick={() => onPicking(true)}>
              {t("ruleBrokenPick")}
            </Button>
          )}
        </div>
      )}
    </li>
  );
}
