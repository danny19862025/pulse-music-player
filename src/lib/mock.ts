// DEV ONLY: a fake backend so the UI can be developed and checked in a normal
// browser (outside Tauri). Never bundled into production builds.
// All data is fictional.
import { mockIPC, mockWindows } from "@tauri-apps/api/mocks";
import { emit } from "@tauri-apps/api/event";
import type { Album, AppSettings, Snapshot, Track } from "./api";

const ALBUMS: [string, string, number, string][] = [
  ["Harbour Lights", "The Quiet Engines", 2021, "FLAC"],
  ["Paper Satellites", "Mira Okonkwo", 2019, "FLAC"],
  ["Low Tide Radio", "Northbound Static", 2017, "MP3"],
  ["Glass Orchard", "Elan Vire", 2023, "FLAC"],
  ["Cold Brew Sessions", "Jun & The Lanterns", 2020, "Opus"],
  ["Ferrous", "Kettle Drum Union", 2016, "FLAC"],
  ["Night Market", "Saffron Lane", 2022, "AAC/ALAC"],
  ["Blue Hour Tapes", "Odile Marsh", 2018, "FLAC"],
  ["Static Bloom", "The Quiet Engines", 2024, "FLAC"],
  ["Lantern Weather", "Mira Okonkwo", 2024, "FLAC"],
];
const NAMES = ["Opening Weather", "Signal Fires", "Small Hours", "Orbit Lines", "Copper Sky", "Driftwood", "Second Sun", "Lamplight", "Undertow", "Kites Over Water"];

const tracks: Track[] = [];
const albums: Album[] = ALBUMS.map(([title, artist, year, codec], ai) => {
  const n = 6 + (ai % 5);
  const hires = codec === "FLAC" && ai % 3 === 0;
  for (let i = 0; i < n; i++) {
    tracks.push({
      id: tracks.length + 1,
      path: `D:\\Music\\${artist}\\${title}\\${i + 1}.flac`,
      title: NAMES[(i + ai) % NAMES.length],
      artist,
      albumArtist: artist,
      album: title,
      genre: null,
      year,
      trackNo: i + 1,
      discNo: 1,
      durationMs: (150 + ((ai * 37 + i * 53) % 160)) * 1000,
      sampleRate: hires ? 96000 : 44100,
      bitDepth: codec === "FLAC" ? (hires ? 24 : 16) : null,
      channels: 2,
      codec,
      artwork: null,
    });
  }
  return {
    id: ai + 1,
    title,
    artist,
    year,
    trackCount: n,
    durationMs: tracks.filter((t) => t.album === title).reduce((s, t) => s + t.durationMs, 0),
    artwork: null,
    format: codec === "FLAC" ? (hires ? "FLAC 24/96" : "FLAC 16/44.1") : codec,
  };
});

const settings: AppSettings = {
  musicFolders: ["D:\\Music"],
  audio: {
    replaygain: { mode: "album", preampDb: 0, untaggedDb: -6, preventClipping: true },
    eq: { enabled: false, gainsDb: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0], preampDb: 0 },
    crossfadeSecs: 0,
    exclusive: false,
    device: null,
  },
  volume: 0.8,
  watchFolders: true,
  ui: {},
};

let queue: { entryId: number; trackId: number }[] = [];
let current: number | null = null;
let nextEntry = 1;
const snap: Snapshot = {
  state: "stopped",
  track: null,
  entryId: null,
  position: 0,
  volume: 0.8,
  shuffle: false,
  repeat: "off",
  queueVersion: 0,
  output: { description: "Speakers (shared, 48000 Hz)", format: { rate: 48000, channels: 2 }, exclusive: false },
};
const playlists = [{ id: 1, name: "Late night", trackIds: [3, 9, 14, 22] }];

function publish() {
  snap.track = current !== null ? (tracks.find((t) => t.id === queue[current!]?.trackId) ?? null) : null;
  snap.entryId = current !== null ? queue[current].entryId : null;
  emit("player://snapshot", { ...snap });
}
function setQueue(ids: number[], start: number) {
  queue = ids.map((trackId) => ({ entryId: nextEntry++, trackId }));
  current = queue.length ? start : null;
  snap.state = "playing";
  snap.position = 0;
  emit("player://queue");
  publish();
}
setInterval(() => {
  if (snap.state !== "playing" || !snap.track) return;
  snap.position += 0.5;
  if (snap.position * 1000 >= snap.track.durationMs) {
    if (current !== null && current + 1 < queue.length) current++;
    else snap.state = "stopped";
    snap.position = 0;
    emit("player://queue");
    publish();
  }
  emit("player://position", snap.position);
}, 500);

const byIds = (ids: number[]) => ids.map((id) => tracks.find((t) => t.id === id)!).filter(Boolean);

export function installMocks() {
  mockWindows("main");
  mockIPC(
    (cmd, a) => {
      const args = (a ?? {}) as Record<string, any>;
      switch (cmd) {
        case "library_stats":
          return { tracks: tracks.length, albums: albums.length, artists: new Set(albums.map((x) => x.artist)).size, totalDurationMs: tracks.reduce((s, t) => s + t.durationMs, 0) };
        case "library_info":
          return { folders: settings.musicFolders, scanning: false, artworkDir: "", watchFolders: true };
        case "library_albums":
        case "library_recent":
          return albums;
        case "library_artists": {
          const m = new Map<string, { name: string; albumCount: number; trackCount: number }>();
          for (const al of albums) {
            const e = m.get(al.artist) ?? { name: al.artist, albumCount: 0, trackCount: 0 };
            e.albumCount++;
            e.trackCount += al.trackCount;
            m.set(al.artist, e);
          }
          return [...m.values()].sort((x, y) => x.name.localeCompare(y.name));
        }
        case "library_artist_albums":
          return albums.filter((x) => x.artist === args.name);
        case "library_album_tracks": {
          const al = albums.find((x) => x.id === args.albumId)!;
          return tracks.filter((t) => t.album === al.title);
        }
        case "library_tracks":
          return tracks.slice(args.offset, args.offset + args.limit);
        case "library_track_ids":
          return tracks.map((t) => t.id);
        case "library_search": {
          const q = String(args.query).toLowerCase().split(/\s+/);
          const hit = (s: string) => q.every((w) => s.toLowerCase().includes(w));
          const ts = tracks.filter((t) => hit(`${t.title} ${t.artist} ${t.album}`));
          return {
            tracks: ts,
            albums: albums.filter((x) => ts.some((t) => t.album === x.title)),
            artists: [...new Set(ts.map((t) => t.albumArtist))].filter((n) => q.some((w) => n.toLowerCase().includes(w))).map((name) => ({ name, albumCount: 1, trackCount: 1 })),
          };
        }
        case "player_snapshot":
          return { ...snap };
        case "player_play_tracks":
          return setQueue(args.trackIds, args.start);
        case "player_play_album": {
          const al = albums.find((x) => x.id === args.albumId)!;
          return setQueue(tracks.filter((t) => t.album === al.title).map((t) => t.id), args.start);
        }
        case "player_play_playlist":
          return setQueue(playlists.find((p) => p.id === args.playlistId)!.trackIds, args.start);
        case "player_enqueue":
          queue.push(...(args.trackIds as number[]).map((trackId) => ({ entryId: nextEntry++, trackId })));
          emit("player://queue");
          return;
        case "player_toggle":
          snap.state = snap.state === "playing" ? "paused" : snap.track ? "playing" : "stopped";
          return publish();
        case "player_next":
          if (current !== null && current + 1 < queue.length) current++;
          snap.position = 0;
          emit("player://queue");
          return publish();
        case "player_previous":
          if (current) current--;
          snap.position = 0;
          emit("player://queue");
          return publish();
        case "player_seek":
          snap.position = args.secs;
          return publish();
        case "player_set_volume":
          snap.volume = args.volume;
          return publish();
        case "player_set_shuffle":
          snap.shuffle = args.on;
          return publish();
        case "player_set_repeat":
          snap.repeat = args.mode;
          return publish();
        case "queue_get":
          return { items: queue.map((q) => ({ entryId: q.entryId, track: tracks.find((t) => t.id === q.trackId)! })), currentIndex: current };
        case "queue_jump":
          current = queue.findIndex((q) => q.entryId === args.entryId);
          snap.position = 0;
          emit("player://queue");
          return publish();
        case "queue_remove":
          queue = queue.filter((q) => !args.entryIds.includes(q.entryId));
          emit("player://queue");
          return;
        case "queue_move": {
          const [e] = queue.splice(args.from, 1);
          queue.splice(args.to, 0, e);
          emit("player://queue");
          return;
        }
        case "queue_clear":
          queue = [];
          current = null;
          snap.state = "stopped";
          emit("player://queue");
          return publish();
        case "playlists_list":
          return playlists.map((p) => ({ id: p.id, name: p.name, trackCount: p.trackIds.length, durationMs: byIds(p.trackIds).reduce((s, t) => s + t.durationMs, 0) }));
        case "playlist_tracks":
          return byIds(playlists.find((p) => p.id === args.id)?.trackIds ?? []);
        case "playlist_create": {
          const id = playlists.length + 1;
          playlists.push({ id, name: args.name, trackIds: args.trackIds ?? [] });
          return id;
        }
        case "playlist_add":
          playlists.find((p) => p.id === args.id)!.trackIds.push(...args.trackIds);
          return;
        case "playlist_set":
          playlists.find((p) => p.id === args.id)!.trackIds = args.trackIds;
          return;
        case "settings_get":
          return structuredClone(settings);
        case "settings_set_audio":
          settings.audio = args.audio;
          snap.output = args.audio.exclusive
            ? { description: "Speakers (exclusive, 24-bit / 44100 Hz)", format: { rate: 44100, channels: 2 }, exclusive: true }
            : { description: "Speakers (shared, 48000 Hz)", format: { rate: 48000, channels: 2 }, exclusive: false };
          return publish();
        case "sources_status":
          return [
            { id: "local", name: "Local files", available: true, configured: true, connected: true, active: true },
            { id: "spotify", name: "Spotify", available: false, configured: false, connected: false, active: false },
            { id: "apple", name: "Apple Music", available: false, configured: false, connected: false, active: false },
            { id: "youtube", name: "YouTube", available: false, configured: false, connected: false, active: false },
          ];
        case "audio_devices":
          return [{ id: "spk", name: "Speakers", isDefault: true }, { id: "dac", name: "USB DAC", isDefault: false }];
        default:
          return null;
      }
    },
    { shouldMockEvents: true },
  );
}
