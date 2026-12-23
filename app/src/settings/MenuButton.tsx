import {
  type ButtonHTMLAttributes,
  type CSSProperties,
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

const LOOKS = {
  icon: "grid size-6 place-items-center rounded-btn text-sm text-mut hover:text-ink",
  value:
    "flex max-w-[210px] min-w-0 items-center gap-1.5 rounded-ctl px-1.5 py-0.5 text-sm text-ink",
} as const;

/// A button that opens a menu. `icon` is a small square for a drawing; `value` shows what is
/// chosen now, with an arrow after it.
export default function MenuButton({
  look,
  label,
  items,
  onPick,
  children,
  onKeyDown,
  className = "",
  ...rest
}: Omit<ButtonHTMLAttributes<HTMLButtonElement>, "onClick" | "aria-label"> & {
  look: keyof typeof LOOKS;
  label: string;
  items: MenuItem[];
  onPick: (id: string) => void;
}) {
  const [open, setOpen] = useState(false);
  const button = useRef<HTMLButtonElement>(null);
  const menu = useId();
  return (
    <>
      <button
        ref={button}
        type="button"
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
        className={`shrink-0 cursor-pointer hover:bg-fill-h ${LOOKS[look]} ${className}`}
        {...rest}
      >
        {children}
        {look === "value" && (
          <span className="text-mut">
            <Glyph name="chev" size={12} />
          </span>
        )}
      </button>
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
  const [at, setAt] = useState<CSSProperties>({ left: 0, top: 0 });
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
    <>
      {/* Takes the click that closes the menu, so it does nothing else on the page. */}
      <div
        aria-hidden="true"
        data-testid="menu-away"
        className="fixed inset-0 z-50"
        onMouseDown={(event) => {
          event.preventDefault();
          close();
        }}
      />
      <div
        ref={box}
        id={id}
        role="menu"
        aria-label={label}
        tabIndex={-1}
        style={at}
        onKeyDown={keys}
        className="scroller fixed z-50 max-h-[300px] max-w-[290px] min-w-[210px] rounded-card border border-hair bg-panel p-1 shadow-lg contrast:border-edge"
      >
        {items.map((item) => (
          <button
            key={item.id}
            type="button"
            {...(item.checked === undefined
              ? { role: "menuitem" }
              : { role: "menuitemradio", "aria-checked": item.checked })}
            disabled={item.disabled}
            tabIndex={-1}
            data-ring="inside"
            // One highlight for the mouse and the arrows: where the focus is.
            onPointerMove={(event) => event.currentTarget.focus({ preventScroll: true })}
            onClick={() => {
              close();
              onPick(item.id);
            }}
            className={`flex min-h-8 w-full items-center gap-2 rounded-ctl px-2 py-1.5 text-left text-sm text-ink focus:bg-brand-soft enabled:cursor-pointer disabled:opacity-50 ${
              item.checked ? "font-semibold" : ""
            }`}
          >
            {item.face}
            <span className="min-w-0 flex-1 truncate">{item.label}</span>
            {item.hint && (
              <span aria-hidden="true" className="text-xs text-mut">
                {item.hint}
              </span>
            )}
            {item.checked && (
              <span className="text-brand">
                <Glyph name="check" />
              </span>
            )}
          </button>
        ))}
      </div>
    </>,
    document.body,
  );
}
