// Typed wrappers around the Rust commands.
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
export type SourceId = "local" | "server" | "spotify" | "apple" | "youtube" | "soundcloud";
export type SourceStatus = { id: SourceId; name: string; available: boolean; configured: boolean; connected: boolean; active: boolean };
export type ServiceSettings = {
  spotify: { clientId: string | null; deviceId: string | null };
  apple: { teamId: string | null; keyId: string | null };
  youtube: { oauthClientId: string | null };
  server?: unknown;
};

// ── My server (Jellyfin / Subsonic) ──
export type ServerKind = "jellyfin" | "subsonic";
export type ServerInfo = { kind: ServerKind | null; url: string | null; username: string | null; connected: boolean; insecure: boolean };
export type SAlbum = { id: string; title: string; artist: string; year: number | null; cover: string | null; trackCount: number; durationMs: number };
export type SArtist = { id: string; name: string; albumCount: number; cover: string | null };
export type SPlaylist = { id: string; name: string; trackCount: number; durationMs: number; cover: string | null };
export type SSearch = { artists: SArtist[]; albums: SAlbum[]; tracks: Track[] };
export type AlbumSort = "name" | "newest" | "random";
export type CmdError = { kind: string; message: string };

export const server = {
  info: () => invoke<ServerInfo>("server_info"),
  checkUrl: (url: string) => invoke<{ url: string; insecure: boolean }>("server_check_url", { url }),
  connect: (kind: ServerKind, url: string, username: string, password: string, allowInsecure: boolean) =>
    invoke<ServerInfo>("server_connect", { kind, url, username, password, allowInsecure }),
  disconnect: () => invoke<void>("server_disconnect"),
  albums: (sort: AlbumSort, offset: number, size: number) => invoke<SAlbum[]>("server_albums", { sort, offset, size }),
  album: (id: string) => invoke<{ album: SAlbum; tracks: Track[] }>("server_album", { id }),
  artists: () => invoke<SArtist[]>("server_artists"),
  artistAlbums: (id: string) => invoke<SAlbum[]>("server_artist_albums", { id }),
  search: (query: string) => invoke<SSearch>("server_search", { query }),
  playlists: () => invoke<SPlaylist[]>("server_playlists"),
  playlist: (id: string) => invoke<Track[]>("server_playlist", { id }),
};

/**
 * Player + queue commands for one of Pulse's own players: the local
 * library's (default) or your media server's. They never share a queue.
 */
export function playerApi(source?: "server") {
  const a = source ? { source } : {};
  return {
    snapshot: () => invoke<Snapshot>("player_snapshot", a),
    playTracks: (trackIds: number[], start = 0) => invoke<void>("player_play_tracks", { trackIds, start, ...a }),
    enqueue: (trackIds: number[], next: boolean) => invoke<void>("player_enqueue", { trackIds, next, ...a }),
    toggle: () => invoke<void>("player_toggle", a),
    next: () => invoke<void>("player_next", a),
    previous: () => invoke<void>("player_previous", a),
    stop: () => invoke<void>("player_stop", a),
    seek: (secs: number) => invoke<void>("player_seek", { secs, ...a }),
    setVolume: (volume: number) => invoke<void>("player_set_volume", { volume }),
    setShuffle: (on: boolean) => invoke<void>("player_set_shuffle", { on, ...a }),
    setRepeat: (mode: Repeat) => invoke<void>("player_set_repeat", { mode, ...a }),
    queue: () => invoke<QueueView>("queue_get", a),
    queueJump: (entryId: number) => invoke<void>("queue_jump", { entryId, ...a }),
    queueRemove: (entryIds: number[]) => invoke<void>("queue_remove", { entryIds, ...a }),
    queueMove: (from: number, to: number) => invoke<void>("queue_move", { from, to, ...a }),
    queueClear: () => invoke<void>("queue_clear", a),
  };
}
export type PlayerApi = ReturnType<typeof playerApi>;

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

  ...playerApi(),
  playAlbum: (albumId: number, start = 0) => invoke<void>("player_play_album", { albumId, start }),
  playPlaylist: (playlistId: number, start = 0) => invoke<void>("player_play_playlist", { playlistId, start }),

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
export function artUrl(name: string | null | undefined, size = 300): string | null {
  if (!name) return null;
  // Server covers come through Pulse's own image proxy (no credentials in the web view).
  if (name.startsWith("srv:")) return `${convertFileSrc(name.slice(4), "srvimg")}?s=${size}`;
  if (!artworkDir) return null;
  // Join with the separator the backend's own path uses (backslash on Windows, slash elsewhere).
  const sep = artworkDir.includes("\\") && !artworkDir.includes("/") ? "\\" : "/";
  return convertFileSrc(`${artworkDir}${sep}${name}`);
}

/** Stable placeholder gradient for albums without art. */
export function placeholder(seed: string): string {
  let h = 0;
  for (const c of seed) h = (h * 31 + c.charCodeAt(0)) >>> 0;
  const a = h % 360;
  const b = (a + 40 + ((h >> 8) % 80)) % 360;
  return `linear-gradient(135deg, hsl(${a} 65% 55%), hsl(${b} 55% 25%))`;
}
