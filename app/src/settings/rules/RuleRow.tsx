import type { ReactNode } from "react";
import { useWords } from "../../i18n";
import DestinationFace from "../DestinationFace";
import { IconButton, Match, Tag, Text } from "../parts";
import DestinationPicker from "./DestinationPicker";
import Glyph from "./Glyph";
import { ignoreHeldEnter } from "./held";
import { covers, type Destination, FAMILY_LABEL, named, offeredFor, type RuleView } from "./types";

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
  const t = useWords();
  const to = offeredFor(rule, choices);
  if (to) return <DestinationFace {...to} />;
  const browser = rule.browser ?? t("ruleBrowserGone");
  const label = rule.profile ? `${browser} · ${rule.profile}` : browser;
  return (
    <>
      {!rule.resolved && <Glyph name="warn" tone="caution" />}
      <DestinationFace label={label} icon={rule.icon} gone={!rule.resolved && !rule.profile_gone} />
    </>
  );
}

function WhyBroken({
  rule: { browser, profile_gone, private_gone },
}: Readonly<{ rule: RuleView }>) {
  const t = useWords();
  if (browser === null) return <Text kind="caution">{t("ruleBrokenNoteUnnamed")}</Text>;
  let note: "ruleProfileGoneNote" | "rulePrivateGoneNote" | "ruleBrokenNote" = "ruleBrokenNote";
  if (profile_gone) note = "ruleProfileGoneNote";
  else if (private_gone) note = "rulePrivateGoneNote";
  return <Text kind="caution">{t(note, { browser })}</Text>;
}

export type Verdict = "wins" | "also" | null;

/// The actions stay in sight: hidden until hover, nobody finds them by keyboard or touch.
export default function RuleRow({
  rule,
  query,
  verdict,
  isNew,
  choices,
  onRetarget,
  onEdit,
  onRemove,
}: Readonly<{
  rule: RuleView;
  query: string;
  verdict: Verdict;
  isNew: boolean;
  choices: Destination[];
  onRetarget: (key: string) => void;
  onEdit: () => void;
  onRemove: () => void;
}>) {
  const t = useWords();
  const what = covers(rule) || t("kindAny");
  // A picker rule can bind an app and a site at once: it goes by both.
  const app = rule.source_app && rule.kind !== "any" ? rule.source_app : null;
  // Its group already says the kind, except where a group holds several.
  const kind =
    app || ["prefix", "suffix", "contains"].includes(rule.kind) ? t(FAMILY_LABEL[rule.kind]) : null;

  return (
    <li
      data-row={rule.id}
      className={`group flex min-h-11 flex-wrap items-center gap-2 border-hair py-[5px] pr-2 pl-3.5 not-first:border-t in-[section:last-child]:last:rounded-b-card ${
        verdict === "wins"
          ? "bg-brand-soft ring-1 ring-brand ring-inset"
          : rule.resolved
            ? "bg-card"
            : "bg-caution-soft"
      }`}
    >
      <div className="min-w-36 flex-1">
        <Text
          kind="title"
          title={[app, kind, what].filter(Boolean).join(" · ")}
          className="truncate"
        >
          {app && <>{marked(app, query)} </>}
          {kind && (
            <Text as="span" kind="note">
              {app && "· "}
              {marked(kind, query)}{" "}
            </Text>
          )}
          {marked(what, query)}
        </Text>
        {verdict && <Text kind="note">{t(verdict === "wins" ? "probeWins" : "probeAlso")}</Text>}
        {!rule.resolved && <WhyBroken rule={rule} />}
      </div>
      {/* Goes to a line of its own, whole, where it would leave the address no room. */}
      <div className="ml-auto flex max-w-full min-w-0 items-center gap-2">
        {isNew && <Tag>{t("ruleIsNew")}</Tag>}
        {rule.private && (
          <Tag>
            <Glyph name="mask" size={13} />
            {t("rulePrivate")}
          </Tag>
        )}
        {choices.length > 0 ? (
          <DestinationPicker
            inline={rule.resolved}
            toTheLeft
            label={t(rule.resolved ? "ruleBrowser" : "ruleBrokenPickFor", { target: what })}
            choices={choices}
            value={named(rule.browser_id, rule.profile_id)}
            needsPrivate={rule.private}
            onChange={onRetarget}
            face={
              rule.resolved ? (
                <Where rule={rule} choices={choices} />
              ) : (
                <Text as="span" kind="text">
                  {t("ruleBrokenPick")}
                </Text>
              )
            }
          />
        ) : (
          rule.resolved && (
            <span className="flex min-w-0 items-center gap-1.5 px-1.5">
              <Where rule={rule} choices={choices} />
            </span>
          )
        )}
        <span className="flex shrink-0 gap-0.5">
          <IconButton
            data-part="edit"
            aria-label={t("ruleEdit", { target: what })}
            title={t("ruleEdit", { target: what })}
            onClick={onEdit}
            onKeyDown={ignoreHeldEnter}
          >
            <Glyph name="pencil" />
          </IconButton>
          <IconButton
            data-part="delete"
            aria-label={t("ruleRemove", { target: what })}
            title={t("ruleRemove", { target: what })}
            // The next rule takes its place: a double click or a held Enter would delete that one too.
            onClick={(e) => e.detail < 2 && onRemove()}
            onKeyDown={ignoreHeldEnter}
          >
            <Glyph name="trash" />
          </IconButton>
        </span>
      </div>
    </li>
  );
}
