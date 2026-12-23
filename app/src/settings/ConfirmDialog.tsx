import { useEffect, useId, useRef } from "react";
import { createPortal } from "react-dom";
import { useWords } from "../i18n";
import { useFocusBack, useTrap } from "./focus";
import { Button, Dialog, Text } from "./parts";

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
  const said = useId();
  const box = useRef<HTMLDivElement>(null);
  const cancel = useRef<HTMLButtonElement>(null);

  useFocusBack();
  useTrap(box, onCancel);
  useEffect(() => cancel.current?.focus(), []);

  return createPortal(
    <Dialog role="alertdialog" ref={box} label={title} describedBy={said}>
      <Text as="h2" kind="headline">
        {title}
      </Text>
      <Text kind="note" id={said} className="mt-1.5">
        {body}
      </Text>
      <div className="mt-5 flex justify-end gap-2">
        <Button ref={cancel} onClick={onCancel}>
          {t("cancel")}
        </Button>
        <Button kind="destroy" onClick={onConfirm}>
          {go}
        </Button>
      </div>
    </Dialog>,
    document.body,
  );
}
