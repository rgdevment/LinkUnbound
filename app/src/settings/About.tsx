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
import { Card, Line, Switch } from "./parts";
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

function External({ href, children }: { href: string; children: string }) {
  return (
    <button type="button" onClick={() => void openUrl(href).catch(noop)}>
      {children}
    </button>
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

function Rule({ said }: { said: string }) {
  return <div className="rule">{said}</div>;
}

function Badge({ said, children }: { said: string; children: React.ReactNode }) {
  return (
    <span className="badge">
      {children}
      {said}
    </span>
  );
}

function Gives({
  said,
  where,
  wide,
  onPick,
  children,
}: {
  said: string;
  where: string;
  wide?: boolean;
  onPick: () => void;
  children: React.ReactNode;
}) {
  return (
    <button type="button" onClick={onPick} className={wide ? "give wide" : "give"}>
      <svg viewBox="0 0 16 16" aria-hidden="true">
        {children}
      </svg>
      <span className="min-w-0">
        <b>{said}</b>
        <span>{where}</span>
      </span>
    </button>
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
    <button type="button" className="tool" onClick={onPick}>
      <img src={icon} alt="" className="ico" />
      <span className="min-w-0 flex-1">
        <b>{said}</b>
        <span>{note}</span>
      </span>
    </button>
  );
}

function Pip({ ok }: { ok?: boolean }) {
  return <span aria-hidden="true" className={ok ? "pip ok" : "pip"} />;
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
    return <span>{t(asked ? "updateStarting" : howItInstalls(newer))}</span>;
  }
  if (step.stage === "installing") {
    return <span>{t(newer.route === "store" ? "updateInstallingStore" : "updateInstalling")}</span>;
  }
  return (
    <>
      <span>{t("updateGetting", { progress: `${step.far} %` })}</span>
      <span
        role="progressbar"
        aria-label={t("updateInstall")}
        aria-valuenow={step.far}
        aria-valuemin={0}
        aria-valuemax={100}
        className="bar"
      >
        <span style={{ width: `${step.far}%` }} />
      </span>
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
      <div className="newer">
        <Pip ok />
        <span className="grow">
          <b>{line && t(line)}</b>
        </span>
        <button type="button" disabled={looking} onClick={lookAgain} className="mild">
          {t("lookNow")}
        </button>
      </div>
    );
  }

  return (
    <div className="newer there">
      <Pip />
      <div className="grow" aria-live="polite">
        <b>{newer.version ? t("updateThere", { version: newer.version }) : t(headline(newer))}</b>
        <Getting newer={newer} step={step} asked={asked} />
      </div>
      {!step && newer.coming && (
        <button type="button" onClick={() => void openUrl(SHELF).catch(noop)} className="mild">
          {t("updateOpenShop")}
        </button>
      )}
      {!step && newer.installs && (
        <button
          type="button"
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
          className="strong"
        >
          {t("updateInstall")}
        </button>
      )}
      {!step && failed && (
        <button
          type="button"
          onClick={() =>
            void invoke("system_open_elsewhere", { url: downloadPage(language) }).catch(noop)
          }
          className="mild"
        >
          {t("updateDownload")}
        </button>
      )}
    </div>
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
      <div className="brow">
        <img src={bear} alt="" className="bear" />
        <div className="min-w-0">
          <h1>TaBear</h1>
          <p className="motto">{t("aboutMotto")}</p>
          <span className="line2">
            <span>{build?.version ?? "—"}</span>
            <i />
            <span>{build?.license ?? "—"}</span>
          </span>
        </div>
      </div>

      <div className="what-is">
        <p>{t("aboutWhat")}</p>
        <p>{t("aboutPrivacy")}</p>
        <div className="badges">
          <Badge said={t("badgeLocal")}>
            <KeyIcon />
          </Badge>
          <Badge said={t("badgeOpen")}>
            <Code />
          </Badge>
          <Badge said={t("badgeFree")}>
            <Gift />
          </Badge>
          <Badge said={t("badgeQuiet")}>
            <CloudOff />
          </Badge>
        </div>
      </div>

      <div className="row">
        <button type="button" onClick={() => invoke("welcome_show").catch(noop)} className="mild">
          {t("aboutWelcome")}
        </button>
      </div>

      {trouble && (
        <div className="alarm">
          <p role="alert">
            {t("aboutFailed")} · {trouble}
          </p>
          <button type="button" onClick={look} className="mild" style={{ marginTop: 6 }}>
            {t("tryAgain")}
          </button>
        </div>
      )}

      {problem && (
        <p role="alert" className="alarm">
          {problem}
        </p>
      )}

      {!platform().offersUpdates && (
        <div className="newer">
          <Pip ok />
          <span className="grow">
            <b>{t("updateByPackages")}</b>
          </span>
        </div>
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

      <Rule said={t("aboutSponsorSection")} />
      <p className="quiet">{t("aboutSupportWhy")}</p>
      <div className="gives">
        {offerStar && (
          <Gives
            wide={lopsided}
            said={t("aboutStar")}
            where="github.com/rgdevment/LinkUnbound"
            onPick={() => void openUrl(REPO).catch(noop)}
          >
            <path
              fill="#e3b341"
              d="M8 1.2l2.1 4.3 4.7.7-3.4 3.3.8 4.7L8 12l-4.2 2.2.8-4.7L1.2 6.2l4.7-.7L8 1.2z"
            />
          </Gives>
        )}
        {offerRate && (
          <Gives
            said={t("aboutRate")}
            where="Microsoft Store"
            onPick={() => void openUrl(RATING).catch(noop)}
          >
            <path
              fill="#0078d4"
              d="M2.5 3h11a1 1 0 0 1 1 1v7a1 1 0 0 1-1 1h-8l-4 3V4a1 1 0 0 1 1-1Z"
            />
          </Gives>
        )}
        <Gives
          said={t("aboutGitHubSponsor")}
          where="github.com/sponsors"
          onPick={() => void openUrl(SPONSOR).catch(noop)}
        >
          <path
            fill="#db61a2"
            d="M8 14.25 7.16 13.5C3 9.8 1 7.6 1 5.1 1 3 2.6 1.5 4.5 1.5c1.3 0 2.6.7 3.5 1.8.9-1.1 2.2-1.8 3.5-1.8 1.9 0 3.5 1.5 3.5 3.6 0 2.5-2 4.7-6.16 8.4Z"
          />
        </Gives>
        <Gives
          said={t("aboutSponsor")}
          where="buymeacoffee.com"
          onPick={() => void openUrl(COFFEE).catch(noop)}
        >
          <path
            fill="#c8892a"
            d="M1 5h9v5a3 3 0 0 1-3 3H4a3 3 0 0 1-3-3V5Zm10 0h1.5A2.5 2.5 0 0 1 15 7.5 2.5 2.5 0 0 1 12.5 10H11V5ZM1 14h9v1H1v-1Z"
          />
        </Gives>
      </div>

      <Rule said={t("aboutOtherTools")} />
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

      <Rule said={t("troubleSection")} />
      <p className="trouble">
        {t("reportWhat")} <b>{t("reportStays")}</b> {t("reportPick")}
      </p>
      <div className="row">
        <button
          type="button"
          onClick={showReport}
          aria-expanded={preview !== null}
          className="mild"
        >
          {t(preview === null ? "reportShow" : "reportHide")}
        </button>
        <button type="button" onClick={copyReport} className="mild">
          {t("reportCopy")}
        </button>
        <button type="button" onClick={report} className="mild">
          {t("reportGo")}
        </button>
        <button
          type="button"
          onClick={() => void openUrl(`${REPO}/issues`).catch(noop)}
          className="mild"
        >
          {t("aboutIssue")}
        </button>
      </div>
      {reportProblem && (
        <p role="alert" className="alarm">
          {reportProblem}
        </p>
      )}
      {copied && <p className="saved">{t("reportCopied")}</p>}
      {saved && <p className="saved">{t("reportSaved", { path: saved })}</p>}
      {preview !== null && (
        <section aria-label={t("reportShow")}>
          <pre className="report-preview">{preview}</pre>
        </section>
      )}

      <div className="links">
        <External href={build?.repository ?? REPO}>{t("aboutRepo")}</External>
        <External href={ALTERNATIVETO}>AlternativeTo</External>
        <External href={`${REPO}/blob/main/PRIVACY.md`}>{t("aboutPrivacyLink")}</External>
        <button
          type="button"
          aria-expanded={shown?.which === "notices"}
          onClick={() => toggle("notices")}
        >
          {t("aboutNotices")}
        </button>
        <button
          type="button"
          aria-expanded={shown?.which === "licences"}
          onClick={() => toggle("licences")}
        >
          {t("aboutLicences")}
        </button>
      </div>
      {refused && (
        <p role="alert" className="alarm">
          {t(refused === "licences" ? "licencesRefused" : "noticesRefused")}
        </p>
      )}
      {shown && (
        <Notices
          text={shown.text}
          label={t(shown.which === "licences" ? "aboutLicences" : "aboutNotices")}
        />
      )}
    </>
  );
}

function noop() {}
