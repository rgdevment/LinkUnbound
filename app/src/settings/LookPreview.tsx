import { type CSSProperties, type ReactNode, useLayoutEffect, useRef, useState } from "react";
import paw from "../assets/paw.svg";
import bear from "../assets/tabear.svg";
import { useWords } from "../i18n";
import { familyCss } from "../theme";
import type { BrowserView } from "./browsers/types";
import { CARD, ICON, type Look, type PickerStyle, ROW, ZOOM } from "./look";
import { columnsOf, marksOf, type Place, placesOf, type Row, rowsOf, sampleRows } from "./lookRows";

/// The address `picker_preview` opens the real picker over, around its domain.
const SAMPLE = { before: "www.", domain: "tabear.app" };

/// Below this the letters stop reading as the picker's own, so a tall picker is cut instead.
const LEAST = 0.88;
const MARGIN = 24;

function Key({ of: name, lit }: { of: string; lit?: boolean }) {
  return name ? <kbd className={lit ? "lit" : undefined}>{name}</kbd> : null;
}

function Avatar({ row, className = "" }: { row: Row; className?: string }) {
  if (!row.profile) return null;
  const { picture, color, initial } = row.profile;
  return (
    <span className={`look-avatar ${className}`} style={{ background: color }}>
      {picture ? <img src={picture} alt="" /> : initial}
    </span>
  );
}

function BrowserIcon({ row }: { row: Row }) {
  return (
    <span className="look-icon">
      {row.icon ? (
        <img src={row.icon} alt="" />
      ) : (
        <svg
          aria-hidden="true"
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          strokeWidth="1.7"
        >
          <rect x="3" y="4" width="18" height="16" rx="3" />
          <path d="M3 9h18" />
        </svg>
      )}
      <Avatar row={row} className="on-icon" />
    </span>
  );
}

function Name({ row }: { row: Row }) {
  return (
    <span className="look-name">
      <b>{row.title}</b>
      {row.under && <small>{row.under}</small>}
    </span>
  );
}

/// A browser's other profiles, as the marks its card or its row offers them by.
function Marks({ others, named, keyed }: { others: Row[]; named?: boolean; keyed?: boolean }) {
  const { drawn, more } = marksOf(others);
  if (drawn.length === 0) return null;
  const alone = named && others.length === 1;
  return (
    <span className="look-marks">
      {drawn.map((row) => (
        <span key={row.id} className={alone ? "look-mark named" : "look-mark"}>
          <Avatar row={row} />
          {alone && <span className="look-word">{row.profile?.name}</span>}
          {keyed && <Key of={row.key} />}
        </span>
      ))}
      {more > 0 && <span className="look-more">+{more}</span>}
    </span>
  );
}

type Drawn = { places: Place[]; lit: Row | undefined };

const litIf = (on: boolean, name: string) => (on ? `${name} lit` : name);

function List({ places, lit }: Drawn) {
  return places.map(({ own, others }) => (
    <div key={own.id} className={litIf(own === lit, "look-row")}>
      <BrowserIcon row={own} />
      <Name row={own} />
      <Marks others={others} keyed />
      <Key of={own.key} lit={own === lit} />
    </div>
  ));
}

function Cards({ places, lit }: Drawn) {
  const t = useWords();
  const missing = places.length > 0 ? Math.max(0, 3 - places.length) : 0;
  return (
    <>
      {places.map(({ own, others, tall }) => (
        <div key={own.id} className={litIf(own === lit, tall ? "look-card tall" : "look-card")}>
          <div className="look-face">
            <BrowserIcon row={own} />
            <Name row={own} />
            <Key of={own.key} lit={own === lit} />
          </div>
          <Marks others={others} named keyed />
        </div>
      ))}
      {["one", "two"].slice(0, missing).map((slot) => (
        <div key={slot} className={places[0].tall ? "look-card add tall" : "look-card add"}>
          <span className="look-plus">+</span>
          <span className="look-name">
            <b>{t("lookAdd")}</b>
            <small>{t("lookAddMore")}</small>
          </span>
        </div>
      ))}
    </>
  );
}

function Tiles({ places, lit }: Drawn) {
  return places.map(({ own, others, tall }) => (
    <div key={own.id} className={litIf(own === lit, tall ? "look-tile tall" : "look-tile")}>
      <BrowserIcon row={own} />
      <Name row={own} />
      <Marks others={others} />
      <Key of={own.key} lit={own === lit} />
    </div>
  ));
}

function Icons({ places, lit }: Drawn) {
  return places.map(({ own }, at) => (
    <div
      key={own.id}
      className={`${litIf(own === lit, "look-slot")} ${own.first && at > 0 ? "apart" : ""}`}
    >
      <BrowserIcon row={own} />
      <Key of={own.key} lit={own === lit} />
    </div>
  ));
}

function Keys({ places, lit }: Drawn) {
  return places.map(({ own }) => (
    <div key={own.id} className={litIf(own === lit, "look-row")}>
      <Key of={own.key} lit={own === lit} />
      <BrowserIcon row={own} />
      <Name row={own} />
    </div>
  ));
}

const widthOf = (it: Element | null | undefined) => it?.getBoundingClientRect().width ?? 0;

/// The profiles go as words, two at most and only while they fit; the rest wait behind «+N».
function TextLine({ place: { own, others }, lit }: { place: Place; lit: boolean }) {
  const line = useRef<HTMLDivElement>(null);
  const [worded, setWorded] = useState(Math.min(others.length, 2));
  useLayoutEffect(() => {
    const [head, more, ...words] = [...(line.current?.querySelectorAll("[data-wide]") ?? [])];
    const room = widthOf(line.current);
    const takes = (count: number) => {
      const said = words.slice(0, count).reduce((sum, word) => sum + widthOf(word), widthOf(head));
      return said + (count < others.length ? widthOf(more) : 0) <= room;
    };
    setWorded([2, 1].find((count) => count <= others.length && takes(count)) ?? 0);
  });
  const word = (row: Row) => (
    <>
      {row.profile?.name}
      <Key of={row.key} />
    </>
  );
  return (
    <div ref={line} className={litIf(lit, "look-row")}>
      <span className="look-lead" data-wide>
        <Name row={own} />
        <Key of={own.key} lit={lit} />
      </span>
      {others.slice(0, worded).map((row) => (
        <span key={row.id} className="look-said">
          {word(row)}
        </span>
      ))}
      {others.length > worded && <span className="look-said more">+{others.length - worded}</span>}
      <span className="look-unseen">
        <span className="look-said more" data-wide>
          +{others.length}
        </span>
        {others.slice(0, 2).map((row) => (
          <span key={row.id} className="look-said" data-wide>
            {word(row)}
          </span>
        ))}
      </span>
    </div>
  );
}

function TextLines({ places, lit }: Drawn) {
  return places.map((place) => (
    <TextLine key={place.own.id} place={place} lit={place.own === lit} />
  ));
}

const BODIES: Record<PickerStyle, (drawn: Drawn) => ReactNode> = {
  bear: Cards,
  classic: List,
  sheet: Tiles,
  compact: Icons,
  keys: Keys,
  text: TextLines,
};

function Stroke({ d, box = 28, width = 1.5 }: { d: string; box?: number; width?: number }) {
  return (
    <svg
      aria-hidden="true"
      viewBox={`0 0 ${box} ${box}`}
      fill="none"
      stroke="currentColor"
      strokeWidth={width}
    >
      <path d={d} />
    </svg>
  );
}

function Tools() {
  return (
    <span className="look-tools">
      <Stroke
        width={1.3}
        d="M8 12.5C10 10.9 18 10.9 20 12.5 19.8 15.7 18.2 17 16.5 17 15.2 17 14.7 15.7 14 15.7S12.8 17 11.5 17C9.8 17 8.2 15.7 8 12.5ZM11.4 13.2v.8M16.6 13.2v.8"
      />
      <Stroke d="M11 17H9.5A1.7 1.7 0 0 1 7.8 15.3V9.5A1.7 1.7 0 0 1 9.5 7.8h5.8A1.7 1.7 0 0 1 17 9.5V11M13.5 11.8h5a1.7 1.7 0 0 1 1.7 1.7v5a1.7 1.7 0 0 1-1.7 1.7h-5a1.7 1.7 0 0 1-1.7-1.7v-5a1.7 1.7 0 0 1 1.7-1.7Z" />
      <i />
      <Stroke d="m10 10 8 8M18 10l-8 8" />
    </span>
  );
}

function Address() {
  const t = useWords();
  return (
    <span className="look-address">
      <span>
        {SAMPLE.before}
        <b>{SAMPLE.domain}</b>
      </span>
      <small>{t("pickerPreview")}</small>
    </span>
  );
}

function Head({ style }: { style: PickerStyle }) {
  const t = useWords();
  return (
    <div className={style === "bear" ? "look-head asks" : "look-head"}>
      {style === "bear" && <span className="look-ask">{t("lookAsk")}</span>}
      <Address />
      <Tools />
    </div>
  );
}

const HINTS = [
  { keys: ["M5 9V1M1.5 4.5 5 1l3.5 3.5", "M5 1v8M1.5 5.5 5 9l3.5-3.5"], said: "lookMove" },
  { keys: ["M9 1v5H1.5M4 3.5 1.5 6 4 8.5"], said: "lookOpen" },
  { keys: ["M5 1l4 4.5H7V9H3V5.5H1Z"], said: "lookPrivate" },
] as const;

function Hints() {
  const t = useWords();
  return (
    <div className="look-hints">
      {HINTS.map(({ keys, said }) => (
        <span key={said}>
          {keys.map((d) => (
            <kbd key={d}>
              <Stroke d={d} box={10} width={1.4} />
            </kbd>
          ))}
          {t(said)}
        </span>
      ))}
      <span>
        <kbd>Esc</kbd>
        {t("lookClose")}
      </span>
    </div>
  );
}

const REACHES = ["lookOnce", "lookSite", "lookUrl", "lookSubdomain"] as const;

/// Stands for the browser while the sentence is cut around it.
const GAP = "\n";

function Foot({ lit }: { lit: Row | undefined }) {
  const t = useWords();
  const [before, after] = t("lookSays", { browser: GAP }).split(GAP);
  return (
    <div className="look-foot">
      <div className="look-sentence">
        <span>
          {before}
          <b>{lit?.said}</b>
          {after}
        </span>
        <kbd>Tab</kbd>
      </div>
      <div className="look-track">
        {REACHES.map((reach, at) => (
          <span key={reach} className={at === 0 ? "on" : undefined}>
            {t(reach)}
          </span>
        ))}
      </div>
    </div>
  );
}

/// The words the picker takes its width from, which it measures the same way before opening.
function Ruler({ places, style }: { places: Place[]; style: PickerStyle }) {
  const t = useWords();
  return (
    <div className="look-ruler">
      <div>{[...REACHES, "lookMore" as const].map((reach) => t(reach)).join(" · ")}</div>
      {(style === "bear" || style === "sheet") && (
        <div className="look-names">
          {places.map(({ own }) => (
            <b key={own.id}>{own.title}</b>
          ))}
        </div>
      )}
    </div>
  );
}

/// As large as the picker itself while it fits across; then as tall as it reads, cut at the foot.
function useFit() {
  const desk = useRef<HTMLDivElement>(null);
  const stage = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    const settle = () => {
      if (!desk.current || !stage.current) return;
      stage.current.style.zoom = "1";
      const { offsetWidth, offsetHeight } = stage.current;
      if (!offsetWidth || !offsetHeight) return;
      const across = (desk.current.clientWidth - MARGIN) / offsetWidth;
      const down = (desk.current.clientHeight - MARGIN) / offsetHeight;
      const zoom = Math.min(1, across, Math.max(down, LEAST));
      stage.current.style.zoom = `${zoom}`;
      desk.current.dataset.cut = `${zoom > down}`;
    };
    settle();
    if (!desk.current || !("ResizeObserver" in window)) return;
    const watch = new ResizeObserver(settle);
    watch.observe(desk.current);
    return () => watch.disconnect();
  });
  return { desk, stage };
}

/// The picker as it will open, with the person's own browsers. Only a drawing: nothing in it is
/// read out or takes the focus.
export default function LookPreview({
  look,
  browsers,
  grouped,
}: {
  look: Look;
  /// `null` until they are read, and the desk waits empty rather than change under the eye.
  browsers: BrowserView[] | null;
  grouped: boolean;
}) {
  const t = useWords();
  const { desk, stage } = useFit();
  const style = look.picker_style;
  const own = rowsOf(browsers ?? []);
  const rows = own.length > 0 ? own : sampleRows(t("lookWork"));
  const places = placesOf(rows, style, grouped);
  const drawn = { places, lit: rows[0] };
  const Body = BODIES[style];
  const measures = {
    "--zoom": ZOOM[look.text_size],
    "--row": `${ROW[look.density]}px`,
    "--card-tall": `${CARD[look.density]}px`,
    "--icon": `${ICON[look.density]}px`,
    "--columns": columnsOf(style, places.length),
    ...(look.font && { "--look-font": familyCss(look.font) }),
  } as CSSProperties;
  return (
    <div className="look-preview" aria-hidden="true">
      <div ref={desk} className="look-desk">
        {browsers && (
          <div ref={stage} className="look-stage" data-style={style} style={measures}>
            {style === "bear" && <img src={bear} alt="" className="look-bear" />}
            <div className={look.high_contrast ? "look-picker strong" : "look-picker"}>
              <Ruler places={places} style={style} />
              <Head style={style} />
              <div className="look-body">
                <Body {...drawn} />
              </div>
              <Foot lit={drawn.lit} />
              {style === "keys" && <Hints />}
            </div>
            {style === "bear" && (
              <span className="look-paws">
                <img src={paw} alt="" />
                <img src={paw} alt="" />
              </span>
            )}
          </div>
        )}
      </div>
    </div>
  );
}

const THUMBS: Record<PickerStyle, number> = {
  bear: 6,
  classic: 4,
  sheet: 8,
  compact: 4,
  keys: 4,
  text: 4,
};

export function StyleThumb({ style }: { style: PickerStyle }) {
  return (
    <span aria-hidden="true" data-thumb={style} className="look-thumb">
      {Array.from({ length: THUMBS[style] }, (_, at) => (
        // biome-ignore lint/suspicious/noArrayIndexKey: the marks of a fixed drawing
        <i key={at} />
      ))}
    </span>
  );
}
