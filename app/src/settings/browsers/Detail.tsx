import { useWords } from "../../i18n";
import { Switch } from "../parts";
import { GHOST } from "./parts";
import type { BrowserView } from "./types";

/// A browser's profiles each under it, each with its own switch and its own place in the picker.
export default function Profiles({
  browser,
  run,
}: Readonly<{
  browser: BrowserView;
  run: (command: string, params: Record<string, unknown>) => void;
}>) {
  const t = useWords();
  if (browser.profile_names.length < 2) return null;
  const ids = browser.profile_names.map(([id]) => id);
  const move = (at: number, step: number) => {
    const order = [...ids];
    [order[at], order[at + step]] = [order[at + step], order[at]];
    run("browsers_reorder_profiles", { id: browser.id, profiles: order });
  };
  return (
    <ul aria-label={browser.name} className="m-0 list-none p-0">
      {browser.profile_names.map(([id, name], at) => {
        const hidden = browser.hidden_profiles.includes(id);
        const row = `${browser.name} · ${name}`;
        return (
          <li
            key={id}
            className="group flex items-center gap-3 border-black/[0.08] py-1.5 pr-3.5 pl-14 not-first:border-t dark:border-white/[0.08]"
          >
            <p
              className={`min-w-0 flex-1 truncate text-sm ${hidden || browser.hidden ? "text-muted opacity-55" : "text-ink-2"}`}
            >
              {name}
            </p>
            <span className="flex shrink-0 gap-px opacity-0 transition group-hover:opacity-100 focus-within:opacity-100">
              <button
                type="button"
                aria-label={t("browserUp", { browser: row })}
                disabled={at === 0}
                onClick={() => move(at, -1)}
                className={GHOST}
              >
                ↑
              </button>
              <button
                type="button"
                aria-label={t("browserDown", { browser: row })}
                disabled={at === ids.length - 1}
                onClick={() => move(at, 1)}
                className={GHOST}
              >
                ↓
              </button>
            </span>
            <Switch
              on={!hidden}
              disabled={browser.hidden}
              label={t("browserShow", { browser: row })}
              onChange={(next) =>
                run("browsers_set_profile_hidden", { id: browser.id, profile: id, hidden: !next })
              }
            />
          </li>
        );
      })}
    </ul>
  );
}
