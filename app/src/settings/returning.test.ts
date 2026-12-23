import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const heard = new Map<string, () => void>();
const stopped = vi.fn();
let refused = false;

vi.mock("@tauri-apps/api/event", () => ({
  listen: (name: string, told: () => void) => {
    if (refused) return Promise.reject(new Error("no window to listen to"));
    heard.set(name, told);
    return Promise.resolve(() => stopped(name));
  },
}));

const { onReturn } = await import("./returning");

const page = () => window.dispatchEvent(new Event("focus"));
const native = (name: "focus" | "blur") => heard.get(`tauri://${name}`)?.();
const later = (ms: number) => vi.advanceTimersByTime(ms);

describe("coming back to the window", () => {
  let stop = () => {};
  const back = vi.fn();

  beforeEach(() => {
    vi.useFakeTimers();
    back.mockClear();
    stopped.mockClear();
    heard.clear();
    refused = false;
  });

  afterEach(() => {
    stop();
    vi.useRealTimers();
  });

  it("is heard from the window when the page is told nothing", () => {
    stop = onReturn(back);
    native("focus");
    expect(back).toHaveBeenCalledTimes(1);
  });

  it("counts once when both tell it, in either order", () => {
    stop = onReturn(back);
    page();
    later(100);
    native("focus");
    expect(back).toHaveBeenCalledTimes(1);

    native("blur");
    later(5000);
    native("focus");
    page();
    expect(back).toHaveBeenCalledTimes(2);
  });

  it("does not count the first click on the page as another return", () => {
    stop = onReturn(back);
    native("focus");
    later(5000);
    page();
    expect(back).toHaveBeenCalledTimes(1);
  });

  it("counts every return", () => {
    stop = onReturn(back);
    for (let time = 0; time < 3; time++) {
      native("focus");
      later(5000);
      native("blur");
      later(5000);
    }
    expect(back).toHaveBeenCalledTimes(3);
  });

  it("still hears the page when the window cannot be listened to", async () => {
    refused = true;
    stop = onReturn(back);
    page();
    later(5000);
    page();
    expect(back).toHaveBeenCalledTimes(2);
  });

  it("stops listening to both", async () => {
    onReturn(back)();
    await vi.runAllTimersAsync();
    expect(stopped.mock.calls.flat().sort()).toEqual(["tauri://blur", "tauri://focus"]);
    page();
    expect(back).not.toHaveBeenCalled();
  });
});
