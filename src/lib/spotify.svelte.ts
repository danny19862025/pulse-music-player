// Spotify section: typed commands + reactive state. Separate from the local library.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { sources, toasts } from "./state.svelte";

export type SpImage = { url: string; width: number | null; height: number | null };
export type SpArtist = { id: string | null; name: string; uri: string | null };
export type SpTrack = {
  id: string | null;
  name: string;
  uri: string | null;
  duration_ms: number;
  artists: SpArtist[];
  album: SpAlbum | null;
  track_number: number | null;
  explicit: boolean;
  is_local: boolean;
  external_urls: { spotify: string | null };
  type: string | null;
};
export type SpAlbum = {
  id: string | null;
  name: string;
  uri: string | null;
  images: SpImage[];
  artists: SpArtist[];
  release_date: string | null;
  total_tracks: number | null;
  external_urls: { spotify: string | null };
  tracks: SpPaging<SpTrack> | null;
};
export type SpPlaylist = {
  id: string | null;
  name: string;
  uri: string | null;
  description: string | null;
  images: SpImage[] | null;
  owner: { id: string | null; display_name: string | null };
  collaborative: boolean;
  external_urls: { spotify: string | null };
  items: { total: number | null } | null;
};
export type SpPaging<T> = { items: T[]; total: number | null; offset: number; limit: number; next: string | null };
export type SpDevice = {
  id: string | null;
  name: string;
  type: string;
  is_active: boolean;
  is_restricted: boolean;
  volume_percent: number | null;
  supports_volume: boolean;
};
export type SpState = {
  device: SpDevice | null;
  is_playing: boolean;
  progress_ms: number | null;
  shuffle_state: boolean;
  repeat_state: "off" | "track" | "context";
  item: SpTrack | null;
  context: { uri: string | null; type: string | null } | null;
};
export type SpSearch = {
  tracks: SpPaging<SpTrack> | null;
  albums: SpPaging<SpAlbum> | null;
  artists: SpPaging<{ id: string | null; name: string; uri: string | null; images: SpImage[] }> | null;
  playlists: SpPaging<SpPlaylist | null> | null;
};
export type SpError = { kind: string; message: string };

export const sp = {
  signIn: () => invoke<void>("spotify_sign_in"),
  disconnect: () => invoke<void>("spotify_disconnect"),
  me: () => invoke<{ id: string | null; display_name: string | null }>("spotify_me"),
  playlists: (offset = 0) => invoke<SpPaging<SpPlaylist>>("spotify_playlists", { offset }),
  playlist: (id: string) => invoke<SpPlaylist>("spotify_playlist", { id }),
  playlistItems: (id: string, offset = 0) =>
    invoke<SpPaging<{ item: SpTrack | null }>>("spotify_playlist_items", { id, offset }),
  savedAlbums: (offset = 0) => invoke<SpPaging<{ album: SpAlbum }>>("spotify_saved_albums", { offset }),
  savedTracks: (offset = 0) => invoke<SpPaging<{ track: SpTrack }>>("spotify_saved_tracks", { offset }),
  album: (id: string) => invoke<SpAlbum>("spotify_album", { id }),
  albumTracks: (id: string, offset = 0) => invoke<SpPaging<SpTrack>>("spotify_album_tracks", { id, offset }),
  search: (query: string, offset = 0) => invoke<SpSearch>("spotify_search", { query, offset }),
  state: () => invoke<SpState | null>("spotify_state"),
  devices: () => invoke<SpDevice[]>("spotify_devices"),
  queue: () => invoke<{ currently_playing: SpTrack | null; queue: SpTrack[] }>("spotify_queue"),
  play: (args: { contextUri?: string; uris?: string[]; offset?: number }) => invoke<void>("spotify_play", args),
  toggle: () => invoke<void>("spotify_toggle"),
  next: () => invoke<void>("spotify_next"),
  previous: () => invoke<void>("spotify_previous"),
  seek: (ms: number) => invoke<void>("spotify_seek", { ms: Math.max(0, Math.round(ms)) }),
  volume: (percent: number) => invoke<void>("spotify_volume", { percent: Math.round(percent) }),
  shuffle: (on: boolean) => invoke<void>("spotify_shuffle", { on }),
  repeat: (mode: SpState["repeat_state"]) => invoke<void>("spotify_repeat", { mode }),
  transfer: (deviceId: string, play: boolean) => invoke<void>("spotify_transfer", { deviceId, play }),
  addToQueue: (uri: string) => invoke<void>("spotify_add_to_queue", { uri }),
  open: (url: string) => invoke<void>("open_external", { url }),
  clientIdInfo: () => invoke<{ builtIn: boolean; overridden: boolean }>("spotify_client_id_info"),
};

/** Smallest image at least `min` px wide (Spotify returns several sizes). */
export function img(images: SpImage[] | null | undefined, min = 160): string | null {
  if (!images?.length) return null;
  const sorted = [...images].sort((a, b) => (a.width ?? 640) - (b.width ?? 640));
  return (sorted.find((i) => (i.width ?? 640) >= min) ?? sorted[sorted.length - 1]).url;
}

export const artists = (t: { artists: SpArtist[] }) => t.artists.map((a) => a.name).join(", ");

/** Run a Spotify command; show its message, and the device picker when no device is active. */
export async function spTry<T>(p: Promise<T>): Promise<T | undefined> {
  try {
    return await p;
  } catch (e) {
    const err = e as SpError;
    if (err?.kind === "noActiveDevice") spotify.devicePicker = true;
    if (err?.kind === "needsReauth" || err?.kind === "notConnected") sources.refresh();
    toasts.show(err?.message ?? String(e), "error", 6000);
    return undefined;
  }
}

class SpotifyState {
  state = $state<SpState | null>(null);
  /** When `state` arrived, for smooth position between polls. */
  receivedAt = $state(performance.now());
  now = $state(performance.now());
  devicePicker = $state(false);

  get position(): number {
    const base = this.state?.progress_ms ?? 0;
    const extra = this.state?.is_playing ? this.now - this.receivedAt : 0;
    return Math.min(base + extra, this.state?.item?.duration_ms ?? Infinity) / 1000;
  }

  apply(s: SpState | null) {
    this.state = s;
    this.receivedAt = performance.now();
  }
}
export const spotify = new SpotifyState();

export async function initSpotify() {
  spotify.apply(await invoke<SpState | null>("spotify_state").catch(() => null));
  await listen<SpState | null>("spotify://state", (e) => spotify.apply(e.payload));
  await listen<string>("app://info", (e) => toasts.show(e.payload));
  // Advance the displayed position between status checks (4 times a second is plenty).
  setInterval(() => (spotify.now = performance.now()), 250);
}
