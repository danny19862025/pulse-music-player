// Customisation: theme, layout and keyboard shortcuts. Saved in settings.json
// (the `ui` section) and applied instantly via CSS variables.
import { api } from "./api";

// ───────────── themes ─────────────
export type Palette = { bg: string; bg2: string; panel: string; line: string; text: string; muted: string; scheme: "dark" | "light" };

export const PALETTES: Record<string, Palette & { label: string }> = {
  dark: { label: "Dark", bg: "#0b0b0f", bg2: "#13131a", panel: "rgb(255 255 255 / 0.05)", line: "rgb(255 255 255 / 0.08)", text: "#f4f4f7", muted: "#a1a1b2", scheme: "dark" },
  oled: { label: "OLED black", bg: "#000000", bg2: "#0b0b0d", panel: "rgb(255 255 255 / 0.05)", line: "rgb(255 255 255 / 0.09)", text: "#f2f2f4", muted: "#8c8c95", scheme: "dark" },
  midnight: { label: "Midnight", bg: "#070b1a", bg2: "#0d1430", panel: "rgb(120 150 255 / 0.06)", line: "rgb(140 160 255 / 0.12)", text: "#e6eaff", muted: "#8890b8", scheme: "dark" },
  slate: { label: "Slate", bg: "#1b1f27", bg2: "#232833", panel: "rgb(255 255 255 / 0.05)", line: "rgb(255 255 255 / 0.09)", text: "#e5e9f0", muted: "#97a0b3", scheme: "dark" },
  sepia: { label: "Warm", bg: "#1a1512", bg2: "#241d18", panel: "rgb(255 230 200 / 0.05)", line: "rgb(255 230 200 / 0.1)", text: "#f1e6da", muted: "#a8988a", scheme: "dark" },
  light: { label: "Light", bg: "#f5f4f1", bg2: "#ffffff", panel: "rgb(0 0 0 / 0.04)", line: "rgb(0 0 0 / 0.09)", text: "#17181c", muted: "#6b6f78", scheme: "light" },
};

export const ACCENTS = ["#ff6b4a", "#ef476f", "#f4a261", "#e9c46a", "#2ec4b6", "#1ed760", "#4cc9f0", "#4361ee", "#9d4edd", "#ff4ecd"];

export const FONTS: Record<string, string> = {
  "Segoe UI Variable": '"Segoe UI Variable", "Segoe UI", system-ui, sans-serif',
  Bahnschrift: 'Bahnschrift, "Segoe UI", sans-serif',
  "Cascadia (mono)": '"Cascadia Code", "Cascadia Mono", Consolas, monospace',
  Georgia: 'Georgia, "Times New Roman", serif',
  Verdana: "Verdana, Tahoma, sans-serif",
  "System default": "system-ui, sans-serif",
};

export type Theme = {
  palette: string;
  accent: string;
  /** Tint the accent from the current cover art. */
  accentFromArt: boolean;
  font: string;
  /** Whole-interface size, 0.8–1.4 (WebView zoom). */
  scale: number;
  radius: number;
  /** Soft glow from the cover behind the UI. */
  ambient: boolean;
  /** Each platform uses its own colour (YouTube red, Spotify green…); your accent for local music. */
  platformColors: boolean;
};

export const DEFAULT_THEME: Theme = {
  palette: "dark",
  accent: "#ff6b4a",
  accentFromArt: false,
  font: "Segoe UI Variable",
  scale: 1,
  radius: 12,
  ambient: true,
  platformColors: true,
};

// ───────────── layout ─────────────
export type Layout = { left: number; right: number; showLeft: boolean; showRight: boolean };
export type Preset = { name: string; layout: Layout; builtIn?: boolean };
export const DEFAULT_LAYOUT: Layout = { left: 230, right: 320, showLeft: true, showRight: true };
export const BUILTIN_PRESETS: Preset[] = [
  { name: "Default", layout: DEFAULT_LAYOUT, builtIn: true },
  { name: "Focus (no sidebar)", layout: { ...DEFAULT_LAYOUT, showLeft: false }, builtIn: true },
  { name: "Compact (no side panel)", layout: { ...DEFAULT_LAYOUT, showRight: false }, builtIn: true },
  { name: "Wide library", layout: { left: 200, right: 280, showLeft: true, showRight: false }, builtIn: true },
];

// ───────────── shortcuts ─────────────
export const ACTIONS = {
  togglePlay: "Play / pause",
  next: "Next track",
  previous: "Previous track",
  seekForward: "Seek forward 5 s",
  seekBack: "Seek back 5 s",
  volumeUp: "Volume up",
  volumeDown: "Volume down",
  shuffle: "Shuffle on/off",
  repeat: "Repeat mode",
  search: "Search",
  back: "Go back",
  miniPlayer: "Mini player",
  toggleSidebar: "Show/hide sidebar",
  togglePanel: "Show/hide side panel",
  preset1: "Layout preset 1",
  preset2: "Layout preset 2",
  preset3: "Layout preset 3",
  preset4: "Layout preset 4",
  settings: "Open settings",
} as const;
export type Action = keyof typeof ACTIONS;

export const DEFAULT_KEYS: Record<Action, string> = {
  togglePlay: "Space",
  next: "Ctrl+ArrowRight",
  previous: "Ctrl+ArrowLeft",
  seekForward: "ArrowRight",
  seekBack: "ArrowLeft",
  volumeUp: "Ctrl+ArrowUp",
  volumeDown: "Ctrl+ArrowDown",
  shuffle: "S",
  repeat: "R",
  search: "Ctrl+F",
  back: "Alt+ArrowLeft",
  miniPlayer: "Ctrl+M",
  toggleSidebar: "Ctrl+B",
  togglePanel: "Ctrl+J",
  preset1: "Ctrl+1",
  preset2: "Ctrl+2",
  preset3: "Ctrl+3",
  preset4: "Ctrl+4",
  settings: "Ctrl+,",
};

/** Normalise a key event to e.g. "Ctrl+Shift+K" (letters upper-case, Space named). */
export function comboOf(e: KeyboardEvent): string | null {
  const k = e.key;
  if (["Control", "Shift", "Alt", "Meta", "AltGraph"].includes(k)) return null;
  const key = k === " " ? "Space" : k.length === 1 ? k.toUpperCase() : k;
  return [e.ctrlKey && "Ctrl", e.altKey && "Alt", e.shiftKey && "Shift", e.metaKey && "Win", key].filter(Boolean).join("+");
}

/** Shortcuts that must not be taken over (they'd break typing or the OS). */
export function reservedReason(combo: string): string | null {
  if (["Ctrl+C", "Ctrl+V", "Ctrl+X", "Ctrl+A", "Ctrl+Z", "Ctrl+Y"].includes(combo)) return "used for editing text";
  if (combo === "Alt+F4") return "closes the window";
  if (combo === "Escape" || combo === "Tab" || combo === "Shift+Tab") return "used to navigate";
  return null;
}

/** Which other action already uses this combo, if any. */
export function conflictOf(keys: Record<Action, string>, action: Action, combo: string): Action | null {
  return (Object.keys(keys) as Action[]).find((a) => a !== action && keys[a] === combo) ?? null;
}

// ───────────── store ─────────────
type UiPrefs = { theme?: Partial<Theme>; layout?: Partial<Layout>; presets?: Preset[]; keys?: Partial<Record<Action, string>> };

class Prefs {
  theme = $state<Theme>({ ...DEFAULT_THEME });
  layout = $state<Layout>({ ...DEFAULT_LAYOUT });
  customPresets = $state<Preset[]>([]);
  keys = $state<Record<Action, string>>({ ...DEFAULT_KEYS });
  /** Accent extracted from the current cover (when accentFromArt is on). */
  artAccent = $state<string | null>(null);
  #raw: Record<string, unknown> = {};
  #timer: ReturnType<typeof setTimeout> | undefined;

  get presets(): Preset[] {
    return [...BUILTIN_PRESETS, ...this.customPresets];
  }

  load(ui: Record<string, unknown>) {
    this.#raw = ui ?? {};
    const p = this.#raw as UiPrefs;
    this.theme = { ...DEFAULT_THEME, ...p.theme };
    if (!PALETTES[this.theme.palette]) this.theme.palette = "dark";
    if (!FONTS[this.theme.font]) this.theme.font = DEFAULT_THEME.font;
    this.layout = { ...DEFAULT_LAYOUT, ...p.layout };
    this.customPresets = Array.isArray(p.presets) ? p.presets.filter((x) => x?.name && x.layout) : [];
    this.keys = { ...DEFAULT_KEYS, ...p.keys };
  }

  /** Save (debounced) without touching other keys in `ui`. */
  save() {
    clearTimeout(this.#timer);
    this.#timer = setTimeout(() => {
      const ui = {
        ...this.#raw,
        theme: $state.snapshot(this.theme),
        layout: $state.snapshot(this.layout),
        presets: $state.snapshot(this.customPresets),
        keys: $state.snapshot(this.keys),
      };
      this.#raw = ui;
      api.setUi(ui).catch(() => {});
    }, 300);
  }

  applyPreset(p: Preset) {
    this.layout = { ...p.layout };
    this.save();
  }

  savePreset(name: string) {
    const n = name.trim();
    if (!n) return;
    this.customPresets = [...this.customPresets.filter((p) => p.name !== n), { name: n, layout: { ...this.layout } }];
    this.save();
  }

  deletePreset(name: string) {
    this.customPresets = this.customPresets.filter((p) => p.name !== name);
    this.save();
  }

  exportTheme(): string {
    return JSON.stringify({ resonanceTheme: 1, ...$state.snapshot(this.theme) }, null, 2);
  }

  /** Import a theme file's contents. Returns an error message or null. */
  importTheme(text: string): string | null {
    try {
      const t = JSON.parse(text);
      if (t?.resonanceTheme !== 1) return "That isn't a Resonance theme file.";
      const next: Theme = { ...DEFAULT_THEME };
      if (PALETTES[t.palette]) next.palette = t.palette;
      if (typeof t.accent === "string" && /^#[0-9a-f]{6}$/i.test(t.accent)) next.accent = t.accent;
      if (FONTS[t.font]) next.font = t.font;
      if (typeof t.scale === "number") next.scale = Math.min(1.4, Math.max(0.8, t.scale));
      if (typeof t.radius === "number") next.radius = Math.min(24, Math.max(0, t.radius));
      next.accentFromArt = !!t.accentFromArt;
      next.ambient = t.ambient !== false;
      next.platformColors = t.platformColors !== false;
      this.theme = next;
      this.save();
      return null;
    } catch {
      return "That file couldn't be read as a theme.";
    }
  }
}
export const prefs = new Prefs();

// ───────────── applying the theme ─────────────
/** Mix a hex colour toward white (amt > 0) or black (amt < 0). */
export function shade(hex: string, amt: number): string {
  const n = parseInt(hex.slice(1), 16);
  const ch = [(n >> 16) & 255, (n >> 8) & 255, n & 255].map((c) => Math.round(amt >= 0 ? c + (255 - c) * amt : c * (1 + amt)));
  return "#" + ch.map((c) => c.toString(16).padStart(2, "0")).join("");
}

/** Pick readable text (black/white) for a background colour. */
export function onColor(hex: string): string {
  const n = parseInt(hex.slice(1), 16);
  const [r, g, b] = [(n >> 16) & 255, (n >> 8) & 255, n & 255].map((c) => {
    const s = c / 255;
    return s <= 0.03928 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b > 0.45 ? "#111111" : "#ffffff";
}

export function applyTheme(t: Theme, artAccent: string | null, platformAccent: string | null = null) {
  const p = PALETTES[t.palette] ?? PALETTES.dark;
  const accent = (t.accentFromArt && artAccent) || (t.platformColors && platformAccent) || t.accent;
  const s = document.documentElement.style;
  s.setProperty("--bg", p.bg);
  s.setProperty("--bg-2", p.bg2);
  s.setProperty("--panel", p.panel);
  s.setProperty("--line", p.line);
  s.setProperty("--text", p.text);
  s.setProperty("--muted", p.muted);
  s.setProperty("--accent", accent);
  s.setProperty("--accent-2", shade(accent, 0.45));
  s.setProperty("--on-accent", onColor(accent));
  s.setProperty("--font", FONTS[t.font] ?? FONTS["Segoe UI Variable"]);
  s.setProperty("--radius", `${t.radius}px`);
  s.setProperty("color-scheme", p.scheme);
  document.documentElement.dataset.scheme = p.scheme;
}

/**
 * Dominant, reasonably vivid colour of an image (for "accent from album art").
 * Returns null if the image can't be read (e.g. no CORS).
 */
export async function vividColor(url: string): Promise<string | null> {
  try {
    const img = new Image();
    img.crossOrigin = "anonymous";
    img.src = url;
    await img.decode();
    const c = document.createElement("canvas");
    c.width = c.height = 32;
    const ctx = c.getContext("2d", { willReadFrequently: true })!;
    ctx.drawImage(img, 0, 0, 32, 32);
    const d = ctx.getImageData(0, 0, 32, 32).data;
    let best = { score: -1, r: 0, g: 0, b: 0 };
    // Bucket colours; prefer saturated, mid-bright, frequent ones.
    const buckets = new Map<number, { n: number; r: number; g: number; b: number }>();
    for (let i = 0; i < d.length; i += 4) {
      const [r, g, b] = [d[i], d[i + 1], d[i + 2]];
      const key = ((r >> 5) << 6) | ((g >> 5) << 3) | (b >> 5);
      const e = buckets.get(key) ?? { n: 0, r: 0, g: 0, b: 0 };
      e.n++;
      e.r += r;
      e.g += g;
      e.b += b;
      buckets.set(key, e);
    }
    for (const e of buckets.values()) {
      const [r, g, b] = [e.r / e.n, e.g / e.n, e.b / e.n];
      const max = Math.max(r, g, b),
        min = Math.min(r, g, b);
      const sat = max === 0 ? 0 : (max - min) / max;
      const light = max / 255;
      const score = e.n * (0.2 + sat) * (light > 0.25 && light < 0.95 ? 1 : 0.15);
      if (score > best.score) best = { score, r, g, b };
    }
    if (best.score < 0) return null;
    // Lift very dark picks so the accent stays visible.
    const hex = "#" + [best.r, best.g, best.b].map((v) => Math.round(v).toString(16).padStart(2, "0")).join("");
    const lum = Math.max(best.r, best.g, best.b) / 255;
    return lum < 0.5 ? shade(hex, 0.35) : hex;
  } catch {
    return null;
  }
}
