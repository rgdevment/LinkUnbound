import { invoke } from "@tauri-apps/api/core";
import { openUrl } from "@tauri-apps/plugin-opener";
import { useId, useState } from "react";
import { type Key, useSpoken, useWords } from "../i18n";
import { saidPlainly } from "../refusal";
import { REPO } from "./About";
import ConfirmDialog from "./ConfirmDialog";
import { useTell } from "./Live";
import {
  Button,
  Card,
  Line,
  PageHead,
  Problem,
  type Refusal,
  Section,
  Strong,
  Success,
  Text,
} from "./parts";
import { useToast } from "./Toasts";

type Pending = "reset" | "unregister";

const ASKS: Record<
  Pending,
  { title: Key; body: Key; go: Key; command: string; args: Record<string, unknown> }
> = {
  reset: {
    title: "resetTitle",
    body: "resetBody",
    go: "resetGo",
    command: "maintenance_reset",
    args: {},
  },
  unregister: {
    title: "unregisterTitle",
    body: "unregisterBody",
    go: "unregisterGo",
    command: "system_set_registered",
    args: { enabled: false },
  },
};

export default function Maintenance() {
  const t = useWords();
  const language = useSpoken();
  const toast = useToast();
  const [asking, setAsking] = useState<Pending | null>(null);
  const [doing, setDoing] = useState<Pending | null>(null);
  const [refused, setRefused] = useState<{ at: Pending; said: string } | null>(null);
  const refusalId = useId();
  const refusalAt = (at: Pending): Refusal | undefined =>
    refused?.at === at ? { id: refusalId, said: refused.said } : undefined;

  const confirm = (what: Pending) => {
    const { command, args, title } = ASKS[what];
    setAsking(null);
    setDoing(what);
    setRefused(null);
    invoke(command, args)
      .then(() => toast({ title: t("doneWith", { result: midSentence(t(title)) }) }))
      .catch((e: unknown) => setRefused({ at: what, said: saidPlainly(language, e) }))
      .finally(() => setDoing(null));
  };

  return (
    <>
      <PageHead title={t("navCare")} />
      <Report />

      <Section title={t("careScratch")}>
        <Card>
          <Line title={t("resetTitle")} note={t("resetNote")} refusal={refusalAt("reset")}>
            <Button
              kind="danger"
              small
              aria-disabled={doing !== null}
              aria-describedby={refusalAt("reset")?.id}
              onClick={() => setAsking("reset")}
            >
              {t("resetGo")}
            </Button>
          </Line>
          <Line
            title={t("unregisterTitle")}
            note={t("unregisterNote")}
            refusal={refusalAt("unregister")}
          >
            <Button
              small
              aria-disabled={doing !== null}
              aria-describedby={refusalAt("unregister")?.id}
              onClick={() => setAsking("unregister")}
            >
              {t("unregisterGo")}
            </Button>
          </Line>
        </Card>
      </Section>

      {asking && (
        <ConfirmDialog
          title={t(ASKS[asking].title)}
          body={t(ASKS[asking].body)}
          go={t(ASKS[asking].go)}
          onConfirm={() => confirm(asking)}
          onCancel={() => setAsking(null)}
        />
      )}
    </>
  );
}

function Report() {
  const t = useWords();
  const language = useSpoken();
  const toast = useToast();
  const tell = useTell();
  const inside = useId();
  const [preview, setPreview] = useState<string | null>(null);
  const [saved, setSaved] = useState<string | null>(null);
  const [refused, setRefused] = useState<{ at: "report" | "save"; said: string } | null>(null);
  const refusalId = useId();
  const refusal: Refusal | undefined =
    refused?.at === "report" ? { id: refusalId, said: refused.said } : undefined;

  const failed = (at: "report" | "save") => (e: unknown) =>
    setRefused({ at, said: saidPlainly(language, e) });

  const show = () => {
    if (preview !== null) return setPreview(null);
    setRefused(null);
    invoke<string>("report_text").then(setPreview).catch(failed("report"));
  };

  const copy = () => {
    setRefused(null);
    invoke("report_copy")
      .then(() => toast({ title: t("reportCopied"), note: t("reportCopiedNote") }))
      .catch(failed("report"));
  };

  const save = () => {
    setRefused(null);
    setSaved(null);
    invoke<string>("report_save")
      .then((path) => {
        setSaved(path);
        tell(t("reportSaved", { path }));
      })
      .catch(failed("save"));
  };

  return (
    <Section title={t("troubleSection")}>
      <Card>
        <Line title={t("reportTitle")} note={t("reportNote")} refusal={refusal}>
          <Button
            small
            aria-expanded={preview !== null}
            aria-controls={preview === null ? undefined : inside}
            onClick={show}
          >
            {t(preview === null ? "reportShow" : "reportHide")}
          </Button>
          <Button kind="primary" small onClick={copy}>
            {t("reportCopy")}
          </Button>
        </Line>
        {preview !== null && (
          <section
            id={inside}
            aria-label={t("reportTitle")}
            className="border-t border-hair px-3.5 py-3"
          >
            <Text kind="note" className="leading-relaxed">
              {t("reportWhat")} <Strong>{t("reportStays")}</Strong> {t("reportPick")}
            </Text>
            {/* Focusable, so the keyboard can scroll it in every webview. */}
            <Text
              as="pre"
              kind="data"
              tabIndex={0}
              data-ring="inside"
              className="-mx-2 mt-2 max-h-80 overflow-auto px-2 py-1 wrap-anywhere whitespace-pre-wrap select-text"
            >
              {preview}
            </Text>
            <Button kind="ghost" small className="mt-1 -ml-[9px]" onClick={save}>
              {t("reportGo")}
            </Button>
            {refused?.at === "save" && <Problem role="alert">{refused.said}</Problem>}
          </section>
        )}
        <Line title={t("aboutIssue")} note={t("issueNote")}>
          <Button small onClick={() => void openUrl(`${REPO}/issues`).catch(noop)}>
            {t("issueGo")}
          </Button>
        </Line>
      </Card>
      {saved && <Success>{t("reportSaved", { path: saved })}</Success>}
    </Section>
  );
}

const midSentence = (said: string) => said.charAt(0).toLowerCase() + said.slice(1);

function noop() {}
