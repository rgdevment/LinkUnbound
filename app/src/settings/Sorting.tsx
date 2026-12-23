import {
  createContext,
  type DragEvent,
  type ReactNode,
  useContext,
  useLayoutEffect,
  useRef,
  useState,
} from "react";
import { bare } from "./focus";
import KeepFocus from "./KeepFocus";
import { useTell } from "./Live";
import MenuButton, { type MenuItem } from "./MenuButton";

export type SortWords = {
  up: string;
  down: string;
  /// «Google Chrome, posición 2 de 5».
  moved: (values: { name: string; at: number; count: number }) => string;
};

type Landing = { id: string; after: boolean };

type Order = {
  words: SortWords;
  ids: string[];
  carried: string | null;
  landing: Landing | null;
  step: (id: string, by: number) => void;
  carry: (id: string | null) => void;
  land: (landing: Landing | null) => void;
  drop: () => void;
};

const Sorted = createContext<Order | null>(null);
const Row = createContext<string>("");

function useOrder(): Order {
  const order = useContext(Sorted);
  if (!order) throw new Error("a sorted row outside Sorting");
  return order;
}

/// A list the person puts in order, by its rows' handles or by dragging them. It asks for the new
/// order through `onOrder` and draws whatever its rows come in; a promise tells it how that went,
/// so an arrow pressed again before the answer starts from the order already asked for.
export default function Sorting({
  label,
  rows,
  words,
  onOrder,
  children,
}: {
  label: string;
  rows: { id: string; name: string }[];
  words: SortWords;
  onOrder: (ids: string[]) => unknown;
  children: ReactNode;
}) {
  const tell = useTell();
  const [carried, setCarried] = useState<string | null>(null);
  const [landing, setLanding] = useState<Landing | null>(null);
  const asked = useRef<string[] | null>(null);
  const list = useRef<HTMLUListElement>(null);
  const ids = rows.map((row) => row.id);
  const drawn = ids.join("\n");

  // A row moved past the edge of the page takes the page with it.
  useLayoutEffect(() => {
    const at = document.activeElement;
    if (drawn && list.current?.contains(at)) at?.scrollIntoView?.({ block: "nearest" });
  }, [drawn]);

  const now = () => asked.current ?? ids;

  const ask = (next: string[], id: string) => {
    const name = rows.find((row) => row.id === id)?.name ?? "";
    tell(words.moved({ name, at: next.indexOf(id) + 1, count: next.length }));
    if (next.every((one, at) => one === now()[at])) return;
    asked.current = next;
    const settled = () => {
      if (asked.current === next) asked.current = null;
    };
    Promise.resolve(onOrder(next)).then(settled, settled);
  };

  const step = (id: string, by: number) => {
    const next = now().filter((one) => one !== id);
    const to = Math.max(0, Math.min(next.length, now().indexOf(id) + by));
    next.splice(to, 0, id);
    ask(next, id);
  };

  const carry = (id: string | null) => {
    setCarried(id);
    setLanding(null);
  };

  const drop = () => {
    if (carried && landing) {
      const next = now().filter((one) => one !== carried);
      next.splice(next.indexOf(landing.id) + (landing.after ? 1 : 0), 0, carried);
      ask(next, carried);
    }
    carry(null);
  };

  return (
    <Sorted value={{ words, ids, carried, landing, step, carry, land: setLanding, drop }}>
      <KeepFocus>
        <ul ref={list} aria-label={label} className="m-0 list-none p-0">
          {children}
        </ul>
      </KeepFocus>
    </Sorted>
  );
}

const LANDS_BEFORE = "shadow-[inset_0_2px_0_var(--brand)]";
const LANDS_AFTER = "shadow-[inset_0_-2px_0_var(--brand)]";

/// One row of the list. Dragging starts anywhere in it that is not a control.
export function SortRow({
  id,
  className = "",
  children,
}: {
  id: string;
  className?: string;
  children: ReactNode;
}) {
  const { carried, landing, carry, land, drop } = useOrder();
  const over = landing?.id === id ? landing : null;
  const mark = over?.after ? LANDS_AFTER : LANDS_BEFORE;

  const dragOver = (event: DragEvent) => {
    if (!carried || carried === id) return;
    event.preventDefault();
    const box = event.currentTarget.getBoundingClientRect();
    const after = event.clientY > box.top + box.height / 2;
    if (over?.after !== after) land({ id, after });
  };

  return (
    <Row value={id}>
      <li
        data-row={id}
        draggable
        onDragStart={(event) => {
          event.dataTransfer?.setData("text/plain", id);
          if (event.dataTransfer) event.dataTransfer.effectAllowed = "move";
          carry(id);
        }}
        onDragEnd={() => carry(null)}
        onDragOver={dragOver}
        onDrop={(event) => {
          event.preventDefault();
          drop();
        }}
        className={`flex min-h-[52px] cursor-grab items-center gap-3 border-hair px-3.5 py-[11px] transition-[opacity,box-shadow] duration-150 not-first:border-t active:cursor-grabbing ${
          carried === id ? "opacity-40" : ""
        } ${over ? mark : ""} ${className}`}
      >
        {children}
      </li>
    </Row>
  );
}

const UP = "sort-up";
const DOWN = "sort-down";

/// The handle of a row: the up and down arrows move it, and Enter or a click opens a menu with
/// the same two and whatever else that row can do.
export function Grip({
  label,
  more = [],
  onMore,
}: {
  label: string;
  more?: MenuItem[];
  onMore?: (id: string) => void;
}) {
  const id = useContext(Row);
  const { words, ids, step } = useOrder();
  const at = ids.indexOf(id);
  const steps: MenuItem[] = [
    { id: UP, label: words.up, hint: "↑", disabled: at === 0 },
    { id: DOWN, label: words.down, hint: "↓", disabled: at === ids.length - 1 },
  ];
  return (
    <MenuButton
      look="icon"
      label={label}
      items={[...steps, ...more]}
      data-part="grip"
      className="-ml-1.5 cursor-grab"
      onKeyDown={(event) => {
        if (!bare(event) || (event.key !== "ArrowUp" && event.key !== "ArrowDown")) return;
        event.preventDefault();
        step(id, event.key === "ArrowUp" ? -1 : 1);
      }}
      onPick={(picked) => {
        if (picked === UP) step(id, -1);
        else if (picked === DOWN) step(id, 1);
        else onMore?.(picked);
      }}
    >
      <svg viewBox="0 0 24 24" width={16} height={16} aria-hidden="true" className="fill-current">
        <path d="M9 4.5a1.5 1.5 0 1 1 0 3 1.5 1.5 0 0 1 0-3zM15 4.5a1.5 1.5 0 1 1 0 3 1.5 1.5 0 0 1 0-3zM9 10.5a1.5 1.5 0 1 1 0 3 1.5 1.5 0 0 1 0-3zM15 10.5a1.5 1.5 0 1 1 0 3 1.5 1.5 0 0 1 0-3zM9 16.5a1.5 1.5 0 1 1 0 3 1.5 1.5 0 0 1 0-3zM15 16.5a1.5 1.5 0 1 1 0 3 1.5 1.5 0 0 1 0-3z" />
      </svg>
    </MenuButton>
  );
}
