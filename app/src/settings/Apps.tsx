import { invoke } from "@tauri-apps/api/core";
import { useCallback, useEffect, useState } from "react";
import { useSpoken, useWords } from "../i18n";
import { saidPlainly } from "../refusal";
import { Pill, Problem, Text } from "./parts";

export type AppChoice = {
  key: string;
  name: string;
  icon: string | null;
  chosen: boolean;
};

export type KindView = { kind: string; apps: AppChoice[] };

export type FileApps = {
  byKind: ReadonlyMap<string, AppChoice[]>;
  /// Of a type when choosing one of its apps was refused; of none when the list was not read.
  problem: { kind: string | null; said: string } | null;
  toggle: (kind: string, app: AppChoice) => void;
};

/// The apps the system offers per type, by extension without the dot; empty where it offers none.
export function useFileApps(): FileApps {
  const language = useSpoken();
  const [list, setList] = useState<KindView[]>([]);
  const [problem, setProblem] = useState<FileApps["problem"]>(null);

  const run = useCallback(
    (command: string, kind: string | null, params: Record<string, unknown> = {}) => {
      setProblem(null);
      void invoke<KindView[]>(command, params)
        .then((next) => setList(Array.isArray(next) ? next : []))
        .catch((e: unknown) => setProblem({ kind, said: saidPlainly(language, e) }));
    },
    [language],
  );

  useEffect(() => run("apps_list", null), [run]);

  return {
    byKind: new Map(list.filter((k) => k.apps.length > 0).map((k) => [k.kind, k.apps])),
    problem,
    toggle: (kind, app) =>
      run("apps_set_chosen", kind, { kind, key: app.key, chosen: !app.chosen }),
  };
}

export function OfferedApps({
  kind,
  apps,
  problem,
  onToggle,
}: {
  kind: string;
  apps: AppChoice[];
  problem?: string | null;
  onToggle: (app: AppChoice) => void;
}) {
  const t = useWords();
  const label = t("defaultsAlsoOffer");
  return (
    <fieldset
      aria-label={`${label} · .${kind}`}
      className="flex min-w-0 flex-wrap items-center gap-1.5"
    >
      <Text as="span" kind="note">
        {label}
      </Text>
      {apps.map((app) => (
        <Pill
          key={app.key}
          on={app.chosen}
          title={t(app.chosen ? "appsForFilesOff" : "appsForFilesOn", {
            app: app.name,
            extension: `.${kind}`,
          })}
          onClick={() => onToggle(app)}
        >
          <span aria-hidden="true" className="w-3 shrink-0 text-center">
            {app.chosen ? "✓" : "+"}
          </span>
          {app.icon ? (
            <img src={app.icon} alt="" className="h-3.5 w-3.5 shrink-0" />
          ) : (
            <span className="h-3.5 w-3.5 shrink-0" />
          )}
          <span className="truncate">{app.name}</span>
        </Pill>
      ))}
      {problem && <Problem role="alert">{problem}</Problem>}
    </fieldset>
  );
}
