import { type ReactNode, useCallback, useEffect, useId, useRef, useState } from "react";
import { useWords } from "../../i18n";
import { Button, Input, Line, Text } from "../parts";
import { HELP } from "./Form";
import type { Save } from "./keys";
import type { BrowserView } from "./types";

/// A label and its field; the note says what cannot be seen in it.
function Field({
  id,
  label,
  note,
  children,
}: {
  id: string;
  label: string;
  note?: string;
  children: ReactNode;
}) {
  return (
    <div className="flex flex-col gap-1">
      <label htmlFor={id}>
        <Text as="span" kind="title">
          {label}
        </Text>
      </label>
      {children}
      {note && <Text kind="note">{note}</Text>}
    </div>
  );
}

/// What few people touch, folded at the foot of the browser's screen.
export default function Advanced({
  browser,
  save,
  onDuplicate,
  onRemove,
}: {
  browser: BrowserView;
  save: Save;
  onDuplicate: () => void;
  onRemove: () => void;
}) {
  const t = useWords();
  const ids = { exe: useId(), args: useId(), priv: useId(), icon: useId() };
  const [exe, setExe] = useState(browser.exe);
  const [args, setArgs] = useState(browser.args);
  const [priv, setPriv] = useState(browser.private_flag ?? "");
  const [icon, setIcon] = useState(browser.icon_path ?? "");
  const [helping, setHelping] = useState(false);
  const reset = useCallback(() => {
    setExe(browser.exe);
    setArgs(browser.args);
    setPriv(browser.private_flag ?? "");
    setIcon(browser.icon_path ?? "");
  }, [browser.exe, browser.args, browser.private_flag, browser.icon_path]);
  useEffect(reset, [reset]);
  const changed =
    exe !== browser.exe ||
    args !== browser.args ||
    priv !== (browser.private_flag ?? "") ||
    icon !== (browser.icon_path ?? "");
  /// Save and Cancel leave once nothing is changed, so the focus goes back to the field first.
  const last = useRef<HTMLInputElement | null>(null);
  const settle = (then: () => void) => {
    last.current?.focus();
    then();
  };
  return (
    <details className="group/advanced">
      <summary
        data-ring="inside"
        className="flex cursor-pointer list-none items-center gap-3 px-3.5 py-3 select-none [&::-webkit-details-marker]:hidden"
      >
        <span className="min-w-0 flex-1">
          <Text as="span" kind="title" className="block">
            {t("fieldAdvanced")}
          </Text>
          <Text as="span" kind="note" className="mt-px block">
            {t("browserAdvancedNote")}
          </Text>
        </span>
        <svg
          viewBox="0 0 12 12"
          aria-hidden="true"
          className="h-3 w-3 shrink-0 text-mut transition-transform group-open/advanced:rotate-90"
        >
          <path d="M4 2l4 4-4 4" fill="none" stroke="currentColor" strokeWidth="1.6" />
        </svg>
      </summary>
      <form
        className="flex flex-col gap-3 border-t border-hair px-3.5 py-3"
        onFocus={(e) => {
          if (e.target instanceof HTMLInputElement) last.current = e.target;
        }}
        onKeyDown={(e) => {
          if (e.key !== "Escape" || !changed || e.nativeEvent.isComposing) return;
          e.preventDefault();
          settle(reset);
        }}
        onSubmit={(e) => {
          e.preventDefault();
          settle(() => save({ exe, args, private_flag: priv || null, icon_path: icon || null }));
        }}
      >
        <Field
          id={ids.exe}
          label={t("fieldExe")}
          note={browser.custom ? undefined : t("fieldExeDetected")}
        >
          <Input
            id={ids.exe}
            value={exe}
            onChange={(e) => setExe(e.target.value)}
            required
            readOnly={!browser.custom}
          />
        </Field>
        <Field id={ids.args} label={t("fieldArgsLabel")}>
          <Input
            id={ids.args}
            value={args}
            onChange={(e) => setArgs(e.target.value)}
            placeholder={t("fieldArgs")}
          />
        </Field>
        {(browser.custom || browser.private_flag === null) && (
          <Field id={ids.priv} label={t("fieldPrivateLabel")} note={t("fieldPrivateHint")}>
            <Input
              id={ids.priv}
              value={priv}
              onChange={(e) => setPriv(e.target.value)}
              placeholder={t("fieldPrivate")}
            />
          </Field>
        )}
        <Field id={ids.icon} label={t("fieldIconLabel")}>
          <Input
            id={ids.icon}
            value={icon}
            onChange={(e) => setIcon(e.target.value)}
            placeholder={t("fieldIcon")}
          />
        </Field>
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
        {changed && (
          <div className="flex gap-2">
            <Button type="submit" kind="primary" small>
              {t("save")}
            </Button>
            <Button kind="ghost" small onClick={() => settle(reset)}>
              {t("cancel")}
            </Button>
          </div>
        )}
      </form>
      <Line title={t("browserDuplicateTitle")} note={t("browserDuplicateNote")}>
        <Button
          small
          aria-label={t("browserDuplicate", { browser: browser.name })}
          onClick={onDuplicate}
        >
          {t("browserDuplicateShort")}
        </Button>
      </Line>
      {browser.custom && (
        <Line title={t("browserRemoveTitle")} note={t("browserRemoveNote")}>
          <Button
            kind="danger"
            small
            aria-label={t("browserRemove", { browser: browser.name })}
            onClick={(event) => {
              // WebKit does not focus a clicked button, and the dialog returns to where focus was.
              event.currentTarget.focus();
              onRemove();
            }}
          >
            {t("browserRemoveShort")}
          </Button>
        </Line>
      )}
    </details>
  );
}
