import { cataloguesFrom } from "../i18n";

/// Sample languages, kept out of `locales/` so they never ship: `pt-BR` (a folder like any
/// other) and `es-CL` (two keys, to read `es-CL` then `es` then `en`).
export const SAMPLES = cataloguesFrom(
  import.meta.glob(["./locales/*/meta.json", "./locales/*/app/*.json"], {
    import: "default",
    eager: true,
  }),
);
