import { describe, expect, it } from "vitest";
import { comboOf, conflictOf, DEFAULT_KEYS, onColor, reservedReason, shade } from "./prefs.svelte";

const key = (k: string, mods: Partial<KeyboardEvent> = {}) => ({ key: k, ctrlKey: false, altKey: false, shiftKey: false, metaKey: false, ...mods }) as KeyboardEvent;

describe("comboOf", () => {
  it("names keys consistently", () => {
    expect(comboOf(key(" "))).toBe("Space");
    expect(comboOf(key("k", { ctrlKey: true, shiftKey: true }))).toBe("Ctrl+Shift+K");
    expect(comboOf(key("ArrowRight", { ctrlKey: true }))).toBe("Ctrl+ArrowRight");
    expect(comboOf(key(",", { ctrlKey: true }))).toBe("Ctrl+,");
  });
  it("ignores bare modifier presses", () => {
    expect(comboOf(key("Control", { ctrlKey: true }))).toBeNull();
    expect(comboOf(key("Shift", { shiftKey: true }))).toBeNull();
  });
});

describe("shortcut rules", () => {
  it("defaults have no duplicates", () => {
    const vals = Object.values(DEFAULT_KEYS);
    expect(new Set(vals).size).toBe(vals.length);
  });
  it("detects conflicts", () => {
    expect(conflictOf(DEFAULT_KEYS, "shuffle", "Space")).toBe("togglePlay");
    expect(conflictOf(DEFAULT_KEYS, "togglePlay", "Space")).toBeNull();
  });
  it("protects editing and window keys", () => {
    expect(reservedReason("Ctrl+C")).toMatch(/editing/);
    expect(reservedReason("Alt+F4")).toBeTruthy();
    expect(reservedReason("Ctrl+K")).toBeNull();
  });
});

describe("colour helpers", () => {
  it("shades toward white and black", () => {
    expect(shade("#000000", 1)).toBe("#ffffff");
    expect(shade("#ffffff", -1)).toBe("#000000");
    expect(shade("#808080", 0)).toBe("#808080");
  });
  it("picks readable text on accents", () => {
    expect(onColor("#ffffff")).toBe("#111111");
    expect(onColor("#1ed760")).toBe("#111111");
    expect(onColor("#4361ee")).toBe("#ffffff");
    expect(onColor("#000000")).toBe("#ffffff");
  });
});
