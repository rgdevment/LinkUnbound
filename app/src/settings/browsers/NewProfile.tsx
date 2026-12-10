import { useEffect, useRef, useState } from "react";
import { useSpoken, useWords } from "../../i18n";
import { saidPlainly } from "../../refusal";
import { Button } from "../parts";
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
    <div className="fixed inset-0 z-50 grid place-items-center bg-black/40 p-6">
      <div
        ref={box}
        role="dialog"
        aria-modal="true"
        aria-label={title}
        className="w-full max-w-md rounded-[10px] border border-black/[0.08] bg-panel p-6 shadow-xl dark:border-white/[0.08] dark:bg-card"
      >
        <h2 className="m-0 text-lg font-semibold">{title}</h2>
        {stage.at === "steps" ? (
          <>
            <p className="mt-2 text-sm text-mut">
              {t("profilesNewBody", { browser: browser.name })}
            </p>
            <ol className="mt-3 flex list-decimal flex-col gap-1.5 pl-5 text-sm text-ink-2">
              <li>{t("profilesNewStep1", { browser: browser.name })}</li>
              <li>{t("profilesNewStep2")}</li>
              <li>{t("profilesNewStep3")}</li>
            </ol>
            {stage.problem && (
              <p role="alert" className="mt-3 text-sm text-caution">
                {stage.problem}
              </p>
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
            <p role="status" className="mt-2 text-sm text-mut">
              {stage.alone && (
                <span className="mb-1 block text-ink-2">
                  {t("profilesManagerOpenedBrowser", { browser: browser.name })}
                </span>
              )}
              {t("profilesWaitBody")}
            </p>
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
      </div>
    </div>
  );
}
