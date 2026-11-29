/** Format a duration in seconds as m:ss or h:mm:ss. Invalid input → "0:00". */
export function formatDuration(totalSeconds: number): string {
  if (!Number.isFinite(totalSeconds) || totalSeconds < 0) return "0:00";
  const s = Math.floor(totalSeconds);
  const h = Math.floor(s / 3600);
  const m = Math.floor((s % 3600) / 60);
  const sec = String(s % 60).padStart(2, "0");
  return h > 0 ? `${h}:${String(m).padStart(2, "0")}:${sec}` : `${m}:${sec}`;
}

/** "1 h 23 min" / "45 min" for album and playlist totals. */
export function formatLong(ms: number): string {
  const mins = Math.round(ms / 60000);
  if (mins < 60) return `${mins} min`;
  return `${Math.floor(mins / 60)} h ${mins % 60} min`;
}

/** "FLAC 24/96" style label for a single track. */
export function trackFormat(t: { codec: string; bitDepth: number | null; sampleRate: number | null }): string {
  const lossless = ["FLAC", "WAV", "AIFF", "WavPack", "APE", "AAC/ALAC"].includes(t.codec);
  if (lossless && t.bitDepth && t.sampleRate) {
    const khz = t.sampleRate / 1000;
    return `${t.codec} ${t.bitDepth}/${Number.isInteger(khz) ? khz : khz.toFixed(1)}`;
  }
  return t.codec;
}

export function plural(n: number, word: string): string {
  return `${n.toLocaleString()} ${word}${n === 1 ? "" : "s"}`;
}
