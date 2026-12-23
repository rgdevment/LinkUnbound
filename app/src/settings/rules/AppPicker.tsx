import { invoke } from "@tauri-apps/api/core";
import {
  type KeyboardEvent,
  type RefObject,
  useCallback,
  useEffect,
  useId,
  useRef,
  useState,
} from "react";
import { useWords } from "../../i18n";
import { BareInput, Framed, IconButton, Menu, Option, Text } from "../parts";
import Glyph, { AppIcon } from "./Glyph";
import { marked } from "./RuleRow";

export type SeenApp = {
  name: string;
  links: number;
  last_seen: number | null;
  icon: string | null;
  rule_id: string | null;
};

type Words = ReturnType<typeof useWords>;
type Choice = { app: SeenApp } | { use: string };

const DAY = 86_400_000;

function seenApps(): Promise<SeenApp[]> {
  return invoke<SeenApp[]>("apps_seen").catch(() => []);
}

/// By the calendar, not by hours elapsed: a link at 23:50 was yesterday ten minutes later.
export function seenSince(t: Words, seconds: number, now: Date): string {
  const midnight = (d: Date) => new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime();
  const days = Math.round((midnight(now) - midnight(new Date(seconds * 1000))) / DAY);
  if (days <= 0) return t("appSeenToday");
  if (days === 1) return t("appSeenYesterday");
  if (days < 14) return t("appSeenDays", { count: days });
  return t("appSeenWeeks", { count: Math.floor(days / 7) });
}

function about(t: Words, app: SeenApp, held: boolean, now: Date): string {
  if (held) return t("appHasRule");
  if (app.last_seen === null) return t("appNamedInRule");
  const links = t("appLinks", { count: app.links });
  return `${links} · ${seenSince(t, app.last_seen, now)}`;
}

const sameName = (a: string, b: string) =>
  a.trim().toLocaleLowerCase() === b.trim().toLocaleLowerCase();

export default function AppPicker({
  label,
  value,
  onChange,
  editingId,
  startOpen,
  inputRef,
}: Readonly<{
  label: string;
  value: string;
  onChange: (name: string) => void;
  editingId?: string;
  startOpen: boolean;
  inputRef: RefObject<HTMLInputElement | null>;
}>) {
  const t = useWords();
  const id = useId();
  const [apps, setApps] = useState<SeenApp[] | null>(null);
  const [open, setOpen] = useState(startOpen);
  const [typed, setTyped] = useState(false);
  const [lit, setLit] = useState<number | null>(null);
  const box = useRef<HTMLDivElement>(null);

  const asked = useRef(0);
  // Asked on mount and on every opening, and only the latest answer counts.
  const refresh = useCallback(() => {
    const mine = ++asked.current;
    void seenApps().then((all) => {
      if (mine === asked.current) setApps(all);
    });
  }, []);

  useEffect(refresh, [refresh]);

  const close = () => {
    setOpen(false);
    setTyped(false);
    setLit(null);
  };

  useEffect(() => {
    if (!open) return;
    const away = (e: MouseEvent) => {
      if (!box.current?.contains(e.target as Node)) {
        setOpen(false);
        setTyped(false);
        setLit(null);
      }
    };
    document.addEventListener("mousedown", away);
    return () => document.removeEventListener("mousedown", away);
  }, [open]);

  const show = () => {
    setOpen(true);
    refresh();
  };

  const all = apps ?? [];
  const query = typed ? value.trim() : "";
  const hits = all.filter((a) => a.name.toLocaleLowerCase().includes(query.toLocaleLowerCase()));
  const choices: Choice[] = hits.map((app) => ({ app }));
  if (query && !all.some((a) => sameName(a.name, query))) choices.push({ use: query });
  const held = (app: SeenApp) => app.rule_id !== null && app.rule_id !== editingId;
  const usable = (c: Choice) => !("app" in c) || !held(c.app);
  const chosen = choices.findIndex((c) => "app" in c && sameName(c.app.name, value));
  const preferred = !typed && chosen >= 0 && usable(choices[chosen]) ? chosen : -1;
  const active = lit ?? (preferred >= 0 ? preferred : choices.findIndex(usable));
  const face = all.find((a) => sameName(a.name, value));
  const now = new Date();

  const pick = (at: number) => {
    const choice = choices[at];
    if (choice && usable(choice)) onChange("app" in choice ? choice.app.name : choice.use);
    close();
  };

  const step = (by: number) => {
    for (let at = active + by; at >= 0 && at < choices.length; at += by) {
      if (usable(choices[at])) return at;
    }
    return active;
  };

  const keys = (e: KeyboardEvent) => {
    const by = { ArrowDown: 1, ArrowUp: -1 }[e.key];
    if (!open) {
      if (by) {
        e.preventDefault();
        show();
      }
      return;
    }
    if (by) {
      e.preventDefault();
      setLit(step(by));
    } else if (e.key === "Enter") {
      e.preventDefault();
      pick(active);
    } else if (e.key === "Escape") {
      e.preventDefault();
      e.stopPropagation();
      close();
    } else if (e.key === "Tab") {
      close();
    }
  };

  const useAt = choices.findIndex((c) => "use" in c);

  return (
    <div ref={box} className="relative min-w-0">
      <Framed>
        {face && <AppIcon src={face.icon} />}
        <BareInput
          ref={inputRef}
          role="combobox"
          aria-label={label}
          aria-expanded={open}
          aria-controls={`${id}-list`}
          aria-autocomplete="list"
          aria-activedescendant={open && active >= 0 ? `${id}-${active}` : undefined}
          placeholder={label}
          value={value}
          onChange={(e) => {
            onChange(e.target.value);
            setTyped(true);
            setLit(null);
            if (!open) show();
          }}
          onClick={() => !open && show()}
          onKeyDown={keys}
        />
        <IconButton
          tabIndex={-1}
          aria-hidden="true"
          onClick={() => {
            if (open) close();
            else show();
            inputRef.current?.focus();
          }}
          className="-my-1"
        >
          <Glyph name="chev" size={12} />
        </IconButton>
      </Framed>
      {open && apps !== null && (
        <Menu
          id={`${id}-list`}
          role="listbox"
          aria-label={label}
          tabIndex={-1}
          onKeyDown={keys}
          onMouseDown={(e) => e.preventDefault()}
          onClick={(e) => {
            const option = (e.target as HTMLElement).closest<HTMLElement>("[data-at]");
            if (option) pick(Number(option.dataset.at));
          }}
          className="absolute top-full right-0 left-0 mt-1 max-h-[300px] overflow-y-auto"
        >
          {all.length === 0 ? (
            <div className="flex gap-2.5 px-2 pt-2.5 pb-2">
              <Glyph name="window" size={16} tone="mut" />
              <div>
                <Text kind="title">{t("appsNoneTitle")}</Text>
                <Text kind="note" className="mt-0.5 max-w-[56ch]">
                  {t("appsNoneBody")}
                </Text>
              </div>
            </div>
          ) : (
            <Text kind="note" className="px-2 pt-1.5 pb-0.5">
              {t("appsSeenTitle")}
            </Text>
          )}
          {all.length > 0 && hits.length === 0 && (
            <Text kind="note" className="px-2 pt-1 pb-1.5">
              {t("appsNoMatch")}
            </Text>
          )}
          {hits.map((app, at) => {
            const off = held(app);
            return (
              <Option
                key={app.name}
                data-at={at}
                id={`${id}-${at}`}
                lit={at === active}
                off={off}
                chosen={at === chosen}
                onMouseEnter={() => !off && setLit(at)}
                className="whitespace-nowrap"
              >
                <AppIcon src={app.icon} />
                <span className="min-w-0 truncate">{marked(app.name, query)}</span>
                <Text as="span" kind="note" className="ml-auto pl-3 tabular-nums">
                  {about(t, app, off, now)}
                </Text>
                {at === chosen && <Glyph name="check" tone="brand" />}
              </Option>
            );
          })}
          {useAt >= 0 && (
            <>
              <div className="mx-0.5 my-1 border-t border-hair" />
              <Option
                data-at={useAt}
                id={`${id}-${useAt}`}
                lit={useAt === active}
                onMouseEnter={() => setLit(useAt)}
              >
                <Glyph name="pencil" size={13} tone="mut" />
                <span className="flex min-w-0 flex-col gap-px">
                  <span>{t("appUse", { app: query })}</span>
                  <Text as="span" kind="note">
                    {t("appUseNote", { app: query })}
                  </Text>
                </span>
              </Option>
            </>
          )}
        </Menu>
      )}
    </div>
  );
}
