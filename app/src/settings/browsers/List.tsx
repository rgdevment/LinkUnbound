import { invoke } from "@tauri-apps/api/core";
import { type DragEvent, Fragment, useCallback, useEffect, useRef, useState } from "react";
import { useSpoken, useWords, type Words } from "../../i18n";
import { saidPlainly } from "../../refusal";
import Apps from "../Apps";
import Confirm from "../Confirm";
import { Card, Line, Section, Switch } from "../parts";
import Profiles from "./Detail";
import Form from "./Form";
import { GHOST, Icon } from "./parts";
import { BLANK, type BrowserView, rowsOf } from "./types";

function describe(browser: BrowserView, t: Words): string {
  const count = browser.profile_names.length;
  const parts = [count === 0 ? t("profilesNone") : t("profiles", { count })];
  parts.push(browser.private ? t("privateYes") : t("privateNo"));
  if (browser.hidden) parts.push(t("hiddenFromPicker"));
  return parts.join(" · ");
}

const ROW =
  "group flex cursor-grab items-center gap-3 border-black/[0.08] px-3.5 py-3 transition-[opacity,box-shadow] duration-150 not-first:border-t active:cursor-grabbing dark:border-white/[0.08]";

const LANDS_BEFORE = "shadow-[inset_0_2px_0_var(--accent)]";
const LANDS_AFTER = "shadow-[inset_0_-2px_0_var(--accent)]";

type Landing = { id: string; after: boolean };

export default function Browsers() {
  const t = useWords();
  const language = useSpoken();
  const [list, setList] = useState<BrowserView[] | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  const [editing, setEditing] = useState<string | null>(null);
  const [asking, setAsking] = useState<BrowserView | null>(null);
  const [rescanning, setRescanning] = useState(false);
  const [counted, setCounted] = useState<string | null>(null);
  const [carried, setCarried] = useState<string | null>(null);
  const [landing, setLanding] = useState<Landing | null>(null);
  /// The arrow last pressed, so focus stays on that browser once the list comes back: an arrow
  /// that reaches an end turns off, and focus goes to the browser's other arrow instead.
  const pressed = useRef<{ id: string; step: number } | null>(null);
  const arrows = useRef(new Map<string, HTMLButtonElement>());

  const run = useCallback(
    (command: string, params: Record<string, unknown> = {}) => {
      void invoke<BrowserView[]>(command, params)
        .then((next) => {
          setList(next);
          setProblem(null);
          setEditing(null);
        })
        .catch((e: unknown) => {
          pressed.current = null;
          setProblem(saidPlainly(language, e));
        });
    },
    [language],
  );

  useEffect(() => run("browsers_list"), [run]);

  useEffect(() => {
    const was = pressed.current;
    if (!list || !was) return;
    pressed.current = null;
    const same = arrows.current.get(`${was.id}:${was.step}`);
    const other = arrows.current.get(`${was.id}:${-was.step}`);
    (same && !same.disabled ? same : other)?.focus();
  }, [list]);

  const arrow = (id: string, step: number) => (button: HTMLButtonElement | null) => {
    if (button) arrows.current.set(`${id}:${step}`, button);
    else arrows.current.delete(`${id}:${step}`);
  };

  if (list === null) return null;

  /// Swaps a browser with the one beside it. Detected and added browsers share one list, on
  /// screen as in the picker, so one added by hand can go above any detected one.
  const move = (at: number, step: number) => {
    const order = list.map((b) => b.id);
    if (!order[at + step]) return;
    pressed.current = { id: order[at], step };
    [order[at], order[at + step]] = [order[at + step], order[at]];
    run("browsers_reorder", { ids: order });
  };

  const land = (id: string, { id: target, after }: Landing) => {
    const order = list.map((b) => b.id).filter((o) => o !== id);
    order.splice(order.indexOf(target) + (after ? 1 : 0), 0, id);
    if (order.every((o, i) => o === list[i]?.id)) return;
    run("browsers_reorder", { ids: order });
  };

  const letGo = () => {
    setCarried(null);
    setLanding(null);
  };

  const landsOn = (id: string) => {
    if (landing?.id !== id) return "";
    return landing.after ? LANDS_AFTER : LANDS_BEFORE;
  };

  const carry = (b: BrowserView) => ({
    draggable: true,
    onDragStart: (e: DragEvent<HTMLDivElement>) => {
      e.dataTransfer?.setData("text/plain", b.id);
      if (e.dataTransfer) e.dataTransfer.effectAllowed = "move";
      setCarried(b.id);
    },
    onDragEnd: letGo,
    onDragOver: (e: DragEvent<HTMLDivElement>) => {
      if (!carried || carried === b.id) return;
      e.preventDefault();
      const box = e.currentTarget.getBoundingClientRect();
      const after = e.clientY > box.top + box.height / 2;
      if (landing?.id !== b.id || landing.after !== after) setLanding({ id: b.id, after });
    },
    onDrop: (e: DragEvent<HTMLDivElement>) => {
      e.preventDefault();
      if (carried && landing) land(carried, landing);
      letGo();
    },
    className: [ROW, carried === b.id ? "opacity-40" : "", landsOn(b.id)].join(" "),
  });

  const detectedNone = list.every((b) => b.custom);

  return (
    <>
      {problem && (
        <p className="rounded-md bg-danger/10 px-3 py-2 text-sm text-danger">{problem}</p>
      )}

      {counted && <p className="rounded-md bg-good/10 px-3 py-2 text-sm text-good">{counted}</p>}

      {rescanning && (
        <Confirm
          title={t("rescanTitle")}
          body={t("rescanBody")}
          go={t("rescanGo")}
          onConfirm={() => {
            setRescanning(false);
            setCounted(null);
            void invoke<{ added?: number; removed?: number } | null>("maintenance_rescan")
              .then((said) => {
                setCounted(
                  t("doneWith", {
                    result: t("rescanCounts", {
                      added: said?.added ?? 0,
                      removed: said?.removed ?? 0,
                    }),
                  }),
                );
                run("browsers_list");
              })
              .catch((e: unknown) => setProblem(saidPlainly(language, e)));
          }}
          onCancel={() => setRescanning(false)}
        />
      )}

      {asking && (
        <Confirm
          title={t("browserDeleteTitle", { browser: asking.name })}
          body={t("browserDeleteBody")}
          go={t("deleteGo")}
          onConfirm={() => {
            run("browsers_remove", { id: asking.id });
            setAsking(null);
          }}
          onCancel={() => setAsking(null)}
        />
      )}

      <Section title={t("browsersOrder")}>
        <Card>
          {(list.length > 1 || list.some((b) => b.profile_names.length > 1)) && (
            <p className="px-3.5 pt-3 pb-2.5 text-sm text-muted">{t("browsersOrderNote")}</p>
          )}
          {list.map((b, at) =>
            editing === b.id ? (
              <Form
                key={b.id}
                initial={b}
                rows={rowsOf(b)}
                shown={b.shown_keys}
                others={list.filter((o) => o.id !== b.id)}
                detected={!b.custom}
                onCancel={() => setEditing(null)}
                onSave={(edit) => run("browsers_update", { id: b.id, edit })}
              />
            ) : (
              <Fragment key={b.id}>
                <div {...carry(b)}>
                  <Icon browser={b} />
                  <div className="min-w-0 flex-1">
                    <p
                      className={`text-md ${b.custom ? "truncate" : ""} ${b.hidden ? "opacity-55" : ""}`}
                    >
                      {b.name}
                    </p>
                    <p className={`mt-px text-sm text-muted ${b.custom ? "truncate" : ""}`}>
                      {b.custom ? `${t("browserMine")} · ${b.exe}` : describe(b, t)}
                    </p>
                  </div>
                  <span className="flex shrink-0 gap-px opacity-0 transition group-hover:opacity-100 focus-within:opacity-100">
                    <button
                      type="button"
                      aria-label={t("browserUp", { browser: b.name })}
                      disabled={at === 0}
                      ref={arrow(b.id, -1)}
                      onClick={() => move(at, -1)}
                      className={GHOST}
                    >
                      ↑
                    </button>
                    <button
                      type="button"
                      aria-label={t("browserDown", { browser: b.name })}
                      disabled={at === list.length - 1}
                      ref={arrow(b.id, 1)}
                      onClick={() => move(at, 1)}
                      className={GHOST}
                    >
                      ↓
                    </button>
                    <button
                      type="button"
                      aria-label={t("browserEdit", { browser: b.name })}
                      onClick={() => setEditing(b.id)}
                      className={GHOST}
                    >
                      ✎
                    </button>
                    <button
                      type="button"
                      aria-label={t("browserDuplicate", { browser: b.name })}
                      onClick={() => run("browsers_duplicate", { id: b.id })}
                      className={GHOST}
                    >
                      ⧉
                    </button>
                    {b.custom && (
                      <button
                        type="button"
                        aria-label={t("browserRemove", { browser: b.name })}
                        onClick={() => setAsking(b)}
                        className="grid h-6 w-6 shrink-0 place-items-center rounded text-muted hover:bg-danger/10 hover:text-danger"
                      >
                        ✕
                      </button>
                    )}
                  </span>
                  <Switch
                    on={!b.hidden}
                    label={t("browserShow", { browser: b.name })}
                    onChange={(next) => run("browsers_set_hidden", { id: b.id, hidden: !next })}
                  />
                </div>
                <Profiles browser={b} run={run} />
              </Fragment>
            ),
          )}
          {detectedNone && (
            <p className="px-3.5 py-4 text-center text-sm text-muted not-first:border-t border-black/[0.08] dark:border-white/[0.08]">
              {t("browsersNone")}
            </p>
          )}

          {editing === "new" ? (
            <Form
              initial={BLANK}
              rows={rowsOf()}
              others={list}
              onCancel={() => setEditing(null)}
              onSave={(edit) => run("browsers_add", { edit })}
            />
          ) : (
            <button
              type="button"
              onClick={() => setEditing("new")}
              className="w-full border-black/[0.08] px-3.5 py-3 text-left text-sm text-accent not-first:border-t dark:border-white/[0.08]"
            >
              {t("browsersAdd")}
            </button>
          )}
          <Line title={t("rescanTitle")} note={t("rescanNote")}>
            <button
              type="button"
              onClick={() => setRescanning(true)}
              className="shrink-0 rounded-md border border-black/[0.12] px-3 py-1.5 text-sm dark:border-white/[0.12]"
            >
              {t("rescanGo")}
            </button>
          </Line>
        </Card>
      </Section>

      <Apps />
    </>
  );
}
