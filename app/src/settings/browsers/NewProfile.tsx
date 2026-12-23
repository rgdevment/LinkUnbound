import { useEffect, useRef, useState } from "react";
import { useSpoken, useWords } from "../../i18n";
import { saidPlainly } from "../../refusal";
import { Button, Dialog, Text } from "../parts";
import { openProfileManager } from "../profiles";
import type { BrowserView } from "./types";

type Stage =
  | { at: "steps"; opening: boolean; problem: string | null }
  | { at: "waiting"; alone: boolean };

function focusMain(box: HTMLElement | null) {
  box?.querySelector<HTMLElement>("[data-main]")?.focus();
}

/// tabear never makes a profile: it opens the browser's manager and reads again on each focus.
export default function NewProfile({
  browser,
  found,
  reread,
  onClose,
}: Readonly<{
  browser: BrowserView;
  found: number;
  reread: () => void;
  onClose: () => void;
}>) {
  const t = useWords();
  const language = useSpoken();
  const [stage, setStage] = useState<Stage>({ at: "steps", opening: false, problem: null });
  const box = useRef<HTMLDivElement>(null);
  const live = useRef(true);
  const shut = useRef(onClose);
  shut.current = onClose;
  const waiting = stage.at === "waiting";

  useEffect(() => {
    live.current = true;
    const came = document.activeElement;
    focusMain(box.current);
    return () => {
      live.current = false;
      if (came instanceof HTMLElement) came.focus();
    };
  }, []);

  useEffect(() => {
    if (waiting) focusMain(box.current);
  }, [waiting]);

  useEffect(() => {
    if (waiting && found > 0) shut.current();
  }, [waiting, found]);

  useEffect(() => {
    if (!waiting) return;
    window.addEventListener("focus", reread);
    return () => window.removeEventListener("focus", reread);
  }, [waiting, reread]);

  useEffect(() => {
    const held = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        e.preventDefault();
        shut.current();
        return;
      }
      if (e.key !== "Tab" || !box.current) return;
      const reachable = [...box.current.querySelectorAll<HTMLElement>("button:not(:disabled)")];
      const head = reachable[0];
      const tail = reachable[reachable.length - 1];
      const at = document.activeElement;
      const outside = !box.current.contains(at);
      if (e.shiftKey && (at === head || outside)) {
        e.preventDefault();
        tail?.focus();
      } else if (!e.shiftKey && (at === tail || outside)) {
        e.preventDefault();
        head?.focus();
      }
    };
    document.addEventListener("keydown", held);
    return () => document.removeEventListener("keydown", held);
  }, []);

  const open = () => {
    setStage({ at: "steps", opening: true, problem: null });
    openProfileManager(browser.id)
      .then((manager) => {
        if (live.current) setStage({ at: "waiting", alone: !manager });
      })
      .catch((e: unknown) => {
        if (live.current)
          setStage({ at: "steps", opening: false, problem: saidPlainly(language, e) });
      });
  };

  const done = () => {
    reread();
    onClose();
  };

  const title = waiting
    ? t("profilesWaitTitle", { browser: browser.name })
    : t("profilesNewTitle", { browser: browser.name });

  return (
    <Dialog ref={box} label={title}>
      <Text as="h2" kind="headline">
        {title}
      </Text>
      {stage.at === "steps" ? (
        <>
          <Text kind="note" className="mt-2">
            {t("profilesNewBody", { browser: browser.name })}
          </Text>
          <ol className="mt-3 flex list-decimal flex-col gap-1.5 pl-5">
            <Text as="li" kind="text">
              {t("profilesNewStep1", { browser: browser.name })}
            </Text>
            <Text as="li" kind="text">
              {t("profilesNewStep2")}
            </Text>
            <Text as="li" kind="text">
              {t("profilesNewStep3")}
            </Text>
          </ol>
          {stage.problem && (
            <Text kind="problem" role="alert" className="mt-3">
              {stage.problem}
            </Text>
          )}
          <div className="mt-5 flex justify-end gap-2">
            <Button kind="ghost" onClick={onClose}>
              {t("cancel")}
            </Button>
            <Button kind="primary" data-main disabled={stage.opening} onClick={open}>
              {t("profilesNewOpen", { browser: browser.name })}
            </Button>
          </div>
        </>
      ) : (
        <>
          <div role="status" className="mt-2">
            {stage.alone && (
              <Text kind="text" className="mb-1">
                {t("profilesManagerOpenedBrowser", { browser: browser.name })}
              </Text>
            )}
            <Text kind="note">{t("profilesWaitBody")}</Text>
          </div>
          <div className="mt-5 flex justify-end gap-2">
            <Button kind="ghost" onClick={onClose}>
              {t("cancel")}
            </Button>
            <Button kind="primary" data-main onClick={done}>
              {t("profilesWaitDone")}
            </Button>
          </div>
        </>
      )}
    </Dialog>
  );
}
