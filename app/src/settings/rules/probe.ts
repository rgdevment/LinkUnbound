import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import { useSpoken } from "../../i18n";
import { saidPlainly } from "../../refusal";
import type { Probe, RuleView } from "./types";

const SCHEME = /^[a-z][a-z\d+.-]*:\/\/./i;
const PATH = /^([a-z]:[\\/]|\/(?!\/))./i;
const ADDRESS = /^(localhost|[\p{L}\p{N}_-]+(\.[\p{L}\p{N}_-]+)+)(:\d+)?([/?#]\S*)?$/u;

/// Whether what is typed can be tested, and not only searched for. Rust reads it and has the last
/// word: here it only has to look like a link or like the path of a file.
export function looksLikeLink(said: string): boolean {
  const text = said.trim();
  return [SCHEME, PATH, ADDRESS].some((shape) => shape.test(text));
}

export type Answer = { probe: Probe | null; refusal: string | null };

const NOTHING: Answer = { probe: null, refusal: null };

/// The resident asks the same `RuleSet`, so the answer here cannot drift from what it does.
export function useProbe(link: string | null, fromApp: string, rules: RuleView[] | null): Answer {
  const language = useSpoken();
  const [answer, setAnswer] = useState(NOTHING);

  // `rules` is a dependency on purpose: a rule added or edited changes the answer.
  useEffect(() => {
    if (!link) {
      setAnswer(NOTHING);
      return;
    }
    let current = true;
    const asking = setTimeout(() => {
      void invoke<Probe>("rules_probe", { url: link, fromApp: fromApp || null })
        .then((probe) => current && setAnswer({ probe, refusal: null }))
        .catch((err: unknown) => {
          if (current) setAnswer({ probe: null, refusal: saidPlainly(language, err) });
        });
    }, 200);
    return () => {
      current = false;
      clearTimeout(asking);
    };
  }, [link, fromApp, rules, language]);

  return link ? answer : NOTHING;
}
