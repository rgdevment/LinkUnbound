import { invoke } from "@tauri-apps/api/core";
import { useCallback, useEffect, useRef, useState } from "react";
import { useSpoken, useWords } from "../../i18n";
import { saidPlainly } from "../../refusal";
import Confirm from "../Confirm";
import { Button, Card, Section, Switch, Tag } from "../parts";
import { openProfileManager } from "../profiles";
import Form from "./Form";
import NewProfile from "./NewProfile";
import { PALETTE } from "./palette";
import { GHOST, Icon } from "./parts";
import { type BrowserView, type ProfileView, rowsOf } from "./types";

type Run = (command: string, params?: Record<string, unknown>) => void;

export type Source = "chromium" | "gecko" | "webkit" | "single";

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

export default function Detail({
  browser,
  run,
  onBack,
  others = [],
}: Readonly<{
  browser: BrowserView;
  run: Run;
  /// Without a way back the screen is not open, so it draws nothing.
  onBack?: () => void;
  others?: BrowserView[];
}>) {
  const t = useWords();
  const language = useSpoken();
  const [manager, setManager] = useState<{ said: string; failed: boolean } | null>(null);
  const [editing, setEditing] = useState(false);
  const [asking, setAsking] = useState(false);
  const [creating, setCreating] = useState(false);
  /// The profiles there were when «New profile» opened: any other one is marked new.
  const [before, setBefore] = useState<string[] | null>(null);
  const saving = useRef(false);
  const pressed = useRef<{ id: string; step: number } | null>(null);
  const arrows = useRef(new Map<string, HTMLButtonElement>());

  useEffect(() => {
    setManager(null);
    setAsking(false);
    setEditing(false);
    setCreating(false);
    setBefore(null);
    saving.current = false;
  }, [browser.id]);

  const reread = useCallback(() => run("browsers_list"), [run]);

  // The browser may write its profiles after the dialog closed, so coming back still looks again.
  useEffect(() => {
    if (!before || creating) return;
    window.addEventListener("focus", reread);
    return () => window.removeEventListener("focus", reread);
  }, [before, creating, reread]);

  useEffect(() => {
    if (saving.current) {
      saving.current = false;
      setEditing(false);
    }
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
  const meta = (p: ProfileView) => {
    if (p.picture) return t("profilesMetaPhoto", { folder: p.id });
    if (p.color_from === "browser")
      return t("profilesMetaBrowser", { folder: p.id, browser: browser.name });
    return t("profilesMetaOwn", { folder: p.id });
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
        <span className="flex shrink-0 gap-px">
          <button
            type="button"
            aria-label={t("browserEdit", { browser: browser.name })}
            onClick={() => setEditing(true)}
            className={GHOST}
          >
            ✎
          </button>
          <button
            type="button"
            aria-label={t("browserDuplicate", { browser: browser.name })}
            onClick={() => run("browsers_duplicate", { id: browser.id })}
            className={GHOST}
          >
            ⧉
          </button>
          {browser.custom && (
            <button
              type="button"
              aria-label={t("browserRemove", { browser: browser.name })}
              onClick={() => setAsking(true)}
              className="grid h-6 w-6 shrink-0 place-items-center rounded text-muted hover:bg-danger/10 hover:text-danger"
            >
              ✕
            </button>
          )}
        </span>
        <Switch
          on={!browser.hidden}
          label={t("browserShow", { browser: browser.name })}
          onChange={(next) => run("browsers_set_hidden", { id: browser.id, hidden: !next })}
        />
      </div>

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
        {editing ? (
          <Form
            initial={browser}
            rows={rowsOf(browser)}
            shown={browser.shown_keys}
            others={others}
            detected={!browser.custom}
            onCancel={() => {
              saving.current = false;
              setEditing(false);
            }}
            onSave={(edit) => {
              saving.current = true;
              run("browsers_update", { id: browser.id, edit });
            }}
          />
        ) : (
          <div className="flex items-center gap-3 px-3.5 py-3">
            <Icon browser={browser} />
            <div className="min-w-0 flex-1">
              <p className="truncate text-md font-medium">{browser.name}</p>
              <p className="mt-px truncate text-sm text-mut">
                {browser.custom ? browser.exe : facts.join(" · ")}
              </p>
            </div>
          </div>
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
              {profiles.map((p, at) => {
                const key = p.key ?? browser.shown_keys[p.id];
                return (
                  <li
                    key={p.id}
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
                        {fresh.includes(p.id) && <Tag tone="good">{t("profilesTagNew")}</Tag>}
                      </p>
                      <p className="mt-px truncate text-sm text-mut">{meta(p)}</p>
                    </div>
                    {p.is_default ? (
                      <Tag tone="good">{t("profilesTagDefault")}</Tag>
                    ) : (
                      !p.hidden && (
                        <Button
                          kind="ghost"
                          small
                          onClick={() =>
                            run("browsers_make_profile_default", { id: browser.id, profile: p.id })
                          }
                        >
                          {t("profilesMakeDefault")}
                        </Button>
                      )
                    )}
                    {!p.hidden && key && (
                      <kbd className="shrink-0 rounded border border-edge px-1.5 font-mono text-sm">
                        {key}
                      </kbd>
                    )}
                    <span className="flex shrink-0 gap-px">
                      <button
                        type="button"
                        aria-label={t("profilesUp", { profile: p.name })}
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
                        disabled={at === ids.length - 1}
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
              })}
            </ul>
          )}
          {!guarded && (source === "chromium" || source === "gecko") && (
            <div className="flex items-center gap-3 border-t border-hair px-3.5 py-3">
              <p className="m-0 min-w-0 flex-1 text-sm text-mut">
                {source === "gecko" ? t("profilesHowGecko") : t("profilesHowChromium")}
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
