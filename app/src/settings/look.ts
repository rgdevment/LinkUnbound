export type Theme = "system" | "light" | "dark";
/// The serde names of `PickerStyle` in `crates/linkunbound-core/src/prefs.rs`; Tiles is `sheet`.
/// Orbit is left out for now: the core reads a saved `orbit` as the bear.
export type PickerStyle = "bear" | "classic" | "sheet" | "compact" | "keys" | "text";

/// Every style, in the order Appearance offers them.
export const STYLES: readonly PickerStyle[] = [
  "bear",
  "classic",
  "sheet",
  "compact",
  "keys",
  "text",
];
export type PickerPosition = "pointer" | "center";
export type TextSize = "small" | "normal" | "large";
export type Density = "compact" | "normal" | "comfortable";

export type Look = {
  theme: Theme;
  high_contrast: boolean;
  text_size: TextSize;
  picker_style: PickerStyle;
  density: Density;
  picker_position: PickerPosition;
  /// The English family name; `null` is the system's own.
  font: string | null;
};

/// What `fonts_list` answers: «System» first, then every family by the name the person reads.
export type Fonts = { system: string; families: { name: string; label: string }[] };

/// The picker's own measures, from `stands` in `crates/linkunbound-shell/src/measure.rs` and
/// `TextSize::zoom` in the core. A test reads both files and holds these to them.
export const ROW: Record<Density, number> = { compact: 36, normal: 45, comfortable: 54 };
export const ICON: Record<Density, number> = { compact: 20, normal: 24, comfortable: 28 };
export const CARD: Record<Density, number> = { compact: 44, normal: 52, comfortable: 60 };
export const ZOOM: Record<TextSize, number> = { small: 0.87, normal: 1, large: 1.13 };
