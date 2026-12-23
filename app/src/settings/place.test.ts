import { describe, expect, it } from "vitest";
import { placed } from "./place";

const view = { width: 640, height: 480 };
const button = (left: number, top: number) => ({ left, top, bottom: top + 28 });

describe("a menu in the smallest window", () => {
  it("hangs under its button while it fits", () => {
    expect(placed(button(200, 100), { width: 210, height: 120 }, view)).toEqual({
      left: 200,
      top: 132,
      maxHeight: 120,
    });
  });

  it("goes over the button near the foot", () => {
    const { top, maxHeight } = placed(button(200, 440), { width: 210, height: 120 }, view);
    expect(top + maxHeight).toBe(436);
    expect(maxHeight).toBe(120);
  });

  it("is cut to the roomier side when it fits on neither", () => {
    expect(placed(button(200, 200), { width: 210, height: 300 }, view)).toMatchObject({
      top: 232,
      maxHeight: 240,
    });
    expect(placed(button(200, 260), { width: 210, height: 300 }, view)).toMatchObject({
      top: 8,
      maxHeight: 248,
    });
  });

  it("never leaves the window, wherever the button is", () => {
    for (let left = -20; left <= 640; left += 20) {
      for (let top = 0; top <= 452; top += 4) {
        for (const height of [40, 120, 300]) {
          const at = placed(button(left, top), { width: 290, height }, view);
          expect(at.left).toBeGreaterThanOrEqual(8);
          expect(at.left + 290).toBeLessThanOrEqual(632);
          expect(at.top).toBeGreaterThanOrEqual(8);
          expect(at.top + at.maxHeight).toBeLessThanOrEqual(472);
          expect(at.maxHeight).toBeGreaterThanOrEqual(Math.min(height, 200));
        }
      }
    }
  });
});
