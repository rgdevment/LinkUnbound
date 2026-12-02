import { invoke } from "@tauri-apps/api/core";
import { type DragEvent, Fragment, useCallback, useEffect, useState } from "react";
import { type Key, useSpoken, useWords, type Words } from "../i18n";
import { saidPlainly } from "../refusal";
import Apps from "./Apps";
import Confirm from "./Confirm";
import { Card, Line, Section, Switch } from "./parts";

type BrowserView = {
  id: string;
  name: string;
  exe: string;
  profiles: number;
  private: boolean;
  custom: boolean;
  hidden: boolean;
  icon: string | null;
  args: string;
  private_flag: string | null;
  icon_path: string | null;
  profile_names: [string, string][];
  keys: Record<string, string>;
  shown_keys: Record<string, string>;
  hidden_profiles: string[];
};

type Edit = {
  name: string;
  exe: string;
  args: string;
  private_flag: string | null;
  icon_path: string | null;
  keys: Record<string, string>;
};

/// Examples for the advanced options: what to say, and what to type.
const HELP: [Key, Key][] = [
  ["helpProfile", "helpProfileCode"],
  ["helpSeparate", "helpSeparateCode"],
  ["helpFirefox", "helpFirefoxCode"],
  ["helpWindow", "helpWindowCode"],
];

const BLANK: Edit = { name: "", exe: "", args: "", private_flag: null, icon_path: null, keys: {} };

/// Each row of a browser in the picker, by the id its key is saved under: one per profile, or the
/// browser itself under "" when it has none.
function rowsOf(browser?: BrowserView): [string, string][] {
  return browser?.profile_names.length ? browser.profile_names : [["", ""]];
}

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
function typedKey(value: string, was: string): string {
  const upper = value.toUpperCase();
  const fresh = was && upper.length > 1 ? upper.replace(was, "") : upper;
  return fresh.slice(-1).trim();
}

/// What is wrong with the key typed for one row, said before saving rather than after.
function keyProblem(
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

function describe(browser: BrowserView, t: Words): string {
  const parts = [
    browser.profiles === 0 ? t("profilesNone") : t("profiles", { count: browser.profiles }),
  ];
  parts.push(browser.private ? t("privateYes") : t("privateNo"));
  if (browser.hidden) parts.push(t("hiddenFromPicker"));
  return parts.join(" · ");
}

function Icon({ browser }: { browser: BrowserView }) {
  if (browser.icon) return <img src={browser.icon} alt="" className="h-[18px] w-[18px] shrink-0" />;
  return (
    <svg
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.7"
      className="h-[18px] w-[18px] shrink-0 text-muted"
      aria-hidden="true"
    >
      <rect x="3" y="4" width="18" height="16" rx="3" />
      <path d="M3 9h18" />
    </svg>
  );
}

const FIELD =
  "rounded-md border border-black/[0.12] bg-transparent px-2.5 py-1.5 text-sm dark:border-white/[0.12]";

function Form({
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
  onSave: (edit: Edit) => void;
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
  const ids = rows.map(([row]) => row);
  const problems = ids.map((row) => keyProblem(keys[row] ?? "", row, keys, ids, others, t));

  return (
    <form
      className="flex flex-col gap-2 border-black/[0.08] px-3.5 py-3 not-first:border-t dark:border-white/[0.08]"
      onSubmit={(e) => {
        e.preventDefault();
        onSave({
          name,
          exe,
          args,
          private_flag: priv || null,
          icon_path: icon || null,
          keys: Object.fromEntries(ids.map((row) => [row, keys[row] ?? ""])),
        });
      }}
    >
      <input
        value={name}
        onChange={(e) => setName(e.target.value)}
        placeholder={t("fieldName")}
        aria-label={t("fieldName")}
        required
        className={FIELD}
      />
      <input
        value={exe}
        onChange={(e) => setExe(e.target.value)}
        placeholder={t("fieldExe")}
        aria-label={t("fieldExe")}
        required
        readOnly={detected}
        className={`${FIELD} ${detected ? "opacity-60" : ""}`}
      />
      {detected && <p className="-mt-1 text-xs text-muted">{t("fieldExeDetected")}</p>}
      <fieldset className="flex flex-col gap-1.5">
        <legend className="mb-1 text-sm">{t("fieldKey")}</legend>
        {rows.map(([row, label], at) => (
          <div key={row} className="flex flex-wrap items-center gap-2">
            {label && <span className="min-w-[96px] text-sm">{label}</span>}
            <input
              value={keys[row] ?? ""}
              placeholder={shown[row] ?? ""}
              onChange={(e) => {
                const key = typedKey(e.target.value, keys[row] ?? "");
                setKeys((now) => ({ ...now, [row]: key }));
              }}
              aria-label={label ? t("fieldKeyOf", { profile: label }) : t("fieldKey")}
              aria-invalid={problems[at] !== null}
              className={`${FIELD} w-10 text-center uppercase ${
                problems[at] ? "border-danger" : ""
              }`}
            />
            {problems[at] && (
              <span role="alert" className="text-xs text-danger">
                {problems[at]}
              </span>
            )}
          </div>
        ))}
        <p className="text-xs text-muted">{t("fieldKeyHint")}</p>
      </fieldset>
      <details open={advancedAtFirst} className="group/advanced">
        <summary className="flex cursor-pointer list-none items-center gap-1.5 text-sm text-muted select-none [&::-webkit-details-marker]:hidden">
          <svg
            viewBox="0 0 12 12"
            aria-hidden="true"
            className="h-2.5 w-2.5 transition-transform group-open/advanced:rotate-90"
          >
            <path d="M4 2l4 4-4 4" fill="none" stroke="currentColor" strokeWidth="1.6" />
          </svg>
          {t("fieldAdvanced")}
        </summary>
        <div className="mt-2 flex flex-col gap-2">
          <input
            value={args}
            onChange={(e) => setArgs(e.target.value)}
            placeholder={t("fieldArgs")}
            aria-label={t("fieldArgsLabel")}
            className={FIELD}
          />
          {(!detected || initial.private_flag === null) && (
            <>
              <input
                value={priv}
                onChange={(e) => setPriv(e.target.value)}
                placeholder={t("fieldPrivate")}
                aria-label={t("fieldPrivateLabel")}
                className={FIELD}
              />
              <p className="-mt-1 text-xs text-muted">{t("fieldPrivateHint")}</p>
            </>
          )}
          <input
            value={icon}
            onChange={(e) => setIcon(e.target.value)}
            placeholder={t("fieldIcon")}
            aria-label={t("fieldIconLabel")}
            className={FIELD}
          />
        </div>
      </details>
      <button
        type="button"
        aria-expanded={helping}
        onClick={() => setHelping((now) => !now)}
        className="flex items-center gap-1.5 self-start text-sm text-accent"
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
      </button>
      {helping && (
        <div className="rounded-md bg-black/[0.035] px-2.5 py-2 text-xs dark:bg-white/[0.04]">
          <dl className="flex flex-col gap-2">
            {HELP.map(([said, code]) => (
              <div key={said}>
                <dt className="text-ink-2">{t(said)}</dt>
                <dd>
                  <code className="text-xs select-all">{t(code)}</code>
                </dd>
              </div>
            ))}
          </dl>
        </div>
      )}
      <div className="flex gap-2">
        <button
          type="submit"
          disabled={problems.some((p) => p !== null)}
          className="rounded-md bg-accent disabled:opacity-40 px-3 py-1.5 text-sm font-medium text-on-accent"
        >
          {t("save")}
        </button>
        <button
          type="button"
          onClick={onCancel}
          className="rounded-md px-3 py-1.5 text-sm text-muted"
        >
          {t("cancel")}
        </button>
      </div>
    </form>
  );
}

const GHOST =
  "grid h-6 w-6 shrink-0 place-items-center rounded text-muted hover:bg-black/[0.06] disabled:opacity-25 dark:hover:bg-white/[0.08]";

const ROW =
  "group flex cursor-grab items-center gap-3 border-black/[0.08] px-3.5 py-3 transition-[opacity,box-shadow] duration-150 not-first:border-t active:cursor-grabbing dark:border-white/[0.08]";

const LANDS_BEFORE = "shadow-[inset_0_2px_0_var(--accent)]";
const LANDS_AFTER = "shadow-[inset_0_-2px_0_var(--accent)]";

type Landing = { id: string; after: boolean };

/// A browser's profiles each under it, each with its own switch and its own place in the picker.
function Profiles({
  browser,
  run,
}: Readonly<{
  browser: BrowserView;
  run: (command: string, params: Record<string, unknown>) => void;
}>) {
  const t = useWords();
  if (browser.profile_names.length < 2) return null;
  const ids = browser.profile_names.map(([id]) => id);
  const move = (at: number, step: number) => {
    const order = [...ids];
    [order[at], order[at + step]] = [order[at + step], order[at]];
    run("browsers_reorder_profiles", { id: browser.id, profiles: order });
  };
  return (
    <ul aria-label={browser.name} className="m-0 list-none p-0">
      {browser.profile_names.map(([id, name], at) => {
        const hidden = browser.hidden_profiles.includes(id);
        const row = `${browser.name} · ${name}`;
        return (
          <li
            key={id}
            className="group flex items-center gap-3 border-black/[0.08] py-1.5 pr-3.5 pl-14 not-first:border-t dark:border-white/[0.08]"
          >
            <p
              className={`min-w-0 flex-1 truncate text-sm ${hidden || browser.hidden ? "text-muted opacity-55" : "text-ink-2"}`}
            >
              {name}
            </p>
            <span className="flex shrink-0 gap-px opacity-0 transition group-hover:opacity-100 focus-within:opacity-100">
              <button
                type="button"
                aria-label={t("browserUp", { browser: row })}
                disabled={at === 0}
                onClick={() => move(at, -1)}
                className={GHOST}
              >
                ↑
              </button>
              <button
                type="button"
                aria-label={t("browserDown", { browser: row })}
                disabled={at === ids.length - 1}
                onClick={() => move(at, 1)}
                className={GHOST}
              >
                ↓
              </button>
            </span>
            <Switch
              on={!hidden}
              disabled={browser.hidden}
              label={t("browserShow", { browser: row })}
              onChange={(next) =>
                run("browsers_set_profile_hidden", { id: browser.id, profile: id, hidden: !next })
              }
            />
          </li>
        );
      })}
    </ul>
  );
}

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

  const run = useCallback(
    (command: string, params: Record<string, unknown> = {}) => {
      void invoke<BrowserView[]>(command, params)
        .then((next) => {
          setList(next);
          setProblem(null);
          setEditing(null);
        })
        .catch((e: unknown) => setProblem(saidPlainly(language, e)));
    },
    [language],
  );

  useEffect(() => run("browsers_list"), [run]);

  if (list === null) return null;

  /// Moves within the section the user is looking at. The saved order is one
  /// list and the screen shows two, so stepping through the whole list swapped
  /// a browser with one from the other section and nothing appeared to happen.
  const move = (id: string, step: number, within: BrowserView[]) => {
    const seen = within.findIndex((b) => b.id === id);
    const neighbour = within[seen + step];
    if (!neighbour) return;

    const order = list.map((b) => b.id);
    const at = order.indexOf(id);
    const to = order.indexOf(neighbour.id);
    if (at < 0 || to < 0) return;
    [order[at], order[to]] = [order[to], order[at]];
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

  const carry = (b: BrowserView, within: BrowserView[]) => ({
    draggable: true,
    onDragStart: (e: DragEvent<HTMLDivElement>) => {
      e.dataTransfer?.setData("text/plain", b.id);
      if (e.dataTransfer) e.dataTransfer.effectAllowed = "move";
      setCarried(b.id);
    },
    onDragEnd: letGo,
    onDragOver: (e: DragEvent<HTMLDivElement>) => {
      if (!carried || carried === b.id || !within.some((o) => o.id === carried)) return;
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

  const detected = list.filter((b) => !b.custom);
  const mine = list.filter((b) => b.custom);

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

      <Section title={t("browsersDetected")}>
        <Card>
          {detected.map((b) =>
            editing === b.id ? (
              <Form
                key={b.id}
                initial={b}
                rows={rowsOf(b)}
                shown={b.shown_keys}
                others={list.filter((o) => o.id !== b.id)}
                detected
                onCancel={() => setEditing(null)}
                onSave={(edit) => run("browsers_update", { id: b.id, edit })}
              />
            ) : (
              <Fragment key={b.id}>
                <div {...carry(b, detected)}>
                  <Icon browser={b} />
                  <div className="min-w-0 flex-1">
                    <p className={`text-md ${b.hidden ? "opacity-55" : ""}`}>{b.name}</p>
                    <p className="mt-px text-sm text-muted">{describe(b, t)}</p>
                  </div>
                  <span className="flex shrink-0 gap-px opacity-0 transition group-hover:opacity-100 focus-within:opacity-100">
                    <button
                      type="button"
                      aria-label={t("browserUp", { browser: b.name })}
                      disabled={detected[0]?.id === b.id}
                      onClick={() => move(b.id, -1, detected)}
                      className={GHOST}
                    >
                      ↑
                    </button>
                    <button
                      type="button"
                      aria-label={t("browserDown", { browser: b.name })}
                      disabled={detected.at(-1)?.id === b.id}
                      onClick={() => move(b.id, 1, detected)}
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
          {detected.length === 0 && (
            <p className="px-3.5 py-4 text-center text-sm text-muted">{t("browsersNone")}</p>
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

      <Section title={t("browsersMine")}>
        <Card>
          {mine.map((b) =>
            editing === b.id ? (
              <Form
                key={b.id}
                initial={b}
                rows={rowsOf(b)}
                shown={b.shown_keys}
                others={list.filter((o) => o.id !== b.id)}
                onCancel={() => setEditing(null)}
                onSave={(edit) => run("browsers_update", { id: b.id, edit })}
              />
            ) : (
              <Fragment key={b.id}>
                <div {...carry(b, mine)}>
                  <Icon browser={b} />
                  <div className="min-w-0 flex-1">
                    <p className={`truncate text-md ${b.hidden ? "opacity-55" : ""}`}>{b.name}</p>
                    <p className="mt-px truncate text-sm text-muted">{b.exe}</p>
                  </div>
                  <span className="flex shrink-0 gap-px opacity-0 transition group-hover:opacity-100 focus-within:opacity-100">
                    <button
                      type="button"
                      aria-label={t("browserUp", { browser: b.name })}
                      disabled={mine[0]?.id === b.id}
                      onClick={() => move(b.id, -1, mine)}
                      className={GHOST}
                    >
                      ↑
                    </button>
                    <button
                      type="button"
                      aria-label={t("browserDown", { browser: b.name })}
                      disabled={mine.at(-1)?.id === b.id}
                      onClick={() => move(b.id, 1, mine)}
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
                    <button
                      type="button"
                      aria-label={t("browserRemove", { browser: b.name })}
                      onClick={() => setAsking(b)}
                      className="grid h-6 w-6 shrink-0 place-items-center rounded text-muted hover:bg-danger/10 hover:text-danger"
                    >
                      ✕
                    </button>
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
        </Card>
      </Section>
    </>
  );
}
