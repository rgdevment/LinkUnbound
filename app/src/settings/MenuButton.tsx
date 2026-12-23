import {
  type KeyboardEvent,
  type ReactNode,
  type RefObject,
  useEffect,
  useId,
  useLayoutEffect,
  useRef,
  useState,
} from "react";
import { createPortal } from "react-dom";
import { buttonsIn, focusFirst, steered, useFocusBack } from "./focus";
import { IconButton, Kbd, Menu, MenuRow, Opener } from "./parts";
import { placed } from "./place";
import Glyph from "./rules/Glyph";

export type MenuItem = {
  id: string;
  label: string;
  /// Drawn before the label: a browser's icon, a profile's avatar.
  face?: ReactNode;
  /// The key that does the same from outside the menu.
  hint?: string;
  disabled?: boolean;
  /// Whether it is the one in use. Leave it out where the items are actions, not a choice.
  checked?: boolean;
};

/// A button that opens a menu. `icon` holds a drawing, `grip` the handle of a row that is sorted,
/// and `value` shows what is chosen now, with an arrow after it.
export default function MenuButton({
  look,
  label,
  items,
  part,
  onPick,
  onKeyDown,
  children,
}: {
  look: "icon" | "grip" | "value";
  label: string;
  items: MenuItem[];
  /// Its `data-part`, for the focus to find the same button in the next row.
  part?: string;
  onPick: (id: string) => void;
  onKeyDown?: (event: KeyboardEvent) => void;
  children: ReactNode;
}) {
  const [open, setOpen] = useState(false);
  const button = useRef<HTMLButtonElement>(null);
  const menu = useId();
  const value = look === "value";
  const Drawn: typeof Opener = value ? Opener : IconButton;
  return (
    <>
      <Drawn
        ref={button}
        quiet={value || undefined}
        data-part={part}
        aria-label={label}
        aria-haspopup="menu"
        aria-expanded={open}
        aria-controls={open ? menu : undefined}
        onClick={(event) => {
          // WebKit does not focus a clicked button, and the menu returns to where focus was.
          event.currentTarget.focus();
          setOpen(true);
        }}
        onKeyDown={(event) => {
          // Enter held down after picking would open the menu again.
          if (event.key === "Enter" && event.repeat) event.preventDefault();
          onKeyDown?.(event);
        }}
        className={look === "grip" ? "-ml-1.5 cursor-grab" : ""}
      >
        {children}
        {value && <Glyph name="chev" size={12} tone="mut" />}
      </Drawn>
      {open && (
        <Actions
          id={menu}
          label={label}
          items={items}
          button={button}
          onClose={() => setOpen(false)}
          onPick={onPick}
        />
      )}
    </>
  );
}

/// Past this it scrolls.
const TALLEST = 300;

function Actions({
  id,
  label,
  items,
  button,
  onClose,
  onPick,
}: {
  id: string;
  label: string;
  items: MenuItem[];
  button: RefObject<HTMLButtonElement | null>;
  onClose: () => void;
  onPick: (id: string) => void;
}) {
  const box = useRef<HTMLDivElement>(null);
  const [at, setAt] = useState({ left: 0, top: 0, maxHeight: TALLEST });
  const shut = useRef(onClose);
  shut.current = onClose;

  useFocusBack();

  useLayoutEffect(() => {
    if (!box.current || !button.current) return;
    const { offsetWidth: width, offsetHeight: height } = box.current;
    const view = { width: window.innerWidth, height: window.innerHeight };
    setAt(placed(button.current.getBoundingClientRect(), { width, height }, view));
  }, [button]);

  useEffect(() => {
    const all = buttonsIn(box.current);
    const chosen = all.find((one) => one.getAttribute("aria-checked") === "true");
    focusFirst([chosen, all[0], box.current]);
    const resized = () => shut.current();
    window.addEventListener("resize", resized);
    return () => window.removeEventListener("resize", resized);
  }, []);

  // The button has focus again before anything else happens, so what a pick opens returns to it.
  const close = () => {
    button.current?.focus();
    onClose();
  };

  const keys = (event: KeyboardEvent) => {
    // What the menu answers to stays in it: Escape would also close the form or dialog behind.
    if (event.key !== "Shift") event.stopPropagation();
    const all = buttonsIn(box.current);
    const next = steered(event, all, all.indexOf(document.activeElement as HTMLElement));
    if (next) {
      event.preventDefault();
      next.focus();
    } else if (event.key === "Escape" || event.key === "Tab") {
      event.preventDefault();
      close();
    } else if (event.repeat && (event.key === "Enter" || event.key === " ")) {
      // Still held from opening the menu.
      event.preventDefault();
    }
  };

  return createPortal(
    <div className="relative z-50">
      {/* Takes the click that closes the menu, so it does nothing else on the page. */}
      <div
        aria-hidden="true"
        data-testid="menu-away"
        className="fixed inset-0"
        onMouseDown={(event) => {
          event.preventDefault();
          close();
        }}
      />
      <Menu
        ref={box}
        id={id}
        role="menu"
        aria-label={label}
        tabIndex={-1}
        style={{ left: at.left, top: at.top, maxHeight: at.maxHeight }}
        onKeyDown={keys}
        className="scroller fixed max-w-[290px] min-w-[210px]"
      >
        {items.map((item) => (
          <MenuRow
            key={item.id}
            chosen={item.checked}
            disabled={item.disabled}
            // One highlight for the mouse and the arrows: where the focus is.
            onPointerMove={(event) => event.currentTarget.focus({ preventScroll: true })}
            onClick={() => {
              close();
              onPick(item.id);
            }}
          >
            {item.face}
            <span className="min-w-0 flex-1 truncate">{item.label}</span>
            {item.hint && (
              <span aria-hidden="true">
                <Kbd>{item.hint}</Kbd>
              </span>
            )}
            {item.checked && <Glyph name="check" tone="brand" />}
          </MenuRow>
        ))}
      </Menu>
    </div>,
    document.body,
  );
}
