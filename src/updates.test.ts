import { describe, expect, it } from "vitest";

import { progressPercent, updaterAvailable } from "./updates";

describe("progressPercent", () => {
  it("reports a rounded percentage once the total is known", () => {
    expect(progressPercent(0, 1000)).toBe(0);
    expect(progressPercent(253, 1000)).toBe(25);
    expect(progressPercent(999, 1000)).toBe(100);
  });

  it("clamps out-of-range progress", () => {
    expect(progressPercent(2000, 1000)).toBe(100);
    expect(progressPercent(-5, 1000)).toBe(0);
  });

  it("stays indeterminate without a usable content length", () => {
    expect(progressPercent(10, 0)).toBeNull();
    expect(progressPercent(10, Number.NaN)).toBeNull();
    expect(progressPercent(10, Number.POSITIVE_INFINITY)).toBeNull();
  });
});

describe("updaterAvailable", () => {
  it("is false outside the Tauri webview", () => {
    expect(updaterAvailable()).toBe(false);
  });

  it("is true once Tauri injects its IPC bridge", () => {
    const internals = {};
    (window as unknown as { __TAURI_INTERNALS__?: unknown }).__TAURI_INTERNALS__ = internals;
    try {
      expect(updaterAvailable()).toBe(true);
    } finally {
      delete (window as unknown as { __TAURI_INTERNALS__?: unknown }).__TAURI_INTERNALS__;
    }
  });
});
