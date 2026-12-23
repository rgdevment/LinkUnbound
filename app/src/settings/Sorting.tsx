import {
  createContext,
  type DragEvent,
  type ReactNode,
  useContext,
  useLayoutEffect,
  useRef,
  useState,
} from "react";
import { useWords } from "../i18n";
import { bare } from "./focus";
import KeepFocus from "./KeepFocus";
import { useTell } from "./Live";
import MenuButton, { type MenuItem } from "./MenuButton";
import { SortedRow } from "./parts";

type Landing = { id: string; after: boolean };

type Order = {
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
  onOrder,
  children,
}: {
  label: string;
  rows: { id: string; name: string }[];
  onOrder: (ids: string[]) => unknown;
  children: ReactNode;
}) {
  const t = useWords();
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
    const place = (order: string[]) =>
      tell(t("movedTo", { name, at: order.indexOf(id) + 1, count: order.length }));
    place(next);
    if (next.every((one, at) => one === now()[at])) return;
    asked.current = next;
    const settled = () => {
      if (asked.current === next) asked.current = null;
    };
    Promise.resolve(onOrder(next)).then(settled, () => {
      settled();
      place(ids);
    });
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
    <Sorted value={{ ids, carried, landing, step, carry, land: setLanding, drop }}>
      <KeepFocus>
        <ul ref={list} aria-label={label} className="m-0 list-none p-0">
          {children}
        </ul>
      </KeepFocus>
    </Sorted>
  );
}

/// One row of the list. Dragging starts anywhere in it that is not a control.
export function SortRow({ id, children }: { id: string; children: ReactNode }) {
  const { carried, landing, carry, land, drop } = useOrder();
  const over = landing?.id === id ? landing : null;

  const dragOver = (event: DragEvent) => {
    if (!carried || carried === id) return;
    event.preventDefault();
    const box = event.currentTarget.getBoundingClientRect();
    const after = event.clientY > box.top + box.height / 2;
    if (over?.after !== after) land({ id, after });
  };

  return (
    <Row value={id}>
      <SortedRow
        data-row={id}
        carried={carried === id}
        lands={over ? (over.after ? "after" : "before") : undefined}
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
      >
        {children}
      </SortedRow>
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
  const t = useWords();
  const { ids, step } = useOrder();
  const at = ids.indexOf(id);
  const steps: MenuItem[] = [
    { id: UP, label: t("moveUp"), hint: "↑", disabled: at === 0 },
    { id: DOWN, label: t("moveDown"), hint: "↓", disabled: at === ids.length - 1 },
  ];
  return (
    <MenuButton
      look="grip"
      label={label}
      items={[...steps, ...more]}
      part="grip"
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
