import type { CSSProperties, ReactNode } from "react";
import { useWords } from "../i18n";
import { familyCss } from "../theme";
import { CARD, type Density, type Look, type PickerStyle, ROW, type TextSize } from "./look";
import { Button } from "./parts";

/// Mirrors `TextSize::zoom` and `measure::stands`, which the webview cannot ask for.
const ZOOM: Record<TextSize, number> = { small: 0.87, normal: 1, large: 1.13 };
const ICON: Record<Density, number> = { compact: 20, normal: 24, comfortable: 28 };

const SAMPLE = [
  { name: "Firefox", work: false },
  { name: "Chrome", work: true },
  { name: "Edge", work: false },
];

const CHOSEN = 1;

const HOST = "tabear.app";

type Shape = "list" | "cards" | "tiles" | "icons" | "keys" | "text";

const SHAPES: Record<PickerStyle, Shape> = {
  classic: "list",
  bear: "cards",
  sheet: "tiles",
  compact: "icons",
  keys: "keys",
  text: "text",
};

function Icon({ at }: { at: number }) {
  return <i className={`look-icon tone-${at}`}>{SAMPLE[at]?.name[0]}</i>;
}

function Remember() {
  const t = useWords();
  return (
    <div className="look-remember">
      <small>{t("lookRemember")}</small>
      <div className="look-track">
        <span className="on">{t("lookOnce")}</span>
        <span>{t("lookSite")}</span>
        <span>{t("lookUrl")}</span>
      </div>
    </div>
  );
}

function Head() {
  const t = useWords();
  return (
    <div className="look-head">
      <b>{HOST}</b>
      <span>{t("pickerPreview")}</span>
    </div>
  );
}

function List() {
  const t = useWords();
  return (
    <>
      <Head />
      <div className="look-hair" />
      <div className="look-rows">
        {SAMPLE.map((b, at) => (
          <div key={b.name} className={at === CHOSEN ? "look-row lit" : "look-row"}>
            <Icon at={at} />
            <span className="look-name">{b.name}</span>
            {b.work && <em>{t("lookWork")}</em>}
            <kbd>{at + 1}</kbd>
          </div>
        ))}
      </div>
      <div className="look-hair" />
      <Remember />
    </>
  );
}

function Cards() {
  const t = useWords();
  return (
    <>
      <div className="look-ask">
        <b>{t("lookAsk")}</b>
        <span>
          {HOST} · {t("pickerPreview")}
        </span>
      </div>
      <div className="look-hair" />
      <div className="look-cards">
        {SAMPLE.map((b, at) => (
          <div key={b.name} className={at === CHOSEN ? "look-card lit" : "look-card"}>
            <Icon at={at} />
            <span className="look-name">
              <b>{b.name}</b>
              {b.work && <small>{t("lookWork")}</small>}
            </span>
            <kbd>{at + 1}</kbd>
          </div>
        ))}
      </div>
      <div className="look-hair" />
      <Remember />
    </>
  );
}

const TILE: CSSProperties = {
  position: "relative",
  height: "auto",
  minHeight: "var(--card)",
  flexDirection: "column",
  justifyContent: "center",
  gap: 4,
  padding: "10px 4px 8px",
};

function Tiles() {
  const t = useWords();
  return (
    <>
      <Head />
      <div className="look-hair" />
      <div className="look-cards" style={{ gridTemplateColumns: "repeat(4, minmax(0, 1fr))" }}>
        {SAMPLE.map((b, at) => (
          <div key={b.name} className={at === CHOSEN ? "look-card lit" : "look-card"} style={TILE}>
            <Icon at={at} />
            <span className="look-name" style={{ alignItems: "center", flex: "none" }}>
              <b>{b.name}</b>
              {b.work && <small>{t("lookWork")}</small>}
            </span>
            <kbd style={{ position: "absolute", top: 4, right: 4, margin: 0 }}>{at + 1}</kbd>
          </div>
        ))}
      </div>
      <div className="look-hair" />
      <Remember />
    </>
  );
}

function Icons() {
  const t = useWords();
  const chosen = SAMPLE[CHOSEN];
  return (
    <>
      <div className="look-top">
        <b>{HOST}</b>
      </div>
      <div className="look-icons">
        {SAMPLE.map((b, at) => (
          <div key={b.name} className={at === CHOSEN ? "look-slot lit" : "look-slot"}>
            <Icon at={at} />
            <kbd>{at + 1}</kbd>
          </div>
        ))}
      </div>
      <div className="look-said">
        {chosen?.name}
        {chosen?.work && ` · ${t("lookWork")}`}
      </div>
    </>
  );
}

const BIG_KEY: CSSProperties = {
  minWidth: "calc(26px * var(--zoom))",
  height: "calc(26px * var(--zoom))",
  fontSize: "calc(14px * var(--zoom))",
  fontWeight: 600,
};

const SHORTCUTS = ["↑↓", "↵", "Tab", "Esc"];

// The first row comes chosen, so Enter opens without moving.
function Keys() {
  const t = useWords();
  return (
    <>
      <Head />
      <div className="look-hair" />
      <div className="look-rows">
        {SAMPLE.map((b, at) => (
          <div key={b.name} className={at === 0 ? "look-row lit" : "look-row"}>
            <kbd style={BIG_KEY}>{at + 1}</kbd>
            <Icon at={at} />
            <span className="look-name">{b.name}</span>
            {b.work && <em>{t("lookWork")}</em>}
          </div>
        ))}
      </div>
      <div className="look-hair" />
      <div
        className="look-remember"
        style={{ flexDirection: "row", flexWrap: "wrap", alignItems: "center" }}
      >
        {SHORTCUTS.map((k) => (
          <kbd key={k}>{k}</kbd>
        ))}
      </div>
    </>
  );
}

function Text() {
  const t = useWords();
  return (
    <>
      <Head />
      <div className="look-hair" />
      <div className="look-rows">
        {SAMPLE.map((b, at) => (
          <div key={b.name} className={at === CHOSEN ? "look-row lit" : "look-row"}>
            <b className="look-name">{b.name}</b>
            {b.work && <em>{t("lookWork")}</em>}
            <kbd>{at + 1}</kbd>
          </div>
        ))}
      </div>
      <div className="look-hair" />
      <Remember />
    </>
  );
}

export default function LookPreview({ look, onPreview }: { look: Look; onPreview: () => void }) {
  const t = useWords();
  const shape = SHAPES[look.picker_style];
  const measures = {
    "--zoom": ZOOM[look.text_size],
    "--row": `${ROW[look.density]}px`,
    "--card": `${CARD[look.density]}px`,
    "--icon": `${ICON[look.density]}px`,
    ...(look.font && { "--look-font": familyCss(look.font) }),
  } as CSSProperties;
  return (
    <figure className="look-preview">
      <div className="look-desk">
        <div
          aria-hidden="true"
          data-shape={shape}
          className={`look-picker ${shape === "tiles" ? "cards" : shape}${look.high_contrast ? " strong" : ""}`}
          style={measures}
        >
          {shape === "list" && <List />}
          {shape === "cards" && <Cards />}
          {shape === "tiles" && <Tiles />}
          {shape === "icons" && <Icons />}
          {shape === "keys" && <Keys />}
          {shape === "text" && <Text />}
        </div>
      </div>
      <figcaption className="look-foot">
        <span>{t("lookPreviewSays")}</span>
        <Button small onClick={onPreview}>
          {t("pickerPreview")}
        </Button>
      </figcaption>
    </figure>
  );
}

const TONES = ["bg-brand", "bg-good", "bg-caution", "bg-secret"] as const;

const LIT = "bg-brand-soft ring-1 ring-brand";

function Dot({ at, size = "size-2.5" }: { at: number; size?: string }) {
  return <span className={`block shrink-0 rounded-full ${size} ${TONES[at % TONES.length]}`} />;
}

/// Without a width, the bar takes what its row leaves, so a dot or a key beside it stays inside.
function Bar({ width, strong }: { width?: string; strong?: boolean }) {
  return (
    <span
      className={`block h-1 rounded-full ${width ? `shrink-0 ${width}` : "min-w-0 flex-1"} ${strong ? "bg-ink2" : "bg-faint"}`}
    />
  );
}

function Key({ big }: { big?: boolean }) {
  return (
    <span className={`block shrink-0 rounded-[2px] bg-key-bg ${big ? "size-2" : "size-1.5"}`} />
  );
}

function Sheet({ children }: { children: ReactNode }) {
  return (
    <div className="flex w-[84%] max-w-[136px] min-w-0 flex-col gap-[3px] overflow-hidden rounded-[5px] bg-card p-1.5 shadow-[0_2px_6px_rgb(0_0_0/0.18)] contrast:ring-1 contrast:ring-edge">
      {children}
    </div>
  );
}

function Row({ lit, children }: { lit: boolean; children: ReactNode }) {
  return (
    <span
      className={`flex min-w-0 items-center gap-1 rounded-[3px] px-0.5 py-px ${lit ? LIT : ""}`}
    >
      {children}
    </span>
  );
}

const THUMBS: Record<PickerStyle, () => ReactNode> = {
  // The bear's head sits inside the sheet, over its question, so nothing climbs onto the window.
  bear: () => (
    <Sheet>
      <span className="relative mx-auto block size-2.5 shrink-0 rounded-full bg-caution">
        <span className="absolute -top-px -left-px block size-1 rounded-full bg-caution" />
        <span className="absolute -top-px -right-px block size-1 rounded-full bg-caution" />
      </span>
      <Bar width="w-1/2 self-center" strong />
      <div className="grid grid-cols-3 gap-1">
        {[0, 1, 2].map((at) => (
          <span
            key={at}
            className={`flex h-4 min-w-0 items-center gap-0.5 rounded-[3px] bg-fill px-0.5 ${at === 1 ? LIT : ""}`}
          >
            <Dot at={at} size="size-2" />
            <Bar />
          </span>
        ))}
      </div>
    </Sheet>
  ),
  classic: () => (
    <Sheet>
      <Bar width="w-1/2" strong />
      {[0, 1, 2].map((at) => (
        <Row key={at} lit={at === 1}>
          <Dot at={at} size="size-2" />
          <Bar />
          <Key />
        </Row>
      ))}
    </Sheet>
  ),
  sheet: () => (
    <Sheet>
      <Bar width="w-1/2" strong />
      <div className="grid grid-cols-4 gap-0.5">
        {[0, 1, 2, 3].map((at) => (
          <span
            key={at}
            className={`flex h-5 min-w-0 flex-col items-center justify-center gap-0.5 rounded-[3px] bg-fill ${at === 1 ? LIT : ""}`}
          >
            <Dot at={at} />
            <Bar width="w-3/5" />
          </span>
        ))}
      </div>
    </Sheet>
  ),
  compact: () => (
    <div className="flex gap-0.5 rounded-[5px] bg-card p-1 shadow-[0_2px_6px_rgb(0_0_0/0.18)] contrast:ring-1 contrast:ring-edge">
      {[0, 1, 2, 3].map((at) => (
        <span
          key={at}
          className={`flex flex-col items-center gap-0.5 rounded-[3px] p-0.5 ${at === 1 ? LIT : ""}`}
        >
          <Dot at={at} size="size-3.5" />
          <Key />
        </span>
      ))}
    </div>
  ),
  keys: () => (
    <Sheet>
      {[0, 1, 2].map((at) => (
        <Row key={at} lit={at === 0}>
          <Key big />
          <Dot at={at} size="size-2" />
          <Bar />
        </Row>
      ))}
      <span className="flex gap-0.5 px-0.5">
        {SHORTCUTS.map((k) => (
          <Key key={k} />
        ))}
      </span>
    </Sheet>
  ),
  text: () => (
    <Sheet>
      {[0, 1, 2].map((at) => (
        <Row key={at} lit={at === 1}>
          <Bar width="w-1/3" strong />
          <Bar width="w-1/4" />
          <span className="flex-1" />
          <Key />
        </Row>
      ))}
    </Sheet>
  ),
};

export function StyleThumb({ style }: { style: PickerStyle }) {
  const Thumb = THUMBS[style];
  return (
    <div
      aria-hidden="true"
      data-thumb={style}
      className="flex h-[68px] items-center justify-center overflow-hidden rounded-md bg-[linear-gradient(140deg,var(--accent),var(--accent-dim))] contrast:bg-none contrast:bg-fill"
    >
      <Thumb />
    </div>
  );
}
