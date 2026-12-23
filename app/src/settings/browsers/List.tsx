import { invoke } from "@tauri-apps/api/core";
import { useCallback, useEffect, useLayoutEffect, useRef, useState } from "react";
import { useSpoken, useWords, type Words } from "../../i18n";
import { saidPlainly } from "../../refusal";
import { BrowserIcon } from "../DestinationFace";
import { returnTo, type Spot, spotOf } from "../focus";
import KeepFocus from "../KeepFocus";
import {
  Button,
  Card,
  Choice,
  IconButton,
  PageHead,
  Problem,
  Section,
  Switch,
  Text,
} from "../parts";
import { setGrouped, showAll } from "../profiles";
import Sorting, { Grip, SortRow } from "../Sorting";
import { useToast } from "../Toasts";
import Detail from "./Detail";
import Form from "./Form";
import { BLANK, type BrowserView, type Edit, orRefused, type ProfileView, rowsOf } from "./types";

type Layout = "grouped" | "separate";

const LAYOUTS: { id: Layout; label: "browsersGrouped" | "browsersSeparate" }[] = [
  { id: "grouped", label: "browsersGrouped" },
  { id: "separate", label: "browsersSeparate" },
];

type Prefs = { prefs: { group_profiles?: boolean } };

/// The order the picker hands its keys out in, `KEYS` in core.
const KEYS = "123456789QWERTYASDFGHZXCVBN";

/// The keys this browser takes in the picker, in order: one per profile shown, or its own.
function keysOf(browser: BrowserView): string[] {
  const profiles = browser.profiles;
  if (profiles.length === 0) return browser.shown_keys[""] ? [browser.shown_keys[""]] : [];
  return profiles.flatMap((p) => (!p.hidden && p.key ? [p.key] : []));
}

/// «teclas 1 a 4» only when every key between the two is the browser's; otherwise each one.
function sayKeys(keys: string[], t: Words): string | null {
  if (keys.length === 0) return null;
  if (keys.length === 1) return t("browsersKey", { key: keys[0] });
  if (KEYS.includes(keys.join("")))
    return t("browsersKeysRange", { first: keys[0], last: keys[keys.length - 1] });
  return t("browsersKeys", { keys: keys.join(", ") });
}

function sayProfiles({ custom, profiles }: BrowserView, t: Words): string | null {
  const count = profiles.length;
  if (count === 0) return custom ? null : t("browsersSingleProfile");
  const shown = profiles.filter((p) => !p.hidden).length;
  return shown === count ? t("profiles", { count }) : t("browsersProfilesShown", { shown, count });
}

function describe(browser: BrowserView, t: Words): string {
  const said = browser.hidden
    ? [t("browsersHidden")]
    : [
        sayProfiles(browser, t),
        sayKeys(keysOf(browser), t),
        browser.private ? null : t("browsersPrivateNo"),
      ];
  const whole = browser.custom ? [t("browserMine"), ...said, browser.exe] : said;
  return whole.filter((one) => one !== null).join(" · ");
}

/// Each avatar sits over the next, so the one before keeps its letter whole and the next only
/// loses an edge its own letter never reaches. A hidden one fades on a solid disc, so the one
/// beneath does not show through it.
function Avatar({ profile, above }: { profile: ProfileView; above: number }) {
  return (
    <span
      className="relative -ml-1 h-[22px] w-[22px] shrink-0 rounded-full bg-card shadow-[0_0_0_2px_var(--card)] first:ml-0"
      style={{ zIndex: above }}
    >
      {profile.picture ? (
        <img
          src={profile.picture}
          alt=""
          className={`h-full w-full rounded-full object-cover ${profile.hidden ? "opacity-35" : ""}`}
        />
      ) : (
        <span
          className={`grid h-full w-full place-items-center rounded-full text-xs font-bold text-white ${profile.hidden ? "opacity-35" : ""}`}
          style={{ background: profile.color }}
        >
          {profile.initial}
        </span>
      )}
    </span>
  );
}

function Chevron() {
  return (
    <svg
      viewBox="0 0 24 24"
      width={16}
      height={16}
      aria-hidden="true"
      className="fill-none stroke-current"
      strokeWidth={2}
      strokeLinecap="round"
      strokeLinejoin="round"
    >
      <path d="m9 6 6 6-6 6" />
    </svg>
  );
}

function Row({
  browser: b,
  onShow,
  onOpen,
}: {
  browser: BrowserView;
  onShow: (shown: boolean) => void;
  onOpen: (from: HTMLElement) => void;
}) {
  const t = useWords();
  const said = describe(b, t);
  return (
    <SortRow id={b.id}>
      <Grip label={t("sortHandle", { name: b.name })} />
      <span className={b.hidden ? "opacity-50" : ""}>
        <BrowserIcon src={b.icon} />
      </span>
      <div className={`min-w-0 flex-1 ${b.hidden ? "opacity-50" : ""}`}>
        <Text kind="title" className="truncate">
          {b.name}
        </Text>
        <Text kind="note" className="mt-px truncate" title={said}>
          {said}
        </Text>
      </div>
      {b.profiles.length > 0 && (
        <span className="isolate flex shrink-0" aria-hidden="true">
          {b.profiles.map((p, at) => (
            <Avatar key={p.id} profile={p} above={b.profiles.length - at} />
          ))}
        </span>
      )}
      <Switch on={!b.hidden} label={t("browserShow", { browser: b.name })} onChange={onShow} />
      <IconButton
        data-part="open"
        aria-label={t("browsersOpen", { browser: b.name })}
        onClick={(event) => onOpen(event.currentTarget)}
      >
        <Chevron />
      </IconButton>
    </SortRow>
  );
}

export default function Browsers() {
  const t = useWords();
  const language = useSpoken();
  const toast = useToast();
  const [list, setList] = useState<BrowserView[] | null>(null);
  const [grouped, setGroupedHere] = useState(true);
  const [problem, setProblem] = useState<string | null>(null);
  const [adding, setAdding] = useState(false);
  /// The browser whose own screen is open in place of the list.
  const [open, setOpen] = useState<string | null>(null);
  const [looking, setLooking] = useState(false);
  /// The button that opened the browser's screen, for the focus to go back to it or near it.
  const came = useRef<Spot | null>(null);
  /// Set once the person picks a layout, so a late first read cannot undo the pick.
  const picked = useRef(false);

  const fail = useCallback((e: unknown) => setProblem(saidPlainly(language, e)), [language]);

  const show = useCallback((next: BrowserView[]) => {
    setList(next);
    setProblem(null);
  }, []);

  /// Whether it was done, once it is known: what was refused is already said here.
  const run = useCallback(
    (command: string, params: Record<string, unknown> = {}): Promise<boolean> =>
      invoke<BrowserView[]>(command, params).then(
        (next) => {
          show(next);
          return true;
        },
        (e: unknown) => {
          fail(e);
          return false;
        },
      ),
    [show, fail],
  );

  useEffect(() => void run("browsers_list"), [run]);

  // Grouped unless the person said otherwise, the way the picker reads it.
  useEffect(() => {
    void invoke<Prefs>("prefs_get")
      .then((s) => {
        if (!picked.current) setGroupedHere(s?.prefs?.group_profiles ?? true);
      })
      .catch(fail);
  }, [fail]);

  const opened = open ? list?.find((b) => b.id === open) : undefined;

  // A browser gone since its screen opened, after a rescan or a removal there, takes the list back.
  useEffect(() => {
    if (open && !opened) setOpen(null);
  }, [open, opened]);

  const listed = opened === undefined;
  useLayoutEffect(() => {
    if (!listed || !came.current) return;
    returnTo(came.current);
    came.current = null;
  }, [listed]);

  if (list === null) return <PageHead title={t("navBrowsers")} note={t("browsersIntro")} />;

  if (opened)
    return (
      <Detail
        key={opened.id}
        browser={opened}
        run={run}
        others={list.filter((o) => o.id !== opened.id)}
        problem={problem}
        onBack={() => setOpen(null)}
      />
    );

  /// Looks again without bringing back what was hidden: «Mostrar todo» is the one that does.
  const lookAgain = () => {
    setLooking(true);
    void invoke<{ added?: number; removed?: number } | null>("maintenance_rescan")
      .then((said) =>
        invoke<BrowserView[]>("browsers_list").then((next) => {
          show(next);
          toast({
            title: t("browsersScanDone"),
            note: t("browsersScanResult", { added: said?.added ?? 0, gone: said?.removed ?? 0 }),
          });
        }),
      )
      .catch(fail)
      .finally(() => setLooking(false));
  };

  const bringAllBack = () => {
    void showAll<BrowserView[]>()
      .then((next) => {
        show(next);
        toast({ title: t("browsersShowAllDone"), note: t("browsersShowAllNote") });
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

  const add = async (edit: Edit) => {
    if (await run("browsers_add", { edit })) setAdding(false);
  };

  const detectedNone = list.every((b) => b.custom);
  const anyHidden = list.some((b) => b.hidden || b.profiles.some((p) => p.hidden));

  return (
    <>
      <PageHead title={t("navBrowsers")} note={t("browsersIntro")}>
        <Button kind="ghost" aria-disabled={looking} onClick={lookAgain}>
          {t("browsersRescan")}
        </Button>
        <Button
          kind="primary"
          onClick={(event) => {
            // WebKit does not focus a clicked button, and the form returns to where focus was.
            event.currentTarget.focus();
            setAdding(true);
          }}
        >
          {t("browsersAdd")}
        </Button>
      </PageHead>

      {problem && <Problem role="alert">{problem}</Problem>}

      <Section
        title={t("browsersHere")}
        aside={
          <>
            <KeepFocus>
              {anyHidden && (
                <Button kind="ghost" small onClick={bringAllBack}>
                  {t("browsersShowAll")}
                </Button>
              )}
            </KeepFocus>
            <fieldset
              aria-label={t("browsersGroupTitle")}
              title={grouped ? t("browsersGroupOn") : t("browsersGroupOff")}
            >
              <Choice
                options={LAYOUTS}
                value={grouped ? "grouped" : "separate"}
                label={t("browsersGroupTitle")}
                onPick={layOut}
              />
            </fieldset>
          </>
        }
      >
        <Card>
          {list.length > 0 && (
            <Sorting
              label={t("browsersHere")}
              rows={list}
              onOrder={(ids) => orRefused(run("browsers_reorder", { ids }))}
            >
              {list.map((b) => (
                <Row
                  key={b.id}
                  browser={b}
                  onShow={(shown) => void run("browsers_set_hidden", { id: b.id, hidden: !shown })}
                  onOpen={(from) => {
                    came.current = spotOf(from);
                    setAdding(false);
                    setOpen(b.id);
                  }}
                />
              ))}
            </Sorting>
          )}
          {detectedNone && (
            <Text kind="note" className="border-hair px-3.5 py-4 text-center not-first:border-t">
              {t("browsersNone")}
            </Text>
          )}
          {adding && (
            <Form
              initial={BLANK}
              rows={rowsOf()}
              others={list}
              onCancel={() => setAdding(false)}
              onSave={add}
            />
          )}
        </Card>
        <Button
          kind="ghost"
          small
          className="self-start"
          onClick={() => void invoke("picker_preview").catch(fail)}
        >
          {t("browsersSeeInPicker")}
        </Button>
      </Section>
    </>
  );
}
