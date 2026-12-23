import { useEffect, useId, useRef, useState } from "react";
import { useWords } from "../../i18n";
import ConfirmDialog from "../ConfirmDialog";
import { buttonsIn } from "../focus";
import KeepFocus from "../KeepFocus";
import { Card, Input, PageHead, Problem, Switch, Text } from "../parts";
import { useToast } from "../Toasts";
import Advanced from "./Advanced";
import { KeyBox, type Save, useKey } from "./keys";
import Profiles from "./Profiles";
import { type BrowserView, editOf, type Run } from "./types";

function PickerName({ browser, save }: { browser: BrowserView; save: Save }) {
  const t = useWords();
  const id = useId();
  const [name, setName] = useState(browser.short);
  /// The name last sent, so leaving the box after Enter does not send it twice.
  const sent = useRef<string | null>(null);
  useEffect(() => {
    setName(browser.short);
    sent.current = null;
  }, [browser.short]);
  const commit = () => {
    const typed = name.trim();
    if (!typed || typed === browser.short) {
      setName(browser.short);
      return;
    }
    if (typed === sent.current) return;
    sent.current = typed;
    save({ name: typed });
  };
  return (
    <div className="flex flex-wrap items-center gap-x-3 gap-y-2 border-hair px-3.5 py-3 not-first:border-t">
      <label htmlFor={id} className="min-w-48 flex-1">
        <Text as="span" kind="title" className="block">
          {t("browserPickerName")}
        </Text>
        <Text as="span" kind="note" className="mt-px block">
          {t("browserPickerNameNote")}
        </Text>
      </label>
      <Input
        id={id}
        value={name}
        onChange={(e) => setName(e.target.value)}
        onBlur={commit}
        onKeyDown={(e) => {
          if (e.key === "Enter") {
            e.preventDefault();
            sent.current = null;
            commit();
          } else if (e.key === "Escape") {
            setName(browser.short);
          }
        }}
        className="w-52"
      />
    </div>
  );
}

function BrowserKey({
  browser,
  others,
  save,
}: {
  browser: BrowserView;
  others: BrowserView[];
  save: Save;
}) {
  const t = useWords();
  const { key, problem, change } = useKey(browser, "", others, save);
  return (
    <div className="flex items-center gap-3 border-t border-hair px-3.5 py-3">
      <div className="min-w-0 flex-1">
        <Text kind="title">{t("fieldKey")}</Text>
        <Text
          kind={problem ? "problem" : "note"}
          className="mt-px"
          role={problem ? "alert" : undefined}
        >
          {problem ?? t("fieldKeyHint")}
        </Text>
      </div>
      <KeyBox
        value={key}
        shown={browser.shown_keys[""]}
        label={t("fieldKey")}
        problem={problem}
        disabled={browser.hidden}
        onChange={change}
      />
    </div>
  );
}

/// The screen of one browser, in place of the list.
export default function Detail({
  browser,
  run,
  onBack,
  others,
  problem,
}: Readonly<{
  browser: BrowserView;
  run: Run;
  /// What the last change refused, said here since the list that would say it is not drawn.
  problem: string | null;
  onBack: () => void;
  others: BrowserView[];
}>) {
  const t = useWords();
  const toast = useToast();
  const [asking, setAsking] = useState(false);
  const screen = useRef<HTMLDivElement>(null);
  // The way back is the first button of the screen.
  useEffect(() => buttonsIn(screen.current)[0]?.focus(), []);

  const save: Save = (change) =>
    void run("browsers_update", { id: browser.id, edit: { ...editOf(browser), ...change } });

  const duplicate = async () => {
    if (await run("browsers_duplicate", { id: browser.id }))
      toast({
        title: t("browserDuplicated", { browser: browser.name }),
        note: t("browserDuplicatedNote"),
      });
  };

  return (
    // A column of its own: the page only keeps its direct children from shrinking.
    <div ref={screen} className="flex flex-col gap-4">
      <PageHead title={browser.name} back={{ label: t("browserBack"), onBack }}>
        <Text as="span" kind="note" aria-hidden="true">
          {t("browserShowShort")}
        </Text>
        <Switch
          on={!browser.hidden}
          label={t("browserShow", { browser: browser.name })}
          onChange={(next) => void run("browsers_set_hidden", { id: browser.id, hidden: !next })}
        />
      </PageHead>

      {problem && <Problem role="alert">{problem}</Problem>}

      <KeepFocus>
        <Card>
          <PickerName browser={browser} save={save} />
          {browser.profiles.length === 0 && (
            <BrowserKey browser={browser} others={others} save={save} />
          )}
        </Card>
      </KeepFocus>

      <Profiles browser={browser} others={others} save={save} run={run} />

      <KeepFocus>
        <Card>
          <Advanced
            browser={browser}
            save={save}
            onDuplicate={() => void duplicate()}
            onRemove={() => setAsking(true)}
          />
        </Card>
      </KeepFocus>

      {asking && (
        <ConfirmDialog
          title={t("browserDeleteTitle", { browser: browser.name })}
          body={t("browserDeleteBody")}
          go={t("deleteGo")}
          onConfirm={() => {
            void run("browsers_remove", { id: browser.id });
            setAsking(false);
          }}
          onCancel={() => setAsking(false)}
        />
      )}
    </div>
  );
}
