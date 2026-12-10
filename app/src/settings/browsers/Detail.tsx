import { invoke } from "@tauri-apps/api/core";
import { type ReactNode, useCallback, useEffect, useId, useRef, useState } from "react";
import { useSpoken, useWords } from "../../i18n";
import { saidPlainly } from "../../refusal";
import Confirm from "../Confirm";
import { Button, Card, Section, Switch, Tag } from "../parts";
import { openProfileManager } from "../profiles";
import { HELP, keyProblem, typedKey } from "./Form";
import NewProfile from "./NewProfile";
import { PALETTE } from "./palette";
import { GHOST, Icon } from "./parts";
import { type BrowserView, type Edit, type ProfileView, rowsOf } from "./types";

type Run = (command: string, params?: Record<string, unknown>) => void;

type Save = (change: Partial<Edit>) => void;

export type Source = "chromium" | "gecko" | "webkit" | "single";

const FIELD =
  "min-w-0 rounded-ctl border border-edge bg-transparent px-2.5 py-1.5 text-sm text-ink placeholder:text-mut focus-visible:outline-2 focus-visible:outline-offset-1 focus-visible:outline-brand read-only:opacity-60";

/// Gecko keeps a profile by its folder path, Chromium by a bare folder name: nothing else tells them apart yet.
export function sourceOf(browser: BrowserView, profiles: ProfileView[]): Source {
  if (profiles.length === 0)
    return /safari/i.test(`${browser.id} ${browser.exe}`) ? "webkit" : "single";
  return profiles.some((p) => /[/\\.]/.test(p.id)) ? "gecko" : "chromium";
}

/// After the person's color has walked the whole palette, the next click gives the profile its own back.
export function nextColor(profile: ProfileView): string | null {
  const at = PALETTE.indexOf(profile.color.toLowerCase() as (typeof PALETTE)[number]);
  if (profile.color_from === "person" && at === PALETTE.length - 1) return null;
  return PALETTE[(at + 1) % PALETTE.length];
}

function GuardedNote({
  browser,
  kept,
  run,
}: Readonly<{ browser: BrowserView; kept: boolean; run: Run }>) {
  const t = useWords();
  const refused = browser.profiles_guarded === "refused";
  const read = () => run("browsers_read_profiles", { id: browser.id });
  return (
    <div className="flex flex-col gap-2 border-b border-hair px-3.5 py-3">
      <div role="status" className="flex flex-col gap-2">
        <p className={`m-0 text-md font-medium ${refused ? "text-caution" : ""}`}>
          {t(refused ? "profilesRefusedTitle" : "profilesGuardedTitle", { browser: browser.name })}
        </p>
        <p className="m-0 text-sm text-mut">
          {t(refused ? "profilesRefusedBody" : "profilesGuardedBody", { browser: browser.name })}{" "}
          {kept ? t("profilesGuardedKept") : t("profilesGuardedNone", { browser: browser.name })}
        </p>
      </div>
      <div className="flex flex-wrap items-center gap-2">
        {refused ? (
          <>
            <Button
              small
              kind="primary"
              onClick={() => invoke("system_open_files_and_folders").catch(() => undefined)}
            >
              {t("profilesRefusedOpen")}
            </Button>
            <Button small onClick={read}>
              {t("profilesRefusedRetry")}
            </Button>
          </>
        ) : (
          <>
            <Button small kind="primary" onClick={read}>
              {t("profilesGuardedRead")}
            </Button>
            <span className="text-sm text-mut">{t("profilesGuardedReadNote")}</span>
          </>
        )}
      </div>
    </div>
  );
}

/// Everything an update carries, as the browser has it now: saving one field keeps the others,
/// since the update replaces them all.
export function editOf(browser: BrowserView): Edit {
  return {
    name: browser.name,
    exe: browser.exe,
    args: browser.args,
    private_flag: browser.private_flag,
    icon_path: browser.icon_path,
    keys: Object.fromEntries(
      rowsOf(browser).map(([row]) => [row, (browser.keys[row] ?? "").toUpperCase()]),
    ),
  };
}

function Badge({ profile }: { profile: ProfileView }) {
  if (profile.picture)
    return <img src={profile.picture} alt="" className="h-7 w-7 shrink-0 rounded-full" />;
  return (
    <span
      aria-hidden="true"
      style={profile.color ? { background: profile.color } : undefined}
      className="grid h-7 w-7 shrink-0 place-items-center rounded-full bg-mut text-sm font-semibold text-white"
    >
      {profile.initial}
    </span>
  );
}

/// The key of one row, saved as soon as it is typed; one another row holds is said, not saved.
function useKey(browser: BrowserView, row: string, others: BrowserView[], save: Save) {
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

function KeyBox({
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
    <input
      value={value}
      placeholder={shown ?? ""}
      aria-label={label}
      aria-invalid={problem !== null}
      title={t("fieldKeyHint")}
      disabled={disabled}
      onChange={(e) => onChange(e.target.value)}
      className={`${FIELD} h-7 w-9 shrink-0 px-0 text-center font-mono uppercase disabled:opacity-40 ${
        problem ? "border-danger" : ""
      }`}
    />
  );
}

function PickerName({ browser, save }: { browser: BrowserView; save: Save }) {
  const t = useWords();
  const id = useId();
  const [name, setName] = useState(browser.short);
  /// The name last sent, so leaving the box after Enter does not send it twice.
  const sent = useRef<string | null>(null);
  useEffect(() => {
    setName(browser.short);
    sent.current = null;
  }, [browser.short]);
  const commit = () => {
    const typed = name.trim();
    if (!typed || typed === browser.short) {
      setName(browser.short);
      return;
    }
    if (typed === sent.current) return;
    sent.current = typed;
    save({ name: typed });
  };
  return (
    <div className="flex flex-wrap items-center gap-x-3 gap-y-2 border-t border-hair px-3.5 py-3">
      <label htmlFor={id} className="min-w-48 flex-1">
        <span className="block text-md font-medium">{t("browserPickerName")}</span>
        <span className="mt-px block text-sm text-mut">{t("browserPickerNameNote")}</span>
      </label>
      <input
        id={id}
        value={name}
        onChange={(e) => setName(e.target.value)}
        onBlur={commit}
        onKeyDown={(e) => {
          if (e.key === "Enter") {
            e.preventDefault();
            sent.current = null;
            commit();
          } else if (e.key === "Escape") {
            setName(browser.short);
          }
        }}
        className={`${FIELD} w-52`}
      />
    </div>
  );
}

function BrowserKey({
  browser,
  others,
  save,
}: {
  browser: BrowserView;
  others: BrowserView[];
  save: Save;
}) {
  const t = useWords();
  const { key, problem, change } = useKey(browser, "", others, save);
  return (
    <div className="flex items-center gap-3 border-t border-hair px-3.5 py-3">
      <div className="min-w-0 flex-1">
        <p className="text-md font-medium">{t("fieldKey")}</p>
        <p
          className={`mt-px text-sm ${problem ? "text-danger" : "text-mut"}`}
          role={problem ? "alert" : undefined}
        >
          {problem ?? t("fieldKeyHint")}
        </p>
      </div>
      <KeyBox
        value={key}
        shown={browser.shown_keys[""]}
        label={t("fieldKey")}
        problem={problem}
        disabled={browser.hidden}
        onChange={change}
      />
    </div>
  );
}

function Advanced({ browser, save }: { browser: BrowserView; save: Save }) {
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
  const field = (id: string, label: string, input: ReactNode, note?: string) => (
    <div className="flex flex-col gap-1">
      <label htmlFor={id} className="text-sm font-medium">
        {label}
      </label>
      {input}
      {note && <p className="text-xs text-mut">{note}</p>}
    </div>
  );
  return (
    <details className="group/advanced">
      <summary className="flex cursor-pointer list-none items-center gap-3 px-3.5 py-3 select-none focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-brand [&::-webkit-details-marker]:hidden">
        <span className="min-w-0 flex-1">
          <span className="block text-md font-medium">{t("fieldAdvanced")}</span>
          <span className="mt-px block text-sm text-mut">{t("browserAdvancedNote")}</span>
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
        onSubmit={(e) => {
          e.preventDefault();
          save({ exe, args, private_flag: priv || null, icon_path: icon || null });
        }}
      >
        {field(
          ids.exe,
          t("fieldExe"),
          <input
            id={ids.exe}
            value={exe}
            onChange={(e) => setExe(e.target.value)}
            required
            readOnly={!browser.custom}
            className={FIELD}
          />,
          browser.custom ? undefined : t("fieldExeDetected"),
        )}
        {field(
          ids.args,
          t("fieldArgsLabel"),
          <input
            id={ids.args}
            value={args}
            onChange={(e) => setArgs(e.target.value)}
            placeholder={t("fieldArgs")}
            className={FIELD}
          />,
        )}
        {(browser.custom || browser.private_flag === null) &&
          field(
            ids.priv,
            t("fieldPrivateLabel"),
            <input
              id={ids.priv}
              value={priv}
              onChange={(e) => setPriv(e.target.value)}
              placeholder={t("fieldPrivate")}
              className={FIELD}
            />,
            t("fieldPrivateHint"),
          )}
        {field(
          ids.icon,
          t("fieldIconLabel"),
          <input
            id={ids.icon}
            value={icon}
            onChange={(e) => setIcon(e.target.value)}
            placeholder={t("fieldIcon")}
            className={FIELD}
          />,
        )}
        <button
          type="button"
          aria-expanded={helping}
          onClick={() => setHelping((now) => !now)}
          className="flex cursor-pointer items-center gap-1.5 self-start rounded-ctl text-sm text-brand focus-visible:outline-2 focus-visible:outline-brand"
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
          <dl className="m-0 flex flex-col gap-2 rounded-ctl bg-fill px-2.5 py-2 text-xs">
            {HELP.map(([said, code]) => (
              <div key={said}>
                <dt className="text-ink2">{t(said)}</dt>
                <dd className="m-0">
                  <code className="text-xs select-all">{t(code)}</code>
                </dd>
              </div>
            ))}
          </dl>
        )}
        {changed && (
          <div className="flex gap-2">
            <Button type="submit" kind="primary" small>
              {t("save")}
            </Button>
            <Button kind="ghost" small onClick={reset}>
              {t("cancel")}
            </Button>
          </div>
        )}
      </form>
    </details>
  );
}

function ProfileRow({
  browser,
  profile: p,
  at,
  count,
  fresh,
  meta,
  others,
  save,
  run,
  move,
  arrow,
}: {
  browser: BrowserView;
  profile: ProfileView;
  at: number;
  count: number;
  fresh: boolean;
  meta: string;
  others: BrowserView[];
  save: Save;
  run: Run;
  move: (at: number, step: number) => void;
  arrow: (id: string, step: number) => (button: HTMLButtonElement | null) => void;
}) {
  const t = useWords();
  const { key, problem, change } = useKey(browser, p.id, others, save);
  return (
    <li
      className={`flex items-center gap-3 border-hair px-3.5 py-2 not-first:border-t ${
        p.hidden || browser.hidden ? "opacity-55" : ""
      }`}
    >
      <button
        type="button"
        aria-label={t("profilesColorChange", { profile: p.name })}
        title={t("profilesColorTip")}
        onClick={() =>
          run("browsers_set_profile_color", {
            id: browser.id,
            profile: p.id,
            color: nextColor(p),
          })
        }
        className="shrink-0 cursor-pointer rounded-full focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-brand"
      >
        <Badge profile={p} />
      </button>
      <div className="min-w-0 flex-1">
        <p className="flex items-center gap-2 text-md font-medium">
          <span className="min-w-0 truncate">{p.name}</span>
          {fresh && <Tag tone="good">{t("profilesTagNew")}</Tag>}
        </p>
        {problem ? (
          <p role="alert" className="mt-px text-sm text-danger">
            {problem}
          </p>
        ) : (
          <p className="mt-px truncate text-sm text-mut">{meta}</p>
        )}
      </div>
      {p.is_default ? (
        <Tag tone="good">{t("profilesTagDefault")}</Tag>
      ) : (
        !p.hidden && (
          <Button
            kind="ghost"
            small
            onClick={() => run("browsers_make_profile_default", { id: browser.id, profile: p.id })}
          >
            {t("profilesMakeDefault")}
          </Button>
        )
      )}
      {!p.hidden && (
        <KeyBox
          value={key}
          shown={browser.shown_keys[p.id]}
          label={t("fieldKeyOf", { profile: p.name })}
          problem={problem}
          disabled={browser.hidden}
          onChange={change}
        />
      )}
      <span className="flex shrink-0 gap-px">
        <button
          type="button"
          aria-label={t("profilesUp", { profile: p.name })}
          title={t("profilesUp", { profile: p.name })}
          disabled={at === 0}
          ref={arrow(p.id, -1)}
          onClick={() => move(at, -1)}
          className={GHOST}
        >
          ↑
        </button>
        <button
          type="button"
          aria-label={t("profilesDown", { profile: p.name })}
          title={t("profilesDown", { profile: p.name })}
          disabled={at === count - 1}
          ref={arrow(p.id, 1)}
          onClick={() => move(at, 1)}
          className={GHOST}
        >
          ↓
        </button>
      </span>
      <Switch
        on={!p.hidden}
        disabled={browser.hidden}
        label={t("profilesShow", { profile: p.name })}
        onChange={(next) =>
          run("browsers_set_profile_hidden", {
            id: browser.id,
            profile: p.id,
            hidden: !next,
          })
        }
      />
    </li>
  );
}

export default function Detail({
  browser,
  run,
  onBack,
  others = [],
  problem = null,
}: Readonly<{
  browser: BrowserView;
  run: Run;
  /// What the last change refused, said here since the list that would say it is not drawn.
  problem?: string | null;
  /// Without a way back the screen is not open, so it draws nothing.
  onBack?: () => void;
  others?: BrowserView[];
}>) {
  const t = useWords();
  const language = useSpoken();
  const [manager, setManager] = useState<{ said: string; failed: boolean } | null>(null);
  const [asking, setAsking] = useState(false);
  const [creating, setCreating] = useState(false);
  /// The profiles there were when «New profile» opened: any other one is marked new.
  const [before, setBefore] = useState<string[] | null>(null);
  const pressed = useRef<{ id: string; step: number } | null>(null);
  const arrows = useRef(new Map<string, HTMLButtonElement>());

  useEffect(() => {
    setManager(null);
    setAsking(false);
    setCreating(false);
    setBefore(null);
  }, [browser.id]);

  const reread = useCallback(() => run("browsers_list"), [run]);

  // The browser may write its profiles after the dialog closed, so coming back still looks again.
  useEffect(() => {
    if (!before || creating) return;
    window.addEventListener("focus", reread);
    return () => window.removeEventListener("focus", reread);
  }, [before, creating, reread]);

  useEffect(() => {
    const was = pressed.current;
    if (!was) return;
    pressed.current = null;
    const same = arrows.current.get(`${was.id}:${was.step}`);
    const other = arrows.current.get(`${was.id}:${-was.step}`);
    (same && !same.disabled ? same : other)?.focus();
  }, [browser]);

  if (!onBack) return null;

  const arrow = (id: string, step: number) => (button: HTMLButtonElement | null) => {
    if (button) arrows.current.set(`${id}:${step}`, button);
    else arrows.current.delete(`${id}:${step}`);
  };

  const save: Save = (change) =>
    run("browsers_update", { id: browser.id, edit: { ...editOf(browser), ...change } });
  const profiles: ProfileView[] = Array.isArray(browser.profiles) ? browser.profiles : [];
  const source = sourceOf(browser, profiles);
  const guarded = browser.profiles_guarded != null;
  const ids = profiles.map((p) => p.id);
  const fresh = before ? ids.filter((id) => !before.includes(id)) : [];
  const move = (at: number, step: number) => {
    const order = [...ids];
    pressed.current = { id: order[at], step };
    [order[at], order[at + step]] = [order[at + step], order[at]];
    run("browsers_reorder_profiles", { id: browser.id, profiles: order });
  };
  const manage = () => {
    setManager(null);
    openProfileManager(browser.id)
      .then((opened) =>
        setManager(
          opened
            ? null
            : { said: t("profilesManagerOpenedBrowser", { browser: browser.name }), failed: false },
        ),
      )
      .catch((e: unknown) => setManager({ said: saidPlainly(language, e), failed: true }));
  };
  // A browser added by hand says where its profiles really came from, not what a detected one reads.
  const meta = (p: ProfileView) => {
    if (p.picture) return t("profilesMetaPhoto", { folder: p.id });
    if (p.color_from !== "browser") return t("profilesMetaOwn", { folder: p.id });
    if (browser.profiles_from === "file") return t("profilesMetaFile", { folder: p.id });
    if (browser.profiles_from === "saved") return t("profilesMetaSaved", { folder: p.id });
    return t("profilesMetaBrowser", { folder: p.id, browser: browser.name });
  };
  const how = () => {
    if (browser.profiles_from === "file")
      return t("profilesHowFile", { file: browser.profiles_file ?? "Local State" });
    if (browser.profiles_from === "saved") return t("profilesHowSaved");
    return source === "gecko" ? t("profilesHowGecko") : t("profilesHowChromium");
  };
  const facts = [browser.private ? t("privateYes") : t("privateNo")];
  if (!browser.custom) facts.push(t("profilesDetected"));

  return (
    <div className="flex flex-col gap-6">
      <div className="flex items-center gap-3">
        <h2 className="m-0 min-w-0 flex-1 truncate text-md font-semibold">
          <button
            type="button"
            onClick={onBack}
            className="cursor-pointer text-mut hover:text-ink focus-visible:outline-2 focus-visible:outline-brand"
          >
            {t("navBrowsers")}
          </button>
          {" › "}
          {browser.name}
        </h2>
        <Button
          kind="ghost"
          small
          aria-label={t("browserDuplicate", { browser: browser.name })}
          title={t("browserDuplicate", { browser: browser.name })}
          onClick={() => run("browsers_duplicate", { id: browser.id })}
        >
          {t("browserDuplicateShort")}
        </Button>
        {browser.custom && (
          <button
            type="button"
            aria-label={t("browserRemove", { browser: browser.name })}
            title={t("browserRemove", { browser: browser.name })}
            onClick={() => setAsking(true)}
            className="shrink-0 cursor-pointer rounded-btn px-[9px] py-1 text-sm whitespace-nowrap text-danger transition hover:bg-danger/10 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-brand"
          >
            {t("browserRemoveShort")}
          </button>
        )}
      </div>

      {problem && (
        <p role="alert" className="m-0 rounded-ctl bg-danger/10 px-3 py-2 text-sm text-danger">
          {problem}
        </p>
      )}

      {asking && (
        <Confirm
          title={t("browserDeleteTitle", { browser: browser.name })}
          body={t("browserDeleteBody")}
          go={t("deleteGo")}
          onConfirm={() => {
            run("browsers_remove", { id: browser.id });
            setAsking(false);
          }}
          onCancel={() => setAsking(false)}
        />
      )}

      <Card>
        <div className="flex items-center gap-3 px-3.5 py-3">
          <Icon browser={browser} />
          <div className="min-w-0 flex-1">
            <p className="truncate text-md font-medium">{browser.name}</p>
            <p
              className="mt-px truncate text-sm text-mut"
              title={browser.custom ? browser.exe : undefined}
            >
              {browser.custom ? browser.exe : facts.join(" · ")}
            </p>
          </div>
          <span aria-hidden="true" className="text-sm text-mut">
            {t("browserShowShort")}
          </span>
          <Switch
            on={!browser.hidden}
            label={t("browserShow", { browser: browser.name })}
            onChange={(next) => run("browsers_set_hidden", { id: browser.id, hidden: !next })}
          />
        </div>
        <PickerName key={`name:${browser.id}`} browser={browser} save={save} />
        {profiles.length === 0 && (
          <BrowserKey key={`key:${browser.id}`} browser={browser} others={others} save={save} />
        )}
      </Card>

      <Section title={t("profilesTitle")}>
        <Card>
          {guarded && <GuardedNote browser={browser} kept={profiles.length > 0} run={run} />}
          {profiles.length === 0 ? (
            !guarded && (
              <p className="m-0 px-3.5 py-3 text-sm text-mut">
                {source === "webkit" ? t("profilesWebkit") : t("profilesSingle")}
              </p>
            )
          ) : (
            <ul aria-label={t("profilesTitle")} className="m-0 list-none p-0">
              {profiles.map((p, at) => (
                <ProfileRow
                  key={`${browser.id}:${p.id}`}
                  browser={browser}
                  profile={p}
                  at={at}
                  count={ids.length}
                  fresh={fresh.includes(p.id)}
                  meta={meta(p)}
                  others={others}
                  save={save}
                  run={run}
                  move={move}
                  arrow={arrow}
                />
              ))}
            </ul>
          )}
          {!guarded && (source === "chromium" || source === "gecko") && (
            <div className="flex items-center gap-3 border-t border-hair px-3.5 py-3">
              <p className="m-0 min-w-0 flex-1 text-sm text-mut">
                {how()}
                {manager && (
                  <span
                    role="status"
                    className={`mt-1 block ${manager.failed ? "text-caution" : "text-ink-2"}`}
                  >
                    {manager.said}
                  </span>
                )}
                {fresh.length > 0 && !creating && (
                  <span role="status" className="mt-1 block text-ink-2">
                    {t("profilesFound", { count: fresh.length })}. {t("profilesFoundNote")}
                  </span>
                )}
              </p>
              <Button small onClick={manage}>
                {t("profilesManage", { browser: browser.name })}
              </Button>
              <Button
                small
                kind="primary"
                onClick={() => {
                  setBefore(ids);
                  setCreating(true);
                }}
              >
                {t("profilesNew")}
              </Button>
            </div>
          )}
        </Card>
      </Section>

      <Card>
        <Advanced key={browser.id} browser={browser} save={save} />
      </Card>

      {creating && (
        <NewProfile
          browser={browser}
          found={fresh.length}
          reread={reread}
          onClose={() => setCreating(false)}
        />
      )}
    </div>
  );
}
