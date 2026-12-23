import {
  createContext,
  type FocusEvent,
  type ReactNode,
  useCallback,
  useContext,
  useEffect,
  useRef,
  useState,
} from "react";
import { createPortal } from "react-dom";
import { platform } from "../platform";
import { focusIsLost, returnTo, type Spot, spotOf } from "./focus";
import { useTell } from "./Live";

export type Said = {
  title: string;
  note?: string;
  /// Puts back what was just done. With it the notice stays longer and offers the button.
  undo?: () => void;
};

const STAYS = 4_000;
const STAYS_TO_UNDO = 10_000;
/// What is left at least once the pointer or the focus lets go, so it does not vanish under them.
const LINGERS = 1_500;

const Toasting = createContext<(said: Said) => void>(() => {});

/// Says something at the foot of the window; a new notice takes the place of the last one.
export const useToast = () => useContext(Toasting);

/// Inside Live, which is what reads the notice out loud.
export default function Toasts({
  words,
  children,
}: {
  words: { undo: string; undone: string };
  children: ReactNode;
}) {
  const tell = useTell();
  const [shown, setShown] = useState<{ said: Said; turn: number } | null>(null);
  const { undo: undoWord, undone } = words;

  const toast = useCallback(
    (said: Said) => {
      setShown((was) => ({ said, turn: (was?.turn ?? 0) + 1 }));
      const undoing = said.undo && `${undoWord}: ${platform().command.said} Z`;
      const sentences = [said.title, said.note, undoing].filter((one) => one !== undefined);
      tell(sentences.map((one) => one.replace(/\.$/, "")).join(". "));
    },
    [tell, undoWord],
  );

  const close = useCallback(() => setShown(null), []);

  const undo = useCallback(() => {
    close();
    shown?.said.undo?.();
    tell(undone);
  }, [close, shown, tell, undone]);

  return (
    <Toasting value={toast}>
      {children}
      {shown && (
        <Toast
          key={shown.turn}
          said={shown.said}
          undoWord={undoWord}
          onUndo={undo}
          onClose={close}
        />
      )}
    </Toasting>
  );
}

const NOT_TEXT = /^(button|checkbox|color|file|image|radio|range|reset|submit)$/;

/// Where Ctrl Z already means undoing what was typed.
function takesText(at: EventTarget | null): boolean {
  if (at instanceof HTMLInputElement) return !NOT_TEXT.test(at.type);
  return (
    at instanceof HTMLTextAreaElement ||
    (at instanceof HTMLElement && at.isContentEditable === true)
  );
}

function Toast({
  said,
  undoWord,
  onUndo,
  onClose,
}: {
  said: Said;
  undoWord: string;
  onUndo: () => void;
  onClose: () => void;
}) {
  const [focused, setFocused] = useState(false);
  const [pointed, setPointed] = useState(false);
  const left = useRef(said.undo ? STAYS_TO_UNDO : STAYS);
  /// Where focus was before it came in here, while it is in here.
  const came = useRef<{ from: Spot | null } | null>(null);
  const { held, said: command } = platform().command;
  const undoes = said.undo !== undefined;

  useEffect(() => {
    if (focused || pointed) return;
    const since = Date.now();
    const timer = setTimeout(onClose, left.current);
    return () => {
      clearTimeout(timer);
      left.current = Math.max(LINGERS, left.current - (Date.now() - since));
    };
  }, [focused, pointed, onClose]);

  useEffect(() => {
    if (!undoes) return;
    const pressed = (event: globalThis.KeyboardEvent) => {
      const others = (["ctrlKey", "metaKey", "altKey", "shiftKey"] as const).some(
        (key) => key !== held && event[key],
      );
      if (event.key.toLowerCase() !== "z" || !event[held] || others) return;
      if (event.repeat || takesText(event.target)) return;
      event.preventDefault();
      onUndo();
    };
    document.addEventListener("keydown", pressed);
    return () => document.removeEventListener("keydown", pressed);
  }, [undoes, held, onUndo]);

  useEffect(
    () => () => {
      if (came.current && focusIsLost()) returnTo(came.current.from);
    },
    [],
  );

  return createPortal(
    <section
      aria-label={said.title}
      onPointerEnter={() => setPointed(true)}
      onPointerLeave={() => setPointed(false)}
      onFocus={(event: FocusEvent) => {
        came.current ??= { from: spotOf(event.relatedTarget as Element | null) };
        setFocused(true);
      }}
      onBlur={(event: FocusEvent) => {
        // Switching to another window blurs it too, but the focus is still here on the way back.
        if (document.activeElement !== event.target) came.current = null;
        setFocused(false);
      }}
      className="fixed bottom-4 left-1/2 z-40 flex w-max max-w-[min(390px,calc(100%-32px))] -translate-x-1/2 items-center gap-3 rounded-card bg-ink py-2.5 pr-2.5 pl-3.5 text-panel shadow-lg"
    >
      <div className="min-w-0 flex-1">
        <p className="text-md font-medium">{said.title}</p>
        {said.note && <p className="mt-px text-sm">{said.note}</p>}
      </div>
      {said.undo && (
        <button
          type="button"
          data-ring="text"
          aria-keyshortcuts={held === "metaKey" ? "Meta+Z" : "Control+Z"}
          onClick={onUndo}
          className="flex shrink-0 cursor-pointer items-center gap-1.5 rounded-btn border border-current px-2.5 py-1 text-sm font-semibold whitespace-nowrap"
        >
          {undoWord}
          <span aria-hidden="true" className="text-xs font-normal">
            {command} Z
          </span>
        </button>
      )}
    </section>,
    document.body,
  );
}
