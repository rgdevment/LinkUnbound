import { useEffect, useState } from "react";
import { useWords } from "../../i18n";
import { Input } from "../parts";
import { keyProblem, typedKey } from "./Form";
import { type BrowserView, type Edit, editOf, rowsOf } from "./types";

export type Save = (change: Partial<Edit>) => void;

/// The key of one row, saved as soon as it is typed; one another row holds is said, not saved.
export function useKey(browser: BrowserView, row: string, others: BrowserView[], save: Save) {
  const t = useWords();
  const saved = (browser.keys[row] ?? "").toUpperCase();
  const [key, setKey] = useState(saved);
  useEffect(() => setKey(saved), [saved]);
  const rows = rowsOf(browser).map(([r]) => r);
  const problemOf = (typed: string) =>
    keyProblem(typed, row, { ...editOf(browser).keys, [row]: typed }, rows, others, t);
  const change = (value: string) => {
    const typed = typedKey(value, key);
    setKey(typed);
    if (typed !== saved && problemOf(typed) === null)
      save({ keys: { ...editOf(browser).keys, [row]: typed } });
  };
  return { key, problem: problemOf(key), change };
}

export function KeyBox({
  value,
  shown,
  label,
  problem,
  disabled,
  onChange,
}: {
  value: string;
  shown?: string;
  label: string;
  problem: string | null;
  disabled?: boolean;
  onChange: (value: string) => void;
}) {
  const t = useWords();
  return (
    <Input
      look="keyed"
      wrong={problem !== null}
      value={value}
      placeholder={shown ?? ""}
      aria-label={label}
      aria-invalid={problem !== null}
      title={t("fieldKeyHint")}
      disabled={disabled}
      onChange={(e) => onChange(e.target.value)}
    />
  );
}
