import { useEffect, useId, useRef } from "react";
import { createPortal } from "react-dom";
import { useWords } from "../i18n";
import { useFocusBack, useTrap } from "./focus";
import { Button, Text } from "./parts";

/// Asks before something that cannot be undone. It opens on Cancel, so an Enter too many deletes
/// nothing, and holds the focus until it is answered.
export default function ConfirmDialog({
  title,
  body,
  go,
  onConfirm,
  onCancel,
}: {
  title: string;
  body: string;
  go: string;
  onConfirm: () => void;
  onCancel: () => void;
}) {
  const t = useWords();
  const id = useId();
  const box = useRef<HTMLDivElement>(null);
  const answers = useRef<HTMLDivElement>(null);

  useFocusBack();
  useTrap(box, onCancel);
  useEffect(() => answers.current?.querySelector("button")?.focus(), []);

  return createPortal(
    <div className="fixed inset-0 z-50 grid place-items-center bg-black/40 p-6">
      <div
        ref={box}
        role="alertdialog"
        aria-modal="true"
        aria-labelledby={`${id}-title`}
        aria-describedby={`${id}-body`}
        className="w-full max-w-md rounded-card border border-hair bg-panel p-6 shadow-xl contrast:border-edge"
      >
        <Text kind="headline" id={`${id}-title`}>
          {title}
        </Text>
        <Text kind="note" id={`${id}-body`} className="mt-1.5">
          {body}
        </Text>
        <div ref={answers} className="mt-4 flex justify-end gap-2">
          <Button onClick={onCancel}>{t("cancel")}</Button>
          <button
            type="button"
            onClick={onConfirm}
            className="shrink-0 cursor-pointer rounded-btn border border-transparent bg-danger px-3 py-1.5 text-md font-semibold whitespace-nowrap text-brand-ink transition hover:brightness-110"
          >
            {go}
          </button>
        </div>
      </div>
    </div>,
    document.body,
  );
}
