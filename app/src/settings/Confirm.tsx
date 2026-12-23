import { useEffect, useRef } from "react";
import { useWords } from "../i18n";
import { Button, Card, Text } from "./parts";

/// Shared so the three destructive spots agree on the focus handling a screen
/// reader needs: take it on mount, release it back where it came from.
export default function Confirm({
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
  const first = useRef<HTMLButtonElement>(null);
  const came = useRef<Element | null>(null);

  useEffect(() => {
    came.current = document.activeElement;
    first.current?.focus();
    return () => {
      if (came.current instanceof HTMLElement) came.current.focus();
    };
  }, []);

  return (
    <div
      role="alertdialog"
      aria-modal="true"
      aria-label={title}
      onKeyDown={(e) => {
        if (e.key === "Escape") {
          e.stopPropagation();
          onCancel();
        }
      }}
    >
      <Card>
        <div className="p-3.5">
          <Text kind="title">{title}</Text>
          <Text kind="note" className="mt-1">
            {body}
          </Text>
          <div className="mt-3 flex gap-2">
            <Button kind="destroy" small ref={first} onClick={onConfirm}>
              {go}
            </Button>
            <Button kind="ghost" small onClick={onCancel}>
              {t("cancel")}
            </Button>
          </div>
        </div>
      </Card>
    </div>
  );
}
