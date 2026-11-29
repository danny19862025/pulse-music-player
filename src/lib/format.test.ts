import { describe, expect, it } from "vitest";
import { formatDuration, formatLong, plural, trackFormat } from "./format";

describe("formatDuration", () => {
  it("formats minutes and seconds", () => {
    expect(formatDuration(0)).toBe("0:00");
    expect(formatDuration(65)).toBe("1:05");
    expect(formatDuration(599.9)).toBe("9:59");
  });

  it("adds hours for long tracks", () => {
    expect(formatDuration(3600)).toBe("1:00:00");
    expect(formatDuration(3725)).toBe("1:02:05");
  });

  it("treats invalid input as zero", () => {
    expect(formatDuration(-1)).toBe("0:00");
    expect(formatDuration(Number.NaN)).toBe("0:00");
    expect(formatDuration(Number.POSITIVE_INFINITY)).toBe("0:00");
  });
});

describe("formatLong", () => {
  it("uses minutes, then hours", () => {
    expect(formatLong(45 * 60000)).toBe("45 min");
    expect(formatLong(83 * 60000)).toBe("1 h 23 min");
  });
});

describe("trackFormat", () => {
  it("shows bit depth and rate for lossless only", () => {
    expect(trackFormat({ codec: "FLAC", bitDepth: 24, sampleRate: 96000 })).toBe("FLAC 24/96");
    expect(trackFormat({ codec: "FLAC", bitDepth: 16, sampleRate: 44100 })).toBe("FLAC 16/44.1");
    expect(trackFormat({ codec: "MP3", bitDepth: null, sampleRate: 44100 })).toBe("MP3");
  });
});

describe("plural", () => {
  it("handles one and many", () => {
    expect(plural(1, "track")).toBe("1 track");
    expect(plural(1200, "album")).toBe("1,200 albums");
  });
});
