// YouTube Music, Apple Music and SoundCloud: their official websites inside Pulse.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { SourceId } from "./api";
import { toasts } from "./state.svelte";

export type WebAppId = "youtubeMusic" | "appleMusic" | "soundcloud";
export type WebSource = "youtube" | "apple" | "soundcloud";
/** Display names of the web-app sources. */
export const WEB_NAME: Record<WebSource, string> = { youtube: "YouTube Music", apple: "Apple Music", soundcloud: "SoundCloud" };
export type WebAppState = { open: boolean; playing: boolean; muted: boolean };

export const WEBAPP_OF: Partial<Record<SourceId, WebAppId>> = { youtube: "youtubeMusic", apple: "appleMusic", soundcloud: "soundcloud" };
export const isWebApp = (s: SourceId | undefined): s is WebSource => s === "youtube" || s === "apple" || s === "soundcloud";

export const webapps = {
  state: () => invoke<Record<WebAppId, WebAppState>>("webapps_state"),
  /** Show inside the main window at the given rect (CSS px = logical px). */
  /// Rect is in CSS px; multiply by the interface zoom to get window (logical) px.
  show: (source: SourceId, r: DOMRect, zoom = 1) =>
    invoke<void>("webapp_show", {
      source,
      bounds: { x: r.x * zoom, y: r.y * zoom, width: r.width * zoom, height: r.height * zoom },
    }),
  hide: (source: SourceId) => invoke<void>("webapp_hide", { source }),
  setMuted: (source: SourceId, muted: boolean) => invoke<void>("webapp_set_muted", { source, muted }),
  close: (source: SourceId) => invoke<void>("webapp_close", { source }),
  clearData: (source: SourceId) => invoke<void>("webapp_clear_data", { source }),
};

class WebAppsState {
  s = $state<Record<WebAppId, WebAppState>>({
    youtubeMusic: { open: false, playing: false, muted: false },
    appleMusic: { open: false, playing: false, muted: false },
    soundcloud: { open: false, playing: false, muted: false },
  });
  of(source: SourceId): WebAppState {
    const id = WEBAPP_OF[source];
    return id ? this.s[id] : { open: false, playing: false, muted: false };
  }
}
export const web = new WebAppsState();

export async function wTry<T>(p: Promise<T>): Promise<T | undefined> {
  try {
    return await p;
  } catch (e) {
    toasts.show(String(e), "error", 6000);
    return undefined;
  }
}

export async function initWebApps() {
  const s = await webapps.state().catch(() => null);
  if (s) web.s = s;
  await listen<Record<WebAppId, WebAppState>>("webapps://state", (e) => {
    web.s = e.payload;
  });
}
