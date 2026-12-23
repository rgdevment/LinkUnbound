import { useEffect, useRef, useState } from "react";
import { type Key, useWords, type Words } from "../../i18n";
import { useFocusBack } from "../focus";
import { Button, Input, Text } from "../parts";
import { type BrowserView, type Edit, rowsOf } from "./types";

/// Examples for the advanced options: what to say, and what to type.
export const HELP: [Key, Key][] = [
  ["helpProfile", "helpProfileCode"],
  ["helpSeparate", "helpSeparateCode"],
  ["helpFirefox", "helpFirefoxCode"],
  ["helpWindow", "helpWindowCode"],
];

/// Who else holds a key, named the way the picker shows them. A hidden browser is not in the
/// picker and holds nothing.
function holderOf(key: string, others: BrowserView[]): string | null {
  for (const b of others.filter((o) => !o.hidden)) {
    for (const [row, profile] of rowsOf(b)) {
      if (b.keys[row]?.toUpperCase() !== key) continue;
      return profile ? `${b.name} · ${profile}` : b.name;
    }
  }
  return null;
}

/// The one key typed, wherever the caret was: the box already holds one, so the new one is
/// whatever is not it.
export function typedKey(value: string, was: string): string {
  const upper = value.toUpperCase();
  const fresh = was && upper.length > 1 ? upper.replace(was, "") : upper;
  return fresh.slice(-1).trim();
}

/// What is wrong with the key typed for one row, said before saving rather than after.
export function keyProblem(
  key: string,
  row: string,
  typed: Record<string, string>,
  rows: string[],
  others: BrowserView[],
  t: Words,
): string | null {
  if (key === "") return null;
  if (!/^[1-9A-Z]$/.test(key)) return t("keyUnusable");
  if (
    Object.entries(typed).some(([other, k]) => other !== row && k === key && rows.includes(other))
  )
    return t("keyTwice");
  const holder = holderOf(key, others);
  return holder ? t("keyTaken", { browser: holder }) : null;
}

export default function Form({
  initial,
  rows,
  shown = {},
  others,
  detected,
  onSave,
  onCancel,
}: {
  initial: Edit;
  rows: [string, string][];
  /// The key each row has in the picker today, chosen or next in line, shown in an empty box.
  shown?: Record<string, string>;
  others: BrowserView[];
  /// Detection owns the path and the private flag: the path is shown and locked, since it says
  /// which program this is; the flag is not shown at all where detection knows it, and offered
  /// only for a family it could not place — the one case the person knows better.
  detected?: boolean;
  /// Settled once the answer is in: until then a second Enter would send the same browser again.
  onSave: (edit: Edit) => unknown;
  onCancel: () => void;
}) {
  const t = useWords();
  const [name, setName] = useState(initial.name);
  const [exe, setExe] = useState(initial.exe);
  const [args, setArgs] = useState(initial.args);
  const [priv, setPriv] = useState(initial.private_flag ?? "");
  const [icon, setIcon] = useState(initial.icon_path ?? "");
  const [keys, setKeys] = useState<Record<string, string>>(initial.keys);
  const advancedAtFirst = Boolean(initial.args || initial.icon_path);
  const [helping, setHelping] = useState(false);
  const [saving, setSaving] = useState(false);
  const first = useRef<HTMLInputElement>(null);
  useFocusBack();
  useEffect(() => first.current?.focus(), []);
  const ids = rows.map(([row]) => row);
  const problems = ids.map((row) => keyProblem(keys[row] ?? "", row, keys, ids, others, t));

  return (
    <form
      className="flex flex-col gap-2 border-hair px-3.5 py-3 not-first:border-t"
      onKeyDown={(e) => {
        if (e.key !== "Escape" || e.nativeEvent.isComposing) return;
        e.preventDefault();
        onCancel();
      }}
      onSubmit={(e) => {
        e.preventDefault();
        if (saving) return;
        setSaving(true);
        const saved = onSave({
          name,
          exe,
          args,
          private_flag: priv || null,
          icon_path: icon || null,
          keys: Object.fromEntries(ids.map((row) => [row, keys[row] ?? ""])),
        });
        const settled = () => setSaving(false);
        Promise.resolve(saved).then(settled, settled);
      }}
    >
      <Input
        ref={first}
        value={name}
        onChange={(e) => setName(e.target.value)}
        placeholder={t("fieldName")}
        aria-label={t("fieldName")}
        required
      />
      <Input
        value={exe}
        onChange={(e) => setExe(e.target.value)}
        placeholder={t("fieldExe")}
        aria-label={t("fieldExe")}
        required
        readOnly={detected}
      />
      {detected && (
        <Text kind="note" className="-mt-1">
          {t("fieldExeDetected")}
        </Text>
      )}
      <fieldset className="flex flex-col gap-1.5">
        <Text as="legend" kind="title" className="mb-1">
          {t("fieldKey")}
        </Text>
        {rows.map(([row, label], at) => (
          <div key={row} className="flex flex-wrap items-center gap-2">
            {label && (
              <Text as="span" kind="text" className="min-w-[96px]">
                {label}
              </Text>
            )}
            <Input
              look="keyed"
              wrong={problems[at] !== null}
              value={keys[row] ?? ""}
              placeholder={shown[row] ?? ""}
              onChange={(e) => {
                const key = typedKey(e.target.value, keys[row] ?? "");
                setKeys((now) => ({ ...now, [row]: key }));
              }}
              aria-label={label ? t("fieldKeyOf", { profile: label }) : t("fieldKey")}
              aria-invalid={problems[at] !== null}
            />
            {problems[at] && (
              <Text as="span" kind="problem" role="alert">
                {problems[at]}
              </Text>
            )}
          </div>
        ))}
        <Text kind="note">{t("fieldKeyHint")}</Text>
      </fieldset>
      <details open={advancedAtFirst} className="group/advanced">
        <summary className="flex cursor-pointer list-none items-center gap-1.5 select-none [&::-webkit-details-marker]:hidden">
          <svg
            viewBox="0 0 12 12"
            aria-hidden="true"
            className="h-2.5 w-2.5 transition-transform group-open/advanced:rotate-90"
          >
            <path d="M4 2l4 4-4 4" fill="none" stroke="currentColor" strokeWidth="1.6" />
          </svg>
          <Text as="span" kind="title">
            {t("fieldAdvanced")}
          </Text>
        </summary>
        <div className="mt-2 flex flex-col gap-2">
          <Input
            value={args}
            onChange={(e) => setArgs(e.target.value)}
            placeholder={t("fieldArgs")}
            aria-label={t("fieldArgsLabel")}
          />
          {(!detected || initial.private_flag === null) && (
            <>
              <Input
                value={priv}
                onChange={(e) => setPriv(e.target.value)}
                placeholder={t("fieldPrivate")}
                aria-label={t("fieldPrivateLabel")}
              />
              <Text kind="note" className="-mt-1">
                {t("fieldPrivateHint")}
              </Text>
            </>
          )}
          <Input
            value={icon}
            onChange={(e) => setIcon(e.target.value)}
            placeholder={t("fieldIcon")}
            aria-label={t("fieldIconLabel")}
          />
        </div>
      </details>
      <Button
        kind="ghost"
        small
        aria-expanded={helping}
        onClick={() => setHelping((now) => !now)}
        className="self-start"
      >
        <svg
          viewBox="0 0 24 24"
          aria-hidden="true"
          className="h-4 w-4 flex-none"
          fill="none"
          stroke="currentColor"
          strokeWidth="2"
          strokeLinecap="round"
          strokeLinejoin="round"
        >
          <circle cx="12" cy="12" r="10" />
          <path d="M9.1 9a3 3 0 0 1 5.8 1c0 2-3 3-3 3M12 17h.01" />
        </svg>
        {t("helpTitle")}
      </Button>
      {helping && (
        <dl className="flex flex-col gap-2 px-2.5 py-2">
          {HELP.map(([said, code]) => (
            <div key={said}>
              <Text as="dt" kind="text">
                {t(said)}
              </Text>
              <Text as="dd" kind="data" className="select-all">
                {t(code)}
              </Text>
            </div>
          ))}
        </dl>
      )}
      <div className="flex gap-2">
        <Button
          type="submit"
          kind="primary"
          small
          disabled={problems.some((p) => p !== null)}
          aria-disabled={saving}
        >
          {t("save")}
        </Button>
        <Button kind="ghost" small onClick={onCancel}>
          {t("cancel")}
        </Button>
      </div>
    </form>
  );
}
