import { act, renderHook } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { looksLikeLink, useProbe } from "./probe";
import type { Probe, RuleView } from "./types";

const invoke = vi.fn();
vi.mock("@tauri-apps/api/core", () => ({ invoke: (...a: unknown[]) => invoke(...a) }));

const RULE: RuleView = {
  id: "host:a.test",
  browser_id: "chrome",
  profile_id: null,
  kind: "host",
  covers: "a.test",
  browser: "Google Chrome",
  profile: null,
  icon: null,
  private: false,
  source_app: null,
  resolved: true,
  profile_gone: false,
  private_gone: false,
};

const NONE: Probe = { winner: null, why: null, also: [], site: "a.test", file_type: null };
const WON: Probe = { ...NONE, winner: RULE, why: "alone" };

type Props = { link: string | null; fromApp: string; rules: RuleView[] };

function asking(first: Partial<Props> = {}) {
  const initialProps: Props = { link: "a.test", fromApp: "", rules: [RULE], ...first };
  return renderHook(({ link, fromApp, rules }: Props) => useProbe(link, fromApp, rules), {
    initialProps,
  });
}

const pass = (ms: number) => act(() => vi.advanceTimersByTimeAsync(ms));

describe("what looks like a link", () => {
  it.each([
    "https://github.com/rgment-dev",
    "github.com",
    "docs.google.com/x",
    "localhost:3000",
    "C:\\a\\b.pdf",
    "/home/a/b.pdf",
    "file:///home/a/b.pdf",
    "  github.com  ",
  ])("tests %s", (said) => {
    expect(looksLikeLink(said)).toBe(true);
  });

  it.each(["github", "google chrome", ".pdf", "https://", "", "   "])(
    "only searches «%s»",
    (said) => {
      expect(looksLikeLink(said)).toBe(false);
    },
  );
});

describe("testing a link", () => {
  beforeEach(() => {
    vi.useFakeTimers();
    invoke.mockReset();
    invoke.mockResolvedValue(WON);
  });
  afterEach(() => vi.useRealTimers());

  it("asks nothing while there is no link", async () => {
    const { result } = asking({ link: null });
    await pass(1_000);
    expect(invoke).not.toHaveBeenCalled();
    expect(result.current).toEqual({ probe: null, refusal: null });
  });

  it("asks only once the typing has paused, and with the last thing typed", async () => {
    const { rerender } = asking({ link: "git.hub" });
    await pass(150);
    rerender({ link: "github.com/x", fromApp: "", rules: [RULE] });
    await pass(150);
    expect(invoke).not.toHaveBeenCalled();
    await pass(100);
    expect(invoke.mock.calls).toEqual([["rules_probe", { url: "github.com/x", fromApp: null }]]);
  });

  it("asks again when the rules or the application change under it", async () => {
    const rules = [RULE];
    const { rerender } = asking({ rules });
    await pass(200);
    rerender({ link: "a.test", fromApp: "", rules: [RULE, RULE] });
    await pass(200);
    expect(invoke).toHaveBeenCalledTimes(2);
    rerender({ link: "a.test", fromApp: "slack", rules });
    await pass(200);
    expect(invoke).toHaveBeenLastCalledWith("rules_probe", { url: "a.test", fromApp: "slack" });
  });

  it("drops an answer that arrives after the box moved on", async () => {
    let late: (probe: Probe) => void = () => {};
    invoke
      .mockImplementationOnce(() => new Promise<Probe>((ok) => (late = ok)))
      .mockResolvedValueOnce(NONE);
    const { result, rerender } = asking();
    await pass(200);
    rerender({ link: "b.test", fromApp: "", rules: [RULE] });
    await pass(200);
    expect(result.current.probe).toEqual(NONE);
    await act(async () => late(WON));
    expect(result.current.probe).toEqual(NONE);
  });

  it("words a refusal, and forgets the answer once the link goes", async () => {
    invoke.mockRejectedValue("ruleValueNotUrl");
    const { result, rerender } = asking();
    await pass(200);
    expect(result.current.probe).toBeNull();
    expect(result.current.refusal).toMatch(/Eso no es una dirección completa/);
    rerender({ link: null, fromApp: "", rules: [RULE] });
    expect(result.current).toEqual({ probe: null, refusal: null });
  });
});
