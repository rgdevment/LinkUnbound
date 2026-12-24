import { invoke } from "@tauri-apps/api/core";
import { openUrl } from "@tauri-apps/plugin-opener";
import { useWords } from "../i18n";
import { Button, Card, Text } from "./parts";

const REPO = "https://github.com/rgment-dev/LinkUnbound";
const RATING = "ms-windows-store://review/?ProductId=9N9F7C8Q43KC";

/// A copy the Store sold is asked for the rating instead of the star: the rating is what decides
/// whether anybody searching the Store ever sees this, and the star does nothing there.
export default function Star({ store, onSettled }: { store: boolean; onSettled: () => void }) {
  const t = useWords();

  const settle = (open: boolean) => {
    onSettled();
    void invoke("star_done").catch(noop);
    if (open) void openUrl(store ? RATING : REPO).catch(noop);
  };

  return (
    <div role="status">
      <Card>
        <div className="flex items-start gap-3 px-3.5 py-3">
          <svg
            viewBox="0 0 16 16"
            aria-hidden="true"
            className="mt-px h-[15px] w-[15px] shrink-0 text-caution"
          >
            <path
              fill="currentColor"
              d="M8 1.2l2.1 4.3 4.7.7-3.4 3.3.8 4.7L8 12l-4.2 2.2.8-4.7L1.2 6.2l4.7-.7L8 1.2z"
            />
          </svg>
          <div className="min-w-0 flex-1">
            <Text kind="title">{t("starThanks")}</Text>
            <Text kind="text" className="mt-0.5 leading-relaxed">
              {t("starWhy")}
            </Text>
            <div className="mt-2.5 flex flex-wrap gap-2">
              <Button kind="primary" small onClick={() => settle(true)}>
                {t(store ? "aboutRate" : "starGo")}
              </Button>
              <Button small onClick={onSettled}>
                {t("starLater")}
              </Button>
              <Button kind="ghost" small onClick={() => settle(false)}>
                {t("starNo")}
              </Button>
            </div>
          </div>
        </div>
      </Card>
    </div>
  );
}

function noop() {}
