import { invoke } from "@tauri-apps/api/core";
import { useCallback, useEffect, useState } from "react";
import { useSpoken, useWords } from "../i18n";
import { saidPlainly } from "../refusal";
import { Card, Section } from "./parts";

export type AppChoice = {
  key: string;
  name: string;
  icon: string | null;
  chosen: boolean;
};

export type KindView = { kind: string; apps: AppChoice[] };

/// For each type of document LinkUnbound is sent, the apps Windows offers for it, each one a
/// button that puts it in the picker for that type alone. None is there until it is chosen.
export default function Apps() {
  const t = useWords();
  const language = useSpoken();
  const [list, setList] = useState<KindView[] | null>(null);
  const [problem, setProblem] = useState<string | null>(null);

  const run = useCallback(
    (command: string, params: Record<string, unknown> = {}) => {
      void invoke<KindView[]>(command, params)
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
        <p className="px-3.5 pt-3 pb-2.5 text-sm text-muted">{t("appsForFilesNote")}</p>
        {list?.map(({ kind, apps }) => (
          <fieldset
            key={kind}
            aria-label={`.${kind}`}
            className="flex min-w-0 items-start gap-3 border-black/[0.08] px-3.5 py-3 not-first:border-t dark:border-white/[0.08]"
          >
            <span className="w-12 shrink-0 pt-1 font-mono text-sm text-ink-2">.{kind}</span>
            <div className="flex min-w-0 flex-1 flex-wrap gap-1.5">
              {apps.map((app) => (
                <button
                  key={app.key}
                  type="button"
                  aria-pressed={app.chosen}
                  title={t(app.chosen ? "appsForFilesOff" : "appsForFilesOn", {
                    app: app.name,
                    extension: `.${kind}`,
                  })}
                  onClick={() =>
                    run("apps_set_chosen", { kind, key: app.key, chosen: !app.chosen })
                  }
                  className={`flex max-w-full items-center gap-1.5 rounded-md border px-2 py-1 text-sm transition ${
                    app.chosen
                      ? "border-accent bg-accent/10 text-accent dark:bg-accent/15"
                      : "border-black/[0.12] text-ink-2 hover:bg-black/[0.04] dark:border-white/[0.24] dark:hover:bg-white/[0.06]"
                  }`}
                >
                  {app.icon ? (
                    <img src={app.icon} alt="" className="h-3.5 w-3.5 shrink-0" />
                  ) : (
                    <span className="h-3.5 w-3.5 shrink-0" />
                  )}
                  <span className="truncate">{app.name}</span>
                </button>
              ))}
            </div>
          </fieldset>
        ))}
      </Card>
    </Section>
  );
}
