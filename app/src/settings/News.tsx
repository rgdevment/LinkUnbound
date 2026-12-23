import { invoke } from "@tauri-apps/api/core";
import { openUrl } from "@tauri-apps/plugin-opener";
import { useCallback, useEffect, useRef, useState } from "react";
import bear from "../assets/tabear.svg";
import { useSpoken, useWords } from "../i18n";
import { useFocusBack, useTrap } from "./focus";
import { Button, Dialog, Strong, Tag, Text } from "./parts";
import { headline, toldFor } from "./told";
import { changelogPage } from "./update";

export default function News() {
  const language = useSpoken();
  const [versions, setVersions] = useState<string[]>([]);

  useEffect(() => {
    void invoke<string[]>("news")
      .then((found) => setVersions(Array.isArray(found) ? found : []))
      .catch(noop);
  }, []);

  const told = toldFor(versions, language);

  const close = useCallback(() => {
    setVersions([]);
    void invoke("news_seen").catch(noop);
  }, []);

  return told.length > 0 ? <Told told={told} newest={versions[0]} onClose={close} /> : null;
}

function Told({
  told,
  newest,
  onClose,
}: {
  told: ReturnType<typeof toldFor>;
  newest: string;
  onClose: () => void;
}) {
  const t = useWords();
  const language = useSpoken();
  const ok = useRef<HTMLButtonElement>(null);
  const box = useRef<HTMLDivElement>(null);
  const title = headline(newest, language) ?? t("newsTitle");

  useFocusBack();
  useTrap(box, onClose);
  useEffect(() => ok.current?.focus(), []);

  return (
    <Dialog ref={box} label={title}>
      <div className="mb-3 flex flex-col items-center gap-2">
        <img src={bear} alt="" className="bear h-[64px]" />
        <Text as="span" kind="note" className="flex items-center gap-2">
          {t("newsOver")}
          <Tag>{newest}</Tag>
        </Text>
      </div>
      <Text as="h2" kind="headline" className="mb-3 text-center">
        {title}
      </Text>
      <div className="scroller -mr-3 max-h-[46vh] pr-3">
        {told.map((one, at) => (
          <section key={one.version} aria-label={one.version}>
            {at > 0 && (
              <Text as="h3" kind="data" className="mt-4 mb-1">
                {one.version}
              </Text>
            )}
            <ul className="list-disc pl-4">
              {one.told.map((said) => (
                <Text
                  as="li"
                  kind="text"
                  key={`${one.version}-${said.title}`}
                  className="border-b border-hair py-2.5 leading-relaxed last:border-b-0"
                >
                  <Strong>{said.title}</Strong>: {said.said}
                </Text>
              ))}
            </ul>
          </section>
        ))}
      </div>
      <div className="mt-4 flex items-center justify-between gap-4">
        <Button
          kind="ghost"
          small
          onClick={() => void openUrl(changelogPage(language)).catch(noop)}
        >
          {t("newsAll")}
        </Button>
        <Button kind="primary" small ref={ok} onClick={onClose}>
          {t("newsOk")}
        </Button>
      </div>
    </Dialog>
  );
}

function noop() {}
