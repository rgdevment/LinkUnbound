import { type KeyboardEvent, type ReactNode, useEffect, useId, useRef, useState } from "react";
import { useWords } from "../../i18n";
import DestinationFace from "../DestinationFace";
import { Menu, Opener, Option, Text } from "../parts";
import Glyph from "./Glyph";
import { type Destination, named } from "./types";

/// A select can carry no icon, and the icon is how people tell their browsers apart.
export default function DestinationPicker({
  label,
  choices,
  value,
  face,
  onChange,
  needsPrivate = false,
  inline = false,
  toTheLeft = inline,
  open: asked,
  onOpenChange,
}: Readonly<{
  label: string;
  choices: Destination[];
  value: string;
  face: ReactNode;
  onChange: (key: string) => void;
  needsPrivate?: boolean;
  inline?: boolean;
  /// Its menu grows away from the right edge, for one that sits there.
  toTheLeft?: boolean;
  open?: boolean;
  onOpenChange?: (open: boolean) => void;
}>) {
  const t = useWords();
  const id = useId();
  const [selfOpen, setSelfOpen] = useState(false);
  const open = asked ?? selfOpen;
  const setOpen = onOpenChange ?? setSelfOpen;
  const usable = (c: Destination) => !needsPrivate || c.opensPrivately;
  const chosen = choices.findIndex((c) => named(c.browserId, c.profileId) === value);
  const [hovered, setHovered] = useState<number | null>(null);
  const active = hovered ?? (chosen >= 0 ? chosen : Math.max(0, choices.findIndex(usable)));
  const button = useRef<HTMLButtonElement>(null);
  const list = useRef<HTMLDivElement>(null);
  const box = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (open) list.current?.focus();
    else setHovered(null);
  }, [open]);

  useEffect(() => {
    if (!open) return;
    const away = (e: MouseEvent) => {
      if (!box.current?.contains(e.target as Node)) setOpen(false);
    };
    document.addEventListener("mousedown", away);
    return () => document.removeEventListener("mousedown", away);
  }, [open, setOpen]);

  const pick = (at: number) => {
    const choice = choices[at];
    if (!choice || !usable(choice)) return;
    setOpen(false);
    button.current?.focus();
    onChange(named(choice.browserId, choice.profileId));
  };

  const step = (from: number, by: number) => {
    for (let at = from + by; at >= 0 && at < choices.length; at += by) {
      if (usable(choices[at])) return at;
    }
    return from;
  };

  const keys = (e: KeyboardEvent) => {
    const moves: Partial<Record<string, [number, number]>> = {
      ArrowDown: [active, 1],
      ArrowUp: [active, -1],
      Home: [-1, 1],
      End: [choices.length, -1],
    };
    const move = moves[e.key];
    const moved = move ? step(...move) : null;
    if (moved !== null) {
      e.preventDefault();
      setHovered(moved);
    } else if (e.key === "Enter" || e.key === " ") {
      e.preventDefault();
      pick(active);
    } else if (e.key === "Escape") {
      e.preventDefault();
      e.stopPropagation();
      setOpen(false);
      button.current?.focus();
    } else if (e.key === "Tab") {
      setOpen(false);
    }
  };

  return (
    <div ref={box} className="relative min-w-0">
      <Opener
        quiet={inline}
        ref={button}
        aria-label={label}
        aria-expanded={open}
        onClick={() => setOpen(!open)}
      >
        {face}
        <span className="ml-auto">
          <Glyph name="chev" size={12} tone="mut" />
        </span>
      </Opener>
      {open && (
        <Menu
          ref={list}
          role="listbox"
          aria-label={label}
          tabIndex={-1}
          aria-activedescendant={`${id}-${active}`}
          onKeyDown={keys}
          onClick={(e) => {
            const option = (e.target as HTMLElement).closest<HTMLElement>("[data-at]");
            if (option) pick(Number(option.dataset.at));
          }}
          className={`absolute top-full ${toTheLeft ? "right-0" : "left-0"} mt-1 max-h-[260px] min-w-[260px] overflow-y-auto`}
        >
          {choices.map((choice, at) => {
            const key = named(choice.browserId, choice.profileId);
            const off = !usable(choice);
            return (
              <Option
                key={key}
                data-at={at}
                id={`${id}-${at}`}
                lit={at === active}
                off={off}
                chosen={key === value}
                onMouseEnter={() => !off && setHovered(at)}
                className="whitespace-nowrap"
              >
                <DestinationFace {...choice} />
                {!choice.opensPrivately && (
                  <Text as="span" kind="note" className="ml-auto pl-3">
                    {t("ruleNoPrivate")}
                  </Text>
                )}
                {key === value && (
                  <span className={choice.opensPrivately ? "ml-auto pl-3" : ""}>
                    <Glyph name="check" tone="brand" />
                  </span>
                )}
              </Option>
            );
          })}
        </Menu>
      )}
    </div>
  );
}
