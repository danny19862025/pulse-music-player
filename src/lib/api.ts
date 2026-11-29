// Typed wrappers around the Rust commands. Local library only.
import { convertFileSrc, invoke } from "@tauri-apps/api/core";

export type TrackMeta = {
  path: string;
  title: string;
  artist: string;
  albumArtist: string;
  album: string;
  genre: string | null;
  year: number | null;
  trackNo: number | null;
  discNo: number | null;
  durationMs: number;
  sampleRate: number | null;
  bitDepth: number | null;
  channels: number | null;
  codec: string;
  artwork: string | null;
};
export type Track = TrackMeta & { id: number };
export type Album = {
  id: number;
  title: string;
  artist: string;
  year: number | null;
  trackCount: number;
  durationMs: number;
  artwork: string | null;
  format: string;
};
export type Artist = { name: string; albumCount: number; trackCount: number };
export type Stats = { tracks: number; albums: number; artists: number; totalDurationMs: number };
export type SearchResults = { tracks: Track[]; albums: Album[]; artists: Artist[] };
export type Playlist = { id: number; name: string; trackCount: number; durationMs: number };
export type PlaybackState = "stopped" | "playing" | "paused";
export type Repeat = "off" | "all" | "one";
export type OutputInfo = { description: string; format: { rate: number; channels: number }; exclusive: boolean };
export type Snapshot = {
  state: PlaybackState;
  track: Track | null;
  entryId: number | null;
  position: number;
  volume: number;
  shuffle: boolean;
  repeat: Repeat;
  queueVersion: number;
  output: OutputInfo | null;
};
export type QueueView = { items: { entryId: number; track: Track }[]; currentIndex: number | null };
export type LibraryInfo = { folders: string[]; scanning: boolean; artworkDir: string; watchFolders: boolean };
export type ScanReport = {
  added: number;
  updated: number;
  removed: number;
  unchanged: number;
  errors: [string, string][];
  durationMs: number;
};
export type ReplayGainMode = "off" | "track" | "album";
export type AudioSettings = {
  replaygain: { mode: ReplayGainMode; preampDb: number; untaggedDb: number; preventClipping: boolean };
  eq: { enabled: boolean; gainsDb: number[]; preampDb: number };
  crossfadeSecs: number;
  exclusive: boolean;
  device: string | null;
};
export type AppSettings = {
  musicFolders: string[];
  audio: AudioSettings;
  volume: number;
  watchFolders: boolean;
  ui: Record<string, unknown>;
};
export type DeviceInfo = { id: string; name: string; isDefault: boolean };
export type ImportReport = { playlistId: number; matched: number; missing: string[] };
export type SourceId = "local" | "spotify" | "apple" | "youtube";
export type SourceStatus = { id: SourceId; name: string; available: boolean; configured: boolean; connected: boolean; active: boolean };
export type ServiceSettings = {
  spotify: { clientId: string | null; deviceId: string | null };
  apple: { teamId: string | null; keyId: string | null };
  youtube: { oauthClientId: string | null };
};

export const api = {
  stats: () => invoke<Stats>("library_stats"),
  albums: () => invoke<Album[]>("library_albums"),
  recent: (limit: number) => invoke<Album[]>("library_recent", { limit }),
  artists: () => invoke<Artist[]>("library_artists"),
  artistAlbums: (name: string) => invoke<Album[]>("library_artist_albums", { name }),
  albumTracks: (albumId: number) => invoke<Track[]>("library_album_tracks", { albumId }),
  tracks: (limit: number, offset: number) => invoke<Track[]>("library_tracks", { limit, offset }),
  trackIds: () => invoke<number[]>("library_track_ids"),
  search: (query: string) => invoke<SearchResults>("library_search", { query }),
  libraryInfo: () => invoke<LibraryInfo>("library_info"),
  addFolder: (path: string) => invoke<void>("library_add_folder", { path }),
  removeFolder: (path: string) => invoke<number>("library_remove_folder", { path }),
  rescan: () => invoke<void>("library_rescan"),
  setWatch: (enabled: boolean) => invoke<void>("library_set_watch", { enabled }),

  snapshot: () => invoke<Snapshot>("player_snapshot"),
  playTracks: (trackIds: number[], start = 0) => invoke<void>("player_play_tracks", { trackIds, start }),
  playAlbum: (albumId: number, start = 0) => invoke<void>("player_play_album", { albumId, start }),
  playPlaylist: (playlistId: number, start = 0) => invoke<void>("player_play_playlist", { playlistId, start }),
  enqueue: (trackIds: number[], next: boolean) => invoke<void>("player_enqueue", { trackIds, next }),
  toggle: () => invoke<void>("player_toggle"),
  next: () => invoke<void>("player_next"),
  previous: () => invoke<void>("player_previous"),
  stop: () => invoke<void>("player_stop"),
  seek: (secs: number) => invoke<void>("player_seek", { secs }),
  setVolume: (volume: number) => invoke<void>("player_set_volume", { volume }),
  setShuffle: (on: boolean) => invoke<void>("player_set_shuffle", { on }),
  setRepeat: (mode: Repeat) => invoke<void>("player_set_repeat", { mode }),

  queue: () => invoke<QueueView>("queue_get"),
  queueJump: (entryId: number) => invoke<void>("queue_jump", { entryId }),
  queueRemove: (entryIds: number[]) => invoke<void>("queue_remove", { entryIds }),
  queueMove: (from: number, to: number) => invoke<void>("queue_move", { from, to }),
  queueClear: () => invoke<void>("queue_clear"),

  playlists: () => invoke<Playlist[]>("playlists_list"),
  playlistCreate: (name: string, trackIds?: number[]) => invoke<number>("playlist_create", { name, trackIds }),
  playlistRename: (id: number, name: string) => invoke<void>("playlist_rename", { id, name }),
  playlistDelete: (id: number) => invoke<void>("playlist_delete", { id }),
  playlistTracks: (id: number) => invoke<Track[]>("playlist_tracks", { id }),
  playlistAdd: (id: number, trackIds: number[]) => invoke<void>("playlist_add", { id, trackIds }),
  playlistSet: (id: number, trackIds: number[]) => invoke<void>("playlist_set", { id, trackIds }),
  playlistImport: (path: string) => invoke<ImportReport>("playlist_import", { path }),
  playlistExport: (id: number, path: string) => invoke<number>("playlist_export", { id, path }),

  settings: () => invoke<AppSettings>("settings_get"),
  setAudio: (audio: AudioSettings) => invoke<void>("settings_set_audio", { audio }),
  setUi: (ui: Record<string, unknown>) => invoke<void>("settings_set_ui", { ui }),
  devices: () => invoke<DeviceInfo[]>("audio_devices"),

  sources: () => invoke<SourceStatus[]>("sources_status"),
  services: () => invoke<ServiceSettings>("services_get"),
  setServices: (services: ServiceSettings) => invoke<void>("services_set", { services }),
  setSourceSecret: (source: SourceId, key: string, value: string) =>
    invoke<void>("source_set_secret", { source, key, value }),
  disconnectSource: (source: SourceId) => invoke<void>("source_disconnect", { source }),
};

let artworkDir = "";
export function setArtworkDir(dir: string) {
  artworkDir = dir;
}
/** URL for a cached cover image (served by Tauri's asset protocol, scoped to the cache). */
export function artUrl(name: string | null | undefined): string | null {
  if (!name || !artworkDir) return null;
  return convertFileSrc(`${artworkDir}\\${name}`);
}

/** Stable placeholder gradient for albums without art. */
export function placeholder(seed: string): string {
  let h = 0;
  for (const c of seed) h = (h * 31 + c.charCodeAt(0)) >>> 0;
  const a = h % 360;
  const b = (a + 40 + ((h >> 8) % 80)) % 360;
  return `linear-gradient(135deg, hsl(${a} 65% 55%), hsl(${b} 55% 25%))`;
}
