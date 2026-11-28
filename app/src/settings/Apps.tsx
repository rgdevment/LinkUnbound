import { invoke } from "@tauri-apps/api/core";
import { useCallback, useEffect, useState } from "react";
import { useSpoken, useWords } from "../i18n";
import { saidPlainly } from "../refusal";
import { Card, Section, Switch } from "./parts";

export type AppView = {
  key: string;
  name: string;
  icon: string | null;
  kinds: string[];
  hidden: boolean;
};

/// The apps Windows offers for the documents LinkUnbound is sent, each with a switch: on, it is
/// listed under the browsers when such a file is opened. Nothing to show where there are none.
export default function Apps() {
  const t = useWords();
  const language = useSpoken();
  const [list, setList] = useState<AppView[] | null>(null);
  const [problem, setProblem] = useState<string | null>(null);

  const run = useCallback(
    (command: string, params: Record<string, unknown> = {}) => {
      void invoke<AppView[]>(command, params)
        .then((next) => {
          setList(next ?? []);
          setProblem(null);
        })
        .catch((e: unknown) => setProblem(saidPlainly(language, e)));
    },
    [language],
  );

  useEffect(() => run("apps_list"), [run]);

  if (!list?.length && !problem) return null;

  return (
    <Section title={t("appsForFiles")}>
      {problem && (
        <p className="rounded-md bg-danger/10 px-3 py-2 text-sm text-danger">{problem}</p>
      )}
      <Card>
        <p className="px-3.5 pt-3 text-sm text-muted">{t("appsForFilesNote")}</p>
        {list?.map((app) => (
          <div
            key={app.key}
            className="flex items-center gap-3 border-black/[0.08] px-3.5 py-3 not-first:border-t dark:border-white/[0.08]"
          >
            {app.icon ? (
              <img src={app.icon} alt="" className="h-[18px] w-[18px] shrink-0" />
            ) : (
              <span className="h-[18px] w-[18px] shrink-0" />
            )}
            <div className="min-w-0 flex-1">
              <p className={`truncate text-md ${app.hidden ? "opacity-55" : ""}`}>{app.name}</p>
              <p className="mt-px truncate text-sm text-muted">
                {app.kinds.map((kind) => `.${kind}`).join(" · ")}
              </p>
            </div>
            <Switch
              on={!app.hidden}
              label={t("browserShow", app.name)}
              onChange={(next) => run("apps_set_hidden", { key: app.key, hidden: !next })}
            />
          </div>
        ))}
      </Card>
    </Section>
  );
}
