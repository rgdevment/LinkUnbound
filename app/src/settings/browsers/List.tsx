import { invoke } from "@tauri-apps/api/core";
import { type DragEvent, useCallback, useEffect, useRef, useState } from "react";
import { useSpoken, useWords, type Words } from "../../i18n";
import { saidPlainly } from "../../refusal";
import Apps from "../Apps";
import Confirm from "../Confirm";
import { Button, Card, Choice, Line, Section, Switch, Tag } from "../parts";
import { setGrouped, showAll } from "../profiles";
import Detail from "./Detail";
import Form from "./Form";
import { GHOST, Icon } from "./parts";
import { BLANK, type BrowserView, type ProfileView, rowsOf } from "./types";

type Layout = "grouped" | "separate";

const LAYOUTS: { id: Layout; label: "browsersGrouped" | "browsersSeparate" }[] = [
  { id: "grouped", label: "browsersGrouped" },
  { id: "separate", label: "browsersSeparate" },
];

type Prefs = { prefs: { group_profiles?: boolean } };

type Notice = { title: string; note: string };

/// The keys this browser takes in the picker, in order: one per profile shown, or its own.
function keysOf(browser: BrowserView): string[] {
  if (browser.hidden) return [];
  const profiles = browser.profiles;
  if (profiles.length === 0) return browser.shown_keys[""] ? [browser.shown_keys[""]] : [];
  return profiles.flatMap((p) => (!p.hidden && p.key ? [p.key] : []));
}

function describe(browser: BrowserView, t: Words): string {
  if (browser.custom) return `${t("browserMine")} · ${browser.exe}`;
  const profiles = browser.profiles;
  const shown = profiles.filter((p) => !p.hidden).length;
  return [
    profiles.length
      ? t("browsersProfilesShown", { shown, count: profiles.length })
      : t("browsersSingleProfile"),
    browser.private ? t("browsersPrivateYes") : t("browsersPrivateNo"),
  ].join(" · ");
}

function Avatar({ profile }: { profile: ProfileView }) {
  const shape = `-ml-1.5 h-[22px] w-[22px] shrink-0 rounded-full shadow-[0_0_0_2px_var(--card)] first:ml-0 ${profile.hidden ? "opacity-35" : ""}`;
  if (profile.picture)
    return <img src={profile.picture} alt="" className={`${shape} object-cover`} />;
  return (
    <span
      className={`${shape} grid place-items-center text-xs font-bold text-white`}
      style={{ background: profile.color }}
    >
      {profile.initial}
    </span>
  );
}

const ROW =
  "group flex cursor-grab items-center gap-3 border-hair px-3.5 py-[11px] min-h-[52px] transition-[opacity,box-shadow] duration-150 not-first:border-t active:cursor-grabbing";

const LANDS_BEFORE = "shadow-[inset_0_2px_0_var(--brand)]";
const LANDS_AFTER = "shadow-[inset_0_-2px_0_var(--brand)]";

type Landing = { id: string; after: boolean };

export default function Browsers() {
  const t = useWords();
  const language = useSpoken();
  const [list, setList] = useState<BrowserView[] | null>(null);
  const [grouped, setGroupedHere] = useState(true);
  const [problem, setProblem] = useState<string | null>(null);
  const [notice, setNotice] = useState<Notice | null>(null);
  /// The browser whose form is open, or "new" for one being added.
  const [editing, setEditing] = useState<string | null>(null);
  const [asking, setAsking] = useState<BrowserView | null>(null);
  /// The browser whose own screen is open in place of the list.
  const [open, setOpen] = useState<string | null>(null);
  const [looking, setLooking] = useState(false);
  const [carried, setCarried] = useState<string | null>(null);
  const [landing, setLanding] = useState<Landing | null>(null);
  /// The arrow last pressed, so focus stays on that browser once the list comes back: an arrow
  /// that reaches an end turns off, and focus goes to the browser's other arrow instead.
  const pressed = useRef<{ id: string; step: number } | null>(null);
  const arrows = useRef(new Map<string, HTMLButtonElement>());
  /// The browser whose screen was just closed, so focus goes back to the button that opened it.
  const closed = useRef<string | null>(null);
  /// Set once the person picks a layout, so a late first read cannot undo the pick.
  const picked = useRef(false);

  const fail = useCallback(
    (e: unknown) => {
      pressed.current = null;
      setProblem(saidPlainly(language, e));
    },
    [language],
  );

  const show = useCallback((next: BrowserView[]) => {
    setList(next);
    setProblem(null);
    setNotice(null);
    setEditing(null);
  }, []);

  const run = useCallback(
    (command: string, params: Record<string, unknown> = {}) => {
      void invoke<BrowserView[]>(command, params).then(show).catch(fail);
    },
    [show, fail],
  );

  useEffect(() => run("browsers_list"), [run]);

  // Grouped unless the person said otherwise, the way the picker reads it.
  useEffect(() => {
    void invoke<Prefs>("prefs_get")
      .then((s) => {
        if (!picked.current) setGroupedHere(s?.prefs?.group_profiles ?? true);
      })
      .catch(fail);
  }, [fail]);

  useEffect(() => {
    const was = pressed.current;
    if (!list || !was) return;
    pressed.current = null;
    const same = arrows.current.get(`${was.id}:${was.step}`);
    const other = arrows.current.get(`${was.id}:${-was.step}`);
    (same && !same.disabled ? same : other)?.focus();
  }, [list]);

  // A browser gone since its screen opened, after a rescan or a removal there, takes the list back.
  useEffect(() => {
    if (open && list && !list.some((b) => b.id === open)) setOpen(null);
  }, [list, open]);

  useEffect(() => {
    const was = closed.current;
    if (open || !was) return;
    closed.current = null;
    arrows.current.get(`${was}:open`)?.focus();
  }, [open]);

  const arrow = (id: string, step: number | "open") => (button: HTMLButtonElement | null) => {
    if (button) arrows.current.set(`${id}:${step}`, button);
    else arrows.current.delete(`${id}:${step}`);
  };

  if (list === null) return null;

  const opened = open ? list.find((b) => b.id === open) : undefined;
  if (opened)
    return (
      <Detail
        browser={opened}
        run={run}
        // Spread, so this compiles before and after the detail screen takes these two.
        {...{
          others: list.filter((o) => o.id !== opened.id),
          onBack: () => {
            closed.current = opened.id;
            setOpen(null);
          },
        }}
      />
    );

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

  /// Looks again without bringing back what was hidden: «Mostrar todo» is the one that does.
  const lookAgain = () => {
    setLooking(true);
    setNotice(null);
    void invoke<{ added?: number; removed?: number } | null>("maintenance_rescan")
      .then((said) =>
        invoke<BrowserView[]>("browsers_list").then((next) => {
          show(next);
          setNotice({
            title: t("browsersScanDone"),
            note: t("browsersScanResult", { added: said?.added ?? 0, gone: said?.removed ?? 0 }),
          });
        }),
      )
      .catch(fail)
      .finally(() => setLooking(false));
  };

  const bringAllBack = () => {
    setNotice(null);
    void showAll<BrowserView[]>()
      .then((next) => {
        show(next);
        setNotice({ title: t("browsersShowAllDone"), note: t("browsersShowAllNote") });
      })
      .catch(fail);
  };

  const layOut = (next: Layout) => {
    const was = grouped;
    picked.current = true;
    setGroupedHere(next === "grouped");
    void setGrouped<Prefs>(next === "grouped")
      .then((s) => setGroupedHere(s?.prefs?.group_profiles ?? next === "grouped"))
      .catch((e: unknown) => {
        setGroupedHere(was);
        fail(e);
      });
  };

  const detectedNone = list.every((b) => b.custom);
  const anyHidden = list.some((b) => b.hidden || b.profiles.some((p) => p.hidden));

  return (
    <>
      <div className="-mt-2 flex items-start gap-2">
        <p className="min-w-0 flex-1 text-sm text-mut">{t("browsersIntro")}</p>
        <Button disabled={looking} onClick={lookAgain}>
          {t("browsersRescan")}
        </Button>
        <Button kind="primary" onClick={() => setEditing("new")}>
          {t("browsersAdd")}
        </Button>
      </div>

      {problem && (
        <p className="rounded-md bg-danger/10 px-3 py-2 text-sm text-danger">{problem}</p>
      )}

      {notice && (
        <p role="status" className="rounded-md bg-good-soft px-3 py-2 text-sm text-good">
          <b className="font-semibold">{notice.title}</b> · {notice.note}
        </p>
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

      <Section title={t("browsersLayoutTitle")}>
        <Card>
          <Line
            title={t("browsersGroupTitle")}
            note={grouped ? t("browsersGroupOn") : t("browsersGroupOff")}
          >
            <Choice
              options={LAYOUTS}
              value={grouped ? "grouped" : "separate"}
              label={t("browsersGroupTitle")}
              onPick={layOut}
            />
          </Line>
          <Line title={t("browsersShortTitle")} note={t("browsersShortNote")}>
            <Tag tone="good">{t("browsersShortAlways")}</Tag>
          </Line>
        </Card>
      </Section>

      <section className="flex flex-col gap-2">
        <div className="flex items-center gap-1">
          <h2 className="flex-1 text-sm font-semibold text-mut">{t("browsersHere")}</h2>
          {anyHidden && (
            <Button kind="ghost" small onClick={bringAllBack}>
              {t("browsersShowAll")}
            </Button>
          )}
          <Button kind="ghost" small onClick={() => void invoke("picker_preview").catch(fail)}>
            {t("browsersSeeInPicker")}
          </Button>
        </div>
        <Card>
          {list.map((b, at) => {
            if (editing === b.id)
              return (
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
              );
            const keys = keysOf(b);
            return (
              <div key={b.id} {...carry(b)}>
                <span className={b.hidden ? "opacity-50" : ""}>
                  <Icon browser={b} />
                </span>
                <div className={`min-w-0 flex-1 ${b.hidden ? "opacity-50" : ""}`}>
                  <p className="truncate text-md font-medium">{b.name}</p>
                  <p className="mt-px truncate text-sm text-mut">{describe(b, t)}</p>
                </div>
                {b.profiles.length > 0 && (
                  <span className="flex shrink-0" aria-hidden="true">
                    {b.profiles.map((p) => (
                      <Avatar key={p.id} profile={p} />
                    ))}
                  </span>
                )}
                <span title={t("browsersShortTip")} className="max-w-32 truncate">
                  <Tag>{b.short}</Tag>
                </span>
                {keys.length > 0 && (
                  <kbd
                    title={keys.join(" ")}
                    className="inline-grid h-5 min-w-5 shrink-0 place-items-center rounded-key bg-key-bg px-[5px] text-xs font-semibold text-key-ink shadow-[inset_0_-1px_0_var(--hair)]"
                  >
                    {keys.length > 1 ? `${keys[0]}–${keys[keys.length - 1]}` : keys[0]}
                  </kbd>
                )}
                {/* Here until the browser's own screen offers them. */}
                <span className="flex shrink-0 gap-px opacity-0 transition group-hover:opacity-100 focus-within:opacity-100">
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
                      className="grid h-6 w-6 shrink-0 place-items-center rounded text-mut hover:bg-danger/10 hover:text-danger"
                    >
                      ✕
                    </button>
                  )}
                </span>
                <span className="flex shrink-0 gap-px">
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
                </span>
                <Switch
                  on={!b.hidden}
                  label={t("browserShow", { browser: b.name })}
                  onChange={(next) => run("browsers_set_hidden", { id: b.id, hidden: !next })}
                />
                <button
                  type="button"
                  aria-label={t("browsersOpen", { browser: b.name })}
                  ref={arrow(b.id, "open")}
                  onClick={() => {
                    setEditing(null);
                    setOpen(b.id);
                  }}
                  className={GHOST}
                >
                  ›
                </button>
              </div>
            );
          })}
          {detectedNone && (
            <p className="border-hair px-3.5 py-4 text-center text-sm text-mut not-first:border-t">
              {t("browsersNone")}
            </p>
          )}
          {editing === "new" && (
            <Form
              initial={BLANK}
              rows={rowsOf()}
              others={list}
              onCancel={() => setEditing(null)}
              onSave={(edit) => run("browsers_add", { edit })}
            />
          )}
        </Card>
      </section>

      <Apps />
    </>
  );
}
