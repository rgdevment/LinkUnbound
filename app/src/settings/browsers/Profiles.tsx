import { invoke } from "@tauri-apps/api/core";
import { useCallback, useEffect, useState } from "react";
import { useSpoken, useWords } from "../../i18n";
import { saidPlainly } from "../../refusal";
import KeepFocus from "../KeepFocus";
import { useTell } from "../Live";
import { Button, Card, Section, Switch, Tag, Text } from "../parts";
import { openProfileManager } from "../profiles";
import Sorting, { Grip, SortRow } from "../Sorting";
import { KeyBox, type Save, useKey } from "./keys";
import NewProfile from "./NewProfile";
import { PALETTE } from "./palette";
import { type BrowserView, orRefused, type ProfileView, type Run } from "./types";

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
  const read = () => void run("browsers_read_profiles", { id: browser.id });
  return (
    <div className="flex flex-col gap-2 border-b border-hair px-3.5 py-3">
      <div role="status" className="flex flex-col gap-2">
        <Text kind="title">
          {t(refused ? "profilesRefusedTitle" : "profilesGuardedTitle", { browser: browser.name })}
        </Text>
        <Text kind="note">
          {t(refused ? "profilesRefusedBody" : "profilesGuardedBody", { browser: browser.name })}{" "}
          {kept ? t("profilesGuardedKept") : t("profilesGuardedNone", { browser: browser.name })}
        </Text>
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
            <Text as="span" kind="note">
              {t("profilesGuardedReadNote")}
            </Text>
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

const FIRST = "default";

function ProfileRow({
  browser,
  profile: p,
  fresh,
  meta,
  others,
  save,
  run,
}: {
  browser: BrowserView;
  profile: ProfileView;
  fresh: boolean;
  meta: string;
  others: BrowserView[];
  save: Save;
  run: Run;
}) {
  const t = useWords();
  const tell = useTell();
  const { key, problem, change } = useKey(browser, p.id, others, save);
  const off = p.hidden || browser.hidden;
  const makeDefault = async () => {
    if (await run("browsers_make_profile_default", { id: browser.id, profile: p.id }))
      tell(t("profilesDefaultNow", { profile: p.name }));
  };
  return (
    <SortRow id={p.id}>
      <Grip
        label={t("sortHandle", { name: p.name })}
        more={p.is_default || p.hidden ? [] : [{ id: FIRST, label: t("profilesMakeDefault") }]}
        onMore={() => void makeDefault()}
      />
      <button
        type="button"
        aria-label={t("profilesColorChange", { profile: p.name })}
        aria-description={meta}
        title={t("profilesColorTip")}
        onClick={() =>
          void run("browsers_set_profile_color", {
            id: browser.id,
            profile: p.id,
            color: nextColor(p),
          })
        }
        className={`shrink-0 cursor-pointer rounded-full ${off ? "opacity-55" : ""}`}
      >
        <Badge profile={p} />
      </button>
      <div className={`min-w-0 flex-1 ${off ? "opacity-55" : ""}`} title={meta}>
        <Text kind="title" className="truncate">
          {p.name}
        </Text>
        {problem ? (
          <Text kind="problem" role="alert" className="mt-px">
            {problem}
          </Text>
        ) : (
          <Text kind="note" className="mt-px truncate">
            {p.hidden ? t("browsersHidden") : t("profilesFolder", { folder: p.id })}
          </Text>
        )}
      </div>
      {p.is_default && <Tag tone="good">{t("profilesTagDefault")}</Tag>}
      {fresh && <Tag>{t("profilesTagNew")}</Tag>}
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
      <Switch
        on={!p.hidden}
        disabled={browser.hidden}
        label={t("profilesShow", { profile: p.name })}
        onChange={(next) =>
          void run("browsers_set_profile_hidden", {
            id: browser.id,
            profile: p.id,
            hidden: !next,
          })
        }
      />
    </SortRow>
  );
}

export default function Profiles({
  browser,
  others,
  save,
  run,
}: {
  browser: BrowserView;
  others: BrowserView[];
  save: Save;
  run: Run;
}) {
  const t = useWords();
  const language = useSpoken();
  const [manager, setManager] = useState<{ said: string; failed: boolean } | null>(null);
  const [creating, setCreating] = useState(false);
  /// The profiles there were when «New profile» opened: any other one is marked new.
  const [before, setBefore] = useState<string[] | null>(null);

  const reread = useCallback(() => void run("browsers_list"), [run]);

  // The browser may write its profiles after the dialog closed, so coming back still looks again.
  useEffect(() => {
    if (!before || creating) return;
    window.addEventListener("focus", reread);
    return () => window.removeEventListener("focus", reread);
  }, [before, creating, reread]);

  const { profiles } = browser;
  const source = sourceOf(browser, profiles);
  const guarded = browser.profiles_guarded != null;
  const managed = !guarded && (source === "chromium" || source === "gecko");
  const ids = profiles.map((p) => p.id);
  const fresh = before ? ids.filter((id) => !before.includes(id)) : [];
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

  return (
    <>
      <KeepFocus>
        <Section
          title={t("profilesTitle")}
          aside={
            managed && (
              <>
                <Button kind="ghost" small onClick={manage}>
                  {t("profilesManage", { browser: browser.short })}
                </Button>
                <Button
                  small
                  onClick={(event) => {
                    // WebKit does not focus a clicked button, and the dialog returns to where focus was.
                    event.currentTarget.focus();
                    setBefore(ids);
                    setCreating(true);
                  }}
                >
                  {t("profilesNew")}
                </Button>
              </>
            )
          }
        >
          <Card>
            {guarded && <GuardedNote browser={browser} kept={profiles.length > 0} run={run} />}
            {profiles.length > 0 && (
              <Sorting
                label={t("profilesTitle")}
                rows={profiles}
                onOrder={(order) =>
                  orRefused(run("browsers_reorder_profiles", { id: browser.id, profiles: order }))
                }
              >
                {profiles.map((p) => (
                  <ProfileRow
                    key={p.id}
                    browser={browser}
                    profile={p}
                    fresh={fresh.includes(p.id)}
                    meta={meta(p)}
                    others={others}
                    save={save}
                    run={run}
                  />
                ))}
              </Sorting>
            )}
            {profiles.length === 0 && !guarded && (
              <Text kind="note" className="px-3.5 py-3">
                {source === "webkit" ? t("profilesWebkit") : t("profilesSingle")}
              </Text>
            )}
          </Card>
          {managed && <Text kind="note">{how()}</Text>}
          {manager && (
            <Text kind={manager.failed ? "problem" : "text"} role="status">
              {manager.said}
            </Text>
          )}
          {fresh.length > 0 && !creating && (
            <Text kind="text" role="status">
              {t("profilesFound", { count: fresh.length })}. {t("profilesFoundNote")}
            </Text>
          )}
        </Section>
      </KeepFocus>
      {creating && (
        <NewProfile
          browser={browser}
          found={fresh.length}
          reread={reread}
          onClose={() => setCreating(false)}
        />
      )}
    </>
  );
}
