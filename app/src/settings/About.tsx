import { invoke } from "@tauri-apps/api/core";
import { openUrl } from "@tauri-apps/plugin-opener";
import { useCallback, useEffect, useRef, useState } from "react";
import copanda from "../assets/copanda.svg";
import bear from "../assets/tabear.svg";
import tisty from "../assets/tisty.svg";
import { type Key, useSpoken, useWords } from "../i18n";
import { composed } from "../markdown";
import { platform } from "../platform";
import { offerMoved, saidPlainly } from "../refusal";
import { CloudOff, Code, Gift, Key as KeyIcon } from "./Icons";
import {
  Button,
  Card,
  CardButton,
  Line,
  PageHead,
  Problem,
  Progress,
  Section,
  Strong,
  Success,
  Switch,
  Tag,
  Text,
} from "./parts";
import Star from "./Star";
import { downloadPage, type Ready, type StoreWait, type Underway } from "./update";

const REPO = "https://github.com/rgdevment/LinkUnbound";
const COFFEE = "https://buymeacoffee.com/rgdevment";
const COPANDA = "https://www.copanda.app/";
const TISTY = "https://www.tisty.app/";
const SPONSOR = "https://github.com/sponsors/rgdevment";
const RATING = "ms-windows-store://review/?ProductId=9N9F7C8Q43KC";
const SHELF = "ms-windows-store://downloadsandupdates";
const ALTERNATIVETO = "https://alternativeto.net/software/linkunbound/";

type Build = {
  version: string;
  license: string;
  repository: string;
  candidates: boolean;
  candidatesApply: boolean;
  keptByTheStore: boolean;
  notSold?: boolean;
};

const WAITS: Record<StoreWait, Key> = {
  queued: "updateComingWhy",
  paused: "updatePausedWhy",
  notYet: "updateNotYetWhy",
};

function howItInstalls(newer: Ready): Key {
  if (newer.installs) return newer.route === "store" ? "updateStore" : "updateAsk";
  if (newer.coming) return WAITS[newer.coming];
  return newer.route === "store" ? "updateLanded" : "updateFromMount";
}

function headline(newer: Ready): Key {
  return newer.installs || newer.coming === "paused" ? "updateOffered" : "updateComing";
}

function nothingFound(build: Build | null): Key {
  if (!build?.keptByTheStore) return "lookNowNone";
  return build.notSold ? "lookNotSold" : "lookNowNoneStore";
}

function External({ href, said }: { href: string; said: string }) {
  return (
    <Button kind="ghost" small onClick={() => void openUrl(href).catch(noop)}>
      {said}
    </Button>
  );
}

type Shelf = "notices" | "licences";

function Notices({ text, label }: { text: string; label: string }) {
  const box = useRef<HTMLElement>(null);

  useEffect(() => {
    const holder = box.current;
    if (!holder) return;
    holder.replaceChildren(composed(text));
    const clicked = (event: Event) => {
      const link = (event.target as HTMLElement).closest("a");
      if (!link) return;
      event.preventDefault();
      void openUrl(link.href).catch(noop);
    };
    holder.addEventListener("click", clicked);
    return () => holder.removeEventListener("click", clicked);
  }, [text]);

  return <section ref={box} className="notices" aria-label={label} />;
}

const GIVES = {
  star: "text-caution",
  shop: "text-brand",
  heart: "text-danger",
  coffee: "text-caution",
} as const;

function Gives({
  said,
  where,
  wide,
  tone,
  onPick,
  children,
}: {
  said: string;
  where: string;
  wide?: boolean;
  tone: keyof typeof GIVES;
  onPick: () => void;
  children: React.ReactNode;
}) {
  return (
    <CardButton onClick={onPick} className={wide ? "col-span-2" : ""}>
      <svg
        viewBox="0 0 16 16"
        fill="currentColor"
        aria-hidden="true"
        className={`size-[17px] shrink-0 ${GIVES[tone]}`}
      >
        {children}
      </svg>
      <span className="flex min-w-0 flex-col">
        <Text as="span" kind="title">
          {said}
        </Text>
        <Text as="span" kind="note" className="truncate">
          {where}
        </Text>
      </span>
    </CardButton>
  );
}

function Tool({
  icon,
  said,
  note,
  onPick,
}: {
  icon: string;
  said: string;
  note: string;
  onPick: () => void;
}) {
  return (
    <CardButton onClick={onPick}>
      <img src={icon} alt="" className="bear size-7 object-contain" />
      <span className="flex min-w-0 flex-1 flex-col">
        <Text as="span" kind="title">
          {said}
        </Text>
        <Text as="span" kind="note" className="mt-0.5 leading-normal">
          {note}
        </Text>
      </span>
    </CardButton>
  );
}

/// One line about updates: its dot, what it says, and what can be done.
function State({ ok, children }: { ok?: boolean; children: React.ReactNode }) {
  return (
    <Card>
      <div className="flex min-h-[52px] items-center gap-3 px-3.5 py-[11px]">
        <Pip ok={ok} />
        {children}
      </div>
    </Card>
  );
}

function Pip({ ok }: { ok?: boolean }) {
  return (
    <span
      aria-hidden="true"
      className={`size-2 shrink-0 rounded-full ${ok ? "bg-good" : "bg-brand"}`}
    />
  );
}

/// The line under a settled look: what the look is doing, nothing after a failed one, or what it found.
function nothingLine(
  looking: boolean,
  unheard: boolean,
  nothingNewer: boolean,
  build: Build | null,
): Key | null {
  if (looking) return "lookingNow";
  if (unheard) return null;
  const stated = nothingNewer || !build?.keptByTheStore || build.notSold;
  return stated ? nothingFound(build) : "lookStoreKeeps";
}

function Getting({ newer, step, asked }: { newer: Ready; step: Underway | null; asked: boolean }) {
  const t = useWords();

  if (!step) {
    return <Text kind="note">{t(asked ? "updateStarting" : howItInstalls(newer))}</Text>;
  }
  if (step.stage === "installing") {
    return (
      <Text kind="note">
        {t(newer.route === "store" ? "updateInstallingStore" : "updateInstalling")}
      </Text>
    );
  }
  return (
    <>
      <Text kind="note">{t("updateGetting", { progress: `${step.far} %` })}</Text>
      <Progress far={step.far} label={t("updateInstall")} />
    </>
  );
}

function Offer({
  ready,
  nothingNewer,
  step,
  build,
  onProblem,
  onSettled,
  onLook,
}: {
  ready: Ready | null;
  nothingNewer: boolean;
  step: Underway | null;
  build: Build | null;
  onProblem: (why: string | null) => void;
  onSettled: () => void;
  onLook: (pressed?: boolean) => Promise<unknown>;
}) {
  const t = useWords();
  const language = useSpoken();
  const [looking, setLooking] = useState(false);
  const [asked, setAsked] = useState(false);
  const [failed, setFailed] = useState(false);
  const [unheard, setUnheard] = useState(false);

  const lookAgain = () => {
    setLooking(true);
    setUnheard(false);
    onProblem(null);
    onLook(true)
      .catch((e: unknown) => {
        setUnheard(true);
        onProblem(saidPlainly(language, e));
      })
      .finally(() => setLooking(false));
  };

  const newer = ready;
  const line = nothingLine(looking, unheard, nothingNewer, build);

  if (!newer) {
    return (
      <State ok>
        <Text kind="title" className="min-w-0 flex-1">
          {line && t(line)}
        </Text>
        <Button small disabled={looking} onClick={lookAgain}>
          {t("lookNow")}
        </Button>
      </State>
    );
  }

  return (
    <State>
      <div className="min-w-0 flex-1" aria-live="polite">
        <Text kind="title">
          {newer.version ? t("updateThere", { version: newer.version }) : t(headline(newer))}
        </Text>
        <Getting newer={newer} step={step} asked={asked} />
      </div>
      {!step && newer.coming && (
        <Button small onClick={() => void openUrl(SHELF).catch(noop)}>
          {t("updateOpenShop")}
        </Button>
      )}
      {!step && newer.installs && (
        <Button
          kind="primary"
          small
          disabled={asked}
          onClick={() => {
            setAsked(true);
            setFailed(false);
            onProblem(null);
            invoke("update_install")
              // Every other route takes the process with it, and a button handed back there would
              // only offer an update to a copy on its way out.
              .then(() => {
                if (newer.route !== "store") return;
                setAsked(false);
                onSettled();
                lookAgain();
              })
              .catch((e: unknown) => {
                setAsked(false);
                onSettled();
                onProblem(saidPlainly(language, e));
                if (offerMoved(e)) {
                  onLook().catch(() => {});
                } else {
                  setFailed(newer.route !== "store");
                }
              });
          }}
        >
          {t("updateInstall")}
        </Button>
      )}
      {!step && failed && (
        <Button
          small
          onClick={() =>
            void invoke("system_open_elsewhere", { url: downloadPage(language) }).catch(noop)
          }
        >
          {t("updateDownload")}
        </Button>
      )}
    </State>
  );
}

/// Not offered to a copy the store keeps: the store carries no candidates, so the choice would
/// change nothing there.
function Candidates({
  on,
  onChange,
  onProblem,
  onAsked,
}: {
  on: boolean;
  onChange: (next: boolean) => void;
  onProblem: (why: string | null) => void;
  onAsked: () => void;
}) {
  const t = useWords();
  const language = useSpoken();

  return (
    <Card>
      <Line title={t("candidatesTitle")} note={t("candidatesNote")}>
        <Switch
          on={on}
          label={t("candidatesTitle")}
          onChange={(wants) => {
            onChange(wants);
            onProblem(null);
            invoke("update_candidates", { wants })
              .then(onAsked)
              .catch((e: unknown) => {
                onChange(!wants);
                onProblem(saidPlainly(language, e));
              });
          }}
        />
      </Line>
    </Card>
  );
}

export default function About({
  ready,
  nothingNewer,
  step,
  starring,
  onStarSettled,
  onSettled,
  onLook,
}: {
  ready: Ready | null;
  nothingNewer: boolean;
  step: Underway | null;
  starring: boolean;
  onStarSettled: () => void;
  onSettled: () => void;
  onLook: (pressed?: boolean) => Promise<unknown>;
}) {
  const t = useWords();
  const language = useSpoken();
  const [build, setBuild] = useState<Build | null>(null);
  const [trouble, setTrouble] = useState<string | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  const [saved, setSaved] = useState<string | null>(null);
  const [preview, setPreview] = useState<string | null>(null);
  const [copied, setCopied] = useState(false);
  const [reportProblem, setReportProblem] = useState<string | null>(null);
  const [shown, setShown] = useState<{ which: Shelf; text: string } | null>(null);
  const [reading, setReading] = useState(false);
  const [refused, setRefused] = useState<Shelf | null>(null);

  const toggle = (which: Shelf) => {
    if (reading) return;
    if (shown?.which === which) return setShown(null);
    setRefused(null);
    setReading(true);
    invoke<string>("notices", { licences: which === "licences" })
      .then((text) => setShown({ which, text }))
      .catch(() => setRefused(which))
      .finally(() => setReading(false));
  };

  const failed = (e: unknown) => setReportProblem(saidPlainly(language, e));

  const showReport = () => {
    if (preview !== null) return setPreview(null);
    setReportProblem(null);
    invoke<string>("report_text").then(setPreview).catch(failed);
  };

  const copyReport = () => {
    setReportProblem(null);
    setCopied(false);
    invoke("report_copy")
      .then(() => setCopied(true))
      .catch(failed);
  };

  const report = () => {
    setReportProblem(null);
    invoke<string>("report_save").then(setSaved).catch(failed);
  };

  const look = useCallback(() => {
    setTrouble(null);
    invoke<Build>("about")
      .then(setBuild)
      .catch((e: unknown) => setTrouble(saidPlainly(language, e)));
  }, [language]);

  useEffect(look, [look]);

  const store = build?.keptByTheStore ?? false;
  const offerStar = !starring || store;
  const offerRate = store && !starring;
  const lopsided = (offerStar ? 1 : 0) + (offerRate ? 1 : 0) === 1;

  return (
    <>
      <PageHead title={t("navAbout")} />
      <div className="flex items-center gap-3.5">
        <img src={bear} alt="" className="bear h-14" />
        <div className="min-w-0">
          <Text as="h2" kind="display">
            TaBear
          </Text>
          <Text kind="text">{t("aboutMotto")}</Text>
          <Text kind="note" className="mt-0.5 flex items-center gap-2 tabular-nums">
            <span>{build?.version ?? "—"}</span>
            <span aria-hidden="true">·</span>
            <span>{build?.license ?? "—"}</span>
          </Text>
        </div>
      </div>

      <Card>
        <div className="px-3.5 py-3">
          <Text kind="text" className="leading-relaxed">
            {t("aboutWhat")}
          </Text>
          <Text kind="note" className="mt-1 leading-relaxed">
            {t("aboutPrivacy")}
          </Text>
          <div className="mt-2.5 flex flex-wrap gap-1.5">
            <Tag>
              <KeyIcon />
              {t("badgeLocal")}
            </Tag>
            <Tag>
              <Code />
              {t("badgeOpen")}
            </Tag>
            <Tag>
              <Gift />
              {t("badgeFree")}
            </Tag>
            <Tag>
              <CloudOff />
              {t("badgeQuiet")}
            </Tag>
          </div>
        </div>
      </Card>

      <div>
        <Button small onClick={() => invoke("welcome_show").catch(noop)}>
          {t("aboutWelcome")}
        </Button>
      </div>

      {trouble && (
        <div className="flex flex-col items-start gap-1.5">
          <Problem role="alert">
            {t("aboutFailed")} · {trouble}
          </Problem>
          <Button small onClick={look}>
            {t("tryAgain")}
          </Button>
        </div>
      )}

      {problem && <Problem role="alert">{problem}</Problem>}

      {!platform().offersUpdates && (
        <State ok>
          <Text kind="title">{t("updateByPackages")}</Text>
        </State>
      )}

      {platform().offersUpdates && (
        <Offer
          ready={ready}
          nothingNewer={nothingNewer}
          step={step}
          build={build}
          onProblem={setProblem}
          onSettled={onSettled}
          onLook={onLook}
        />
      )}

      {build?.candidatesApply && (
        <Candidates
          on={build.candidates}
          onChange={(next) => setBuild((was) => (was ? { ...was, candidates: next } : was))}
          onProblem={setProblem}
          onAsked={onLook}
        />
      )}

      {starring && <Star store={store} onSettled={onStarSettled} />}

      <Section title={t("aboutSponsorSection")}>
        <Text kind="note" className="leading-relaxed">
          {t("aboutSupportWhy")}
        </Text>
        <div className="grid grid-cols-2 gap-2">
          {offerStar && (
            <Gives
              tone="star"
              wide={lopsided}
              said={t("aboutStar")}
              where="github.com/rgdevment/LinkUnbound"
              onPick={() => void openUrl(REPO).catch(noop)}
            >
              <path d="M8 1.2l2.1 4.3 4.7.7-3.4 3.3.8 4.7L8 12l-4.2 2.2.8-4.7L1.2 6.2l4.7-.7L8 1.2z" />
            </Gives>
          )}
          {offerRate && (
            <Gives
              tone="shop"
              said={t("aboutRate")}
              where="Microsoft Store"
              onPick={() => void openUrl(RATING).catch(noop)}
            >
              <path d="M2.5 3h11a1 1 0 0 1 1 1v7a1 1 0 0 1-1 1h-8l-4 3V4a1 1 0 0 1 1-1Z" />
            </Gives>
          )}
          <Gives
            tone="heart"
            said={t("aboutGitHubSponsor")}
            where="github.com/sponsors"
            onPick={() => void openUrl(SPONSOR).catch(noop)}
          >
            <path d="M8 14.25 7.16 13.5C3 9.8 1 7.6 1 5.1 1 3 2.6 1.5 4.5 1.5c1.3 0 2.6.7 3.5 1.8.9-1.1 2.2-1.8 3.5-1.8 1.9 0 3.5 1.5 3.5 3.6 0 2.5-2 4.7-6.16 8.4Z" />
          </Gives>
          <Gives
            tone="coffee"
            said={t("aboutSponsor")}
            where="buymeacoffee.com"
            onPick={() => void openUrl(COFFEE).catch(noop)}
          >
            <path d="M1 5h9v5a3 3 0 0 1-3 3H4a3 3 0 0 1-3-3V5Zm10 0h1.5A2.5 2.5 0 0 1 15 7.5 2.5 2.5 0 0 1 12.5 10H11V5ZM1 14h9v1H1v-1Z" />
          </Gives>
        </div>
      </Section>

      <Section title={t("aboutOtherTools")}>
        <Tool
          icon={tisty}
          said={t("aboutTisty")}
          note={t("aboutTistyNote")}
          onPick={() => void openUrl(TISTY).catch(noop)}
        />
        <Tool
          icon={copanda}
          said={t("aboutCoPanda")}
          note={t("aboutCoPandaNote")}
          onPick={() => void openUrl(COPANDA).catch(noop)}
        />
      </Section>

      <Section title={t("troubleSection")}>
        <Text kind="note" className="leading-relaxed">
          {t("reportWhat")} <Strong>{t("reportStays")}</Strong> {t("reportPick")}
        </Text>
        <div className="flex flex-wrap gap-2">
          <Button small onClick={showReport} aria-expanded={preview !== null}>
            {t(preview === null ? "reportShow" : "reportHide")}
          </Button>
          <Button small onClick={copyReport}>
            {t("reportCopy")}
          </Button>
          <Button small onClick={report}>
            {t("reportGo")}
          </Button>
          <Button small onClick={() => void openUrl(`${REPO}/issues`).catch(noop)}>
            {t("aboutIssue")}
          </Button>
        </div>
        {reportProblem && <Problem role="alert">{reportProblem}</Problem>}
        {copied && <Success>{t("reportCopied")}</Success>}
        {saved && <Success>{t("reportSaved", { path: saved })}</Success>}
        {preview !== null && (
          <section aria-label={t("reportShow")}>
            <Card>
              <Text
                as="pre"
                kind="data"
                className="max-h-80 overflow-auto px-3 py-2 wrap-anywhere whitespace-pre-wrap select-text"
              >
                {preview}
              </Text>
            </Card>
          </section>
        )}
      </Section>

      <div className="flex flex-wrap gap-1 border-t border-hair pt-3">
        <External href={build?.repository ?? REPO} said={t("aboutRepo")} />
        <External href={ALTERNATIVETO} said="AlternativeTo" />
        <External href={`${REPO}/blob/main/PRIVACY.md`} said={t("aboutPrivacyLink")} />
        <Button
          kind="ghost"
          small
          aria-expanded={shown?.which === "notices"}
          onClick={() => toggle("notices")}
        >
          {t("aboutNotices")}
        </Button>
        <Button
          kind="ghost"
          small
          aria-expanded={shown?.which === "licences"}
          onClick={() => toggle("licences")}
        >
          {t("aboutLicences")}
        </Button>
      </div>
      {refused && (
        <Problem role="alert">
          {t(refused === "licences" ? "licencesRefused" : "noticesRefused")}
        </Problem>
      )}
      {shown && (
        <Card>
          <Notices
            text={shown.text}
            label={t(shown.which === "licences" ? "aboutLicences" : "aboutNotices")}
          />
        </Card>
      )}
    </>
  );
}

function noop() {}
