import { invoke } from "@tauri-apps/api/core";
import { useEffect, useRef, useState } from "react";
import { type Key, useSpoken, useWords } from "../i18n";
import { saidPlainly } from "../refusal";
import { refresh } from "../theme";
import type { BrowserView } from "./browsers/types";
import FontPicker from "./FontPicker";
import LookPreview, { StyleThumb } from "./LookPreview";
import {
  CARD,
  type Density,
  type Fonts,
  type Look,
  type PickerPosition,
  type PickerStyle,
  ROW,
  STYLES,
  type TextSize,
  type Theme,
} from "./look";
import { Button, Card, Choice, Line, PageHead, Problem, Section, Switch, Text } from "./parts";

const THEMES: { id: Theme; label: Key }[] = [
  { id: "system", label: "themeAuto" },
  { id: "light", label: "themeLight" },
  { id: "dark", label: "themeDark" },
];

const SIZES: { id: TextSize; label: Key }[] = [
  { id: "small", label: "sizeSmall" },
  { id: "normal", label: "sizeNormal" },
  { id: "large", label: "sizeLarge" },
];

const PICKERS: Record<PickerStyle, { label: Key; note: Key }> = {
  bear: { label: "pickerBear", note: "pickerBearNote" },
  classic: { label: "pickerClassic", note: "pickerClassicNote" },
  sheet: { label: "pickerSheet", note: "pickerSheetNote" },
  compact: { label: "pickerCompact", note: "pickerCompactNote" },
  keys: { label: "pickerKeys", note: "pickerKeysNote" },
  text: { label: "pickerText", note: "pickerTextNote" },
};

const DENSITIES: { id: Density; label: Key }[] = [
  { id: "compact", label: "densityCompact" },
  { id: "normal", label: "densityNormal" },
  { id: "comfortable", label: "densityComfortable" },
];

const POSITIONS: { id: PickerPosition; label: Key }[] = [
  { id: "pointer", label: "pickerByPointer" },
  { id: "center", label: "pickerCentered" },
];

type Measured = "none" | "rows" | "cards";

const MEASURED: Record<PickerStyle, Measured> = {
  bear: "cards",
  classic: "rows",
  sheet: "cards",
  compact: "none",
  keys: "rows",
  text: "rows",
};

function densityNote(look: Look, t: ReturnType<typeof useWords>): string {
  const measured = MEASURED[look.picker_style];
  if (measured === "none") return t("lookDensityNone");
  if (measured === "rows") return t("lookDensityRows", { pixels: ROW[look.density] });
  return t("lookDensityCards", { pixels: CARD[look.density] });
}

function StyleCards({
  value,
  onPick,
}: {
  value: PickerStyle;
  onPick: (next: PickerStyle) => void;
}) {
  const t = useWords();
  const label = t("pickerLook");
  return (
    // Relative, so the hidden radios scroll with the page instead of stretching the window.
    <fieldset className="relative grid grid-cols-3 gap-2 max-[700px]:grid-cols-2 min-[1080px]:grid-cols-2">
      <Text as="legend" kind="title" className="sr-only">
        {label}
      </Text>
      {STYLES.map((style) => {
        const chosen = style === value;
        const { label: name, note } = PICKERS[style];
        return (
          <label key={style} className="contents">
            <input
              type="radio"
              name={label}
              data-ring="next"
              className="sr-only"
              checked={chosen}
              aria-label={t(name)}
              aria-describedby={`style-note-${style}`}
              onChange={() => onPick(style)}
            />
            <span
              className={`flex items-center gap-2.5 rounded-card border px-2.5 py-[9px] transition ${
                chosen
                  ? "border-brand bg-brand-soft ring-1 ring-brand"
                  : "cursor-pointer border-hair bg-card hover:bg-fill-h contrast:border-edge"
              }`}
            >
              <StyleThumb style={style} />
              <span className="flex min-w-0 flex-col">
                <Text as="span" kind="title">
                  {t(name)}
                </Text>
                <Text as="span" kind="note" id={`style-note-${style}`}>
                  {t(note)}
                </Text>
              </span>
            </span>
          </label>
        );
      })}
    </fieldset>
  );
}

export default function Appearance() {
  const t = useWords();
  const language = useSpoken();
  const [look, setLook] = useState<Look | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  const previewing = useRef(false);
  const [fonts, setFonts] = useState<Fonts | null>(null);
  const [placed, setPlaced] = useState(true);
  const [browsers, setBrowsers] = useState<BrowserView[] | null>(null);
  const [grouped, setGrouped] = useState(true);
  // The last look the backend accepted, and for which of the asks: a refusal goes back to it.
  const held = useRef<{ look: Look; of: number } | null>(null);
  const asks = useRef({ made: 0, settled: true, painted: 0 });

  useEffect(() => {
    void invoke<Look>("appearance_get")
      .then((said) => {
        held.current = { look: said, of: 0 };
        setLook(said);
      })
      .catch(noop);
    void invoke<boolean>("appearance_picker_placed")
      .then((said) => setPlaced(said !== false))
      .catch(noop);
    void invoke<BrowserView[]>("browsers_list")
      .then((said) => setBrowsers(Array.isArray(said) ? said : []))
      .catch(() => setBrowsers([]));
    void invoke<{ prefs: { group_profiles?: boolean } }>("prefs_get")
      .then(({ prefs }) => setGrouped(prefs.group_profiles !== false))
      .catch(noop);
  }, []);

  // Read again on coming back, so a font installed meanwhile is offered without leaving the page.
  useEffect(() => {
    const read = () => void invoke<Fonts>("fonts_list").then(setFonts).catch(noop);
    read();
    window.addEventListener("focus", read);
    return () => window.removeEventListener("focus", read);
  }, []);

  const preview = () => {
    previewing.current = true;
    void invoke("picker_preview").catch(noop);
  };

  // An open preview is drawn again from scratch, so a larger size or density is placed anew.
  // The arrows can choose faster than the backend answers: what is chosen stays drawn until the
  // last ask has its answer, and an older one that comes later changes nothing newer.
  const settle = (asked: Promise<Look>) => {
    const mine = asks.current.made + 1;
    asks.current = { ...asks.current, made: mine, settled: false };
    const answered = () => {
      if (mine === asks.current.made) asks.current.settled = true;
      if (!asks.current.settled || !held.current) return;
      setLook(held.current.look);
      if (held.current.of === asks.current.painted) return;
      asks.current.painted = held.current.of;
      refresh();
      if (previewing.current) preview();
    };
    void asked
      .then((next) => {
        if (mine < (held.current?.of ?? 0)) return;
        held.current = { look: next, of: mine };
        answered();
        if (mine === asks.current.made) setProblem(null);
      })
      .catch((e: unknown) => {
        answered();
        setProblem(saidPlainly(language, e));
      });
  };

  const change = (patch: Partial<Look>) => {
    if (!look) return;
    const next = { ...look, ...patch };
    setLook(next);
    settle(invoke<Look>("appearance_set", { appearance: next }));
  };

  if (!look) return <PageHead title={t("navAppearance")} />;

  return (
    <>
      <PageHead title={t("navAppearance")} />
      {problem && <Problem>{problem}</Problem>}

      <Button small className="absolute top-[17px] right-5 z-11" onClick={preview}>
        {t("lookTry")}
      </Button>

      <div className="grid grid-cols-1 items-start gap-x-5 min-[1080px]:grid-cols-[minmax(0,1fr)_minmax(0,470px)]">
        <LookPreview look={look} browsers={browsers} grouped={grouped} />

        {/* The preview stays over the page while it scrolls, and must not cover what the keys reach. */}
        <div className="flex min-w-0 flex-col gap-4 min-[1080px]:order-1 [&_button]:scroll-mt-72 [&_input]:scroll-mt-72">
          <Section title={t("pickerLook")}>
            <StyleCards
              value={look.picker_style}
              onPick={(picker_style) => change({ picker_style })}
            />
          </Section>

          <Section title={t("lookBoth")}>
            <Card>
              <Line title={t("appTheme")}>
                <Choice
                  options={THEMES}
                  value={look.theme}
                  label={t("appTheme")}
                  onPick={(theme) => change({ theme })}
                />
              </Line>
              <Line title={t("lookContrast")} note={t("lookContrastNote")}>
                <Switch
                  on={look.high_contrast}
                  label={t("lookContrast")}
                  onChange={(high_contrast) => change({ high_contrast })}
                />
              </Line>
              <Line title={t("lookSize")} note={t("lookSizeNote")}>
                <Choice
                  options={SIZES}
                  value={look.text_size}
                  label={t("lookSize")}
                  onPick={(text_size) => change({ text_size })}
                />
              </Line>
              <Line title={t("lookFont")} note={t("lookFontNote")}>
                <FontPicker
                  label={t("lookFont")}
                  fonts={fonts}
                  chosen={look.font}
                  onPick={(font) => change({ font })}
                />
              </Line>
            </Card>
          </Section>

          <Section title={t("appPicker")}>
            <Card>
              <Line title={t("lookDensity")} note={densityNote(look, t)}>
                <Choice
                  options={DENSITIES}
                  value={look.density}
                  label={t("lookDensity")}
                  disabled={look.picker_style === "compact"}
                  onPick={(density) => change({ density })}
                />
              </Line>
              <Line
                title={t("appPickerPosition")}
                note={t(placed ? "appPickerPositionNote" : "appPickerPositionWayland")}
              >
                <Choice
                  options={POSITIONS}
                  value={look.picker_position}
                  label={t("appPickerPosition")}
                  disabled={!placed}
                  onPick={(picker_position) => change({ picker_position })}
                />
              </Line>
            </Card>
          </Section>

          <div>
            <Button kind="ghost" small onClick={() => settle(invoke<Look>("appearance_reset"))}>
              {t("lookReset")}
            </Button>
          </div>
        </div>
      </div>
    </>
  );
}

function noop() {}
