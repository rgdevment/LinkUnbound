import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import { type Key, useSpoken, useWords } from "../i18n";
import { saidPlainly } from "../refusal";
import { refresh } from "../theme";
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

// Keys and Text are drawn as rows until the shell gives them their own look.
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
    <fieldset className="px-3.5 py-[11px]">
      <Text as="legend" kind="title" className="float-left mb-2.5 w-full">
        {label}
      </Text>
      {/* Three across at every width the window allows, so the six looks make two even rows. */}
      <div className="clear-left grid grid-cols-3 gap-2">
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
                className={`flex flex-col gap-1.5 rounded-card border p-1.5 transition ${
                  chosen
                    ? "border-brand bg-brand-soft ring-1 ring-brand"
                    : "cursor-pointer border-hair bg-card hover:bg-fill-h contrast:border-edge"
                }`}
              >
                <StyleThumb style={style} />
                <span className="flex flex-col px-0.5 pb-0.5">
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
      </div>
    </fieldset>
  );
}

export default function Appearance() {
  const t = useWords();
  const language = useSpoken();
  const [look, setLook] = useState<Look | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  const [previewing, setPreviewing] = useState(false);
  const [fonts, setFonts] = useState<Fonts | null>(null);
  const [placed, setPlaced] = useState(true);

  useEffect(() => {
    void invoke<Look>("appearance_get").then(setLook).catch(noop);
    void invoke<boolean>("appearance_picker_placed")
      .then((said) => setPlaced(said !== false))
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
    setPreviewing(true);
    void invoke("picker_preview").catch(noop);
  };

  // An open preview is drawn again from scratch, so a larger size or density is placed anew.
  const settle = (asked: Promise<Look>, was: Look | null) =>
    void asked
      .then((next) => {
        setLook(next);
        setProblem(null);
        refresh();
        if (previewing) preview();
      })
      .catch((e: unknown) => {
        if (was) setLook(was);
        setProblem(saidPlainly(language, e));
      });

  const change = (patch: Partial<Look>) => {
    if (!look) return;
    const next = { ...look, ...patch };
    setLook(next);
    settle(invoke<Look>("appearance_set", { appearance: next }), look);
  };

  if (!look) return <PageHead title={t("navAppearance")} />;

  return (
    <>
      <PageHead title={t("navAppearance")} />
      {problem && <Problem>{problem}</Problem>}

      <LookPreview look={look} onPreview={preview} />

      <Section title={t("appTheme")}>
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
        </Card>
      </Section>

      <Section title={t("lookText")}>
        <Card>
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
          <StyleCards
            value={look.picker_style}
            onPick={(picker_style) => change({ picker_style })}
          />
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
        <Button small onClick={() => settle(invoke<Look>("appearance_reset"), look)}>
          {t("lookReset")}
        </Button>
      </div>
    </>
  );
}

function noop() {}
