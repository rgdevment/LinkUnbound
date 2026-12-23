import { invoke } from "@tauri-apps/api/core";
import { useState } from "react";
import { type Key, useSpoken, useWords } from "../i18n";
import { saidPlainly } from "../refusal";
import ConfirmDialog from "./ConfirmDialog";
import { Button, Card, Line, PageHead, Problem, Section, Success } from "./parts";

type Pending = "reset" | "unregister" | null;

const ASKS: Record<string, { title: Key; body: Key; go: Key }> = {
  reset: { title: "resetTitle", body: "resetBody", go: "resetGo" },
  unregister: { title: "unregisterTitle", body: "unregisterBody", go: "unregisterGo" },
};

export default function Maintenance() {
  const t = useWords();
  const language = useSpoken();
  const [asking, setAsking] = useState<Pending>(null);
  const [done, setDone] = useState<string | null>(null);
  const [problem, setProblem] = useState<string | null>(null);

  const confirm = () => {
    if (!asking) return;
    const command = asking === "reset" ? "maintenance_reset" : "system_set_registered";
    const params = asking === "unregister" ? { enabled: false } : {};
    void invoke(command, params)
      .then(() => {
        setDone(t(ASKS[asking].title));
        setProblem(null);
      })
      .catch((e: unknown) => setProblem(saidPlainly(language, e)))
      .finally(() => setAsking(null));
  };

  return (
    <>
      <PageHead title={t("navCare")} />
      {problem && <Problem>{problem}</Problem>}
      {done && <Success>{t("doneWith", { result: done.toLowerCase() })}</Success>}

      {asking && (
        <ConfirmDialog
          title={t(ASKS[asking].title)}
          body={t(ASKS[asking].body)}
          go={t(ASKS[asking].go)}
          onConfirm={confirm}
          onCancel={() => setAsking(null)}
        />
      )}

      <Section title={t("careScratch")}>
        <Card>
          <Line title={t("resetTitle")} note={t("resetNote")}>
            <Button kind="danger" small onClick={() => setAsking("reset")}>
              {t("resetGo")}
            </Button>
          </Line>
          <Line title={t("unregisterTitle")} note={t("unregisterNote")}>
            <Button kind="danger" small onClick={() => setAsking("unregister")}>
              {t("unregisterGo")}
            </Button>
          </Line>
        </Card>
      </Section>
    </>
  );
}
