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
// fake Spotify (fictional data)
let active: "local" | "spotify" | "apple" | "youtube" = "local";
const wa: Record<string, { open: boolean; playing: boolean; muted: boolean }> = {
  youtubeMusic: { open: false, playing: false, muted: false },
  appleMusic: { open: false, playing: false, muted: false },
};
const waKey = (src: string) => (src === "youtube" ? "youtubeMusic" : "appleMusic");
let spClientId: string | null = null;
const spBuiltIn = true;
let ytConnected = false;
// YouTube's own IFrame API demo video, reused so the real official player can be exercised.
const YT_DEMO = "M7lc1UVf-VE";
const YT_VIDEOS = ["Northern Lights (Live)", "Ocean Avenue Drive", "Paper Planes Remix"].map((title, i) => ({
  id: YT_DEMO, title, channel: "Demo Channel " + (i + 1), thumbnail: "https://i.ytimg.com/vi/" + YT_DEMO + "/hqdefault.jpg", duration: 1800 + i,
})); // simulate a build with spotify.local.json
let spConnected = false;
let spState: any = null;
const SP_DEVICE = { id: "pc", name: "THIS-PC", type: "Computer", is_active: true, is_restricted: false, volume_percent: 60, supports_volume: true };
const spArt = (h: number) => [
  {
    url:
      "data:image/svg+xml," +
      encodeURIComponent(
        "<svg xmlns='http://www.w3.org/2000/svg' width='300' height='300'><defs><linearGradient id='g' x1='0' y1='0' x2='1' y2='1'>" +
          "<stop offset='0' stop-color='hsl(" + h + " 70% 55%)'/><stop offset='1' stop-color='hsl(" + (h + 60) + " 60% 20%)'/>" +
          "</linearGradient></defs><rect width='300' height='300' fill='url(#g)'/></svg>",
      ),
    width: 300,
    height: 300,
  },
];
const SP_ALBUM = { id: "a1", name: "Neon Harbour", uri: "spotify:album:a1", images: spArt(150), artists: [{ id: "x", name: "Velvet Static", uri: null }], release_date: "2025-03-01", total_tracks: 3, external_urls: { spotify: "https://open.spotify.com/album/a1" }, tracks: null };
const SP_TRACKS = ["Midnight Ferry", "Glass Rain", "Slow Satellites"].map((name, i) => ({
  id: "t" + i, name, uri: "spotify:track:t" + i, duration_ms: 200000 + i * 17000, artists: [{ id: "x", name: "Velvet Static", uri: null }],
  album: SP_ALBUM, track_number: i + 1, explicit: i === 1, is_local: false, external_urls: { spotify: "https://open.spotify.com/track/t" + i }, type: "track",
}));
const SP_PLAYLISTS = [
  { id: "p1", name: "My Commute", uri: "spotify:playlist:p1", description: null, images: spArt(200), owner: { id: "demo", display_name: "Demo listener" }, collaborative: false, external_urls: { spotify: "https://open.spotify.com/playlist/p1" }, items: { total: 3 } },
  { id: "p2", name: "Followed Mix", uri: "spotify:playlist:p2", description: null, images: spArt(300), owner: { id: "other", display_name: "Someone else" }, collaborative: false, external_urls: { spotify: null }, items: { total: 40 } },
];
const playlists = [{ id: 1, name: "Late night", trackIds: [3, 9, 14, 22] }];

function publish() {
  snap.track = current !== null ? (tracks.find((t) => t.id === queue[current!]?.trackId) ?? null) : null;
  snap.entryId = current !== null ? queue[current].entryId : null;
  emit("player://snapshot", { ...snap });
}
function setQueue(ids: number[], start: number) {
  if (active !== "local") {
    for (const k of Object.keys(wa)) if (wa[k].open) wa[k].muted = true;
    emit("webapps://state", wa);
    if (active === "youtube") emit("youtube://pause");
    active = "local";
    if (spState) {
      spState = { ...spState, is_playing: false };
      emit("spotify://state", spState);
    }
    emit("sources://changed");
  }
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
    async (cmd, a) => {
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
        case "mini_toggle":
        case "taskbar_set_playing":
          return false;
        case "settings_set_ui":
          settings.ui = args.ui;
          return;
        case "read_text_file":
        case "write_text_file":
          return "";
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
            { id: "local", name: "Local files", available: true, configured: true, connected: true, active: active === "local" },
            { id: "spotify", name: "Spotify", available: true, configured: spBuiltIn || !!spClientId, connected: spConnected, active: active === "spotify" },
            { id: "apple", name: "Apple Music", available: true, configured: true, connected: false, active: active === "apple" },
            { id: "youtube", name: "YouTube Music", available: true, configured: true, connected: ytConnected, active: active === "youtube" },
          ];
        case "services_get":
          return { spotify: { clientId: spClientId, deviceId: null }, apple: { teamId: null, keyId: null }, youtube: { oauthClientId: null } };
        case "services_set":
          spClientId = args.services.spotify.clientId;
          emit("sources://changed");
          return;
        case "spotify_sign_in":
          await new Promise((r) => setTimeout(r, 800));
          spConnected = true;
          emit("sources://changed");
          return;
        case "spotify_disconnect":
          spConnected = false;
          emit("sources://changed");
          return;
        case "webapps_state":
          return wa;
        case "webapp_hide":
          return;
        case "webapp_show": {
          if (wa[waKey(args.source)].open) return;
          // simulate: the window opens and starts playing a moment later
          wa[waKey(args.source)] = { open: true, playing: false, muted: false };
          emit("webapps://state", wa);
          setTimeout(() => {
            wa[waKey(args.source)].playing = true;
            if (snap.state === "playing") { snap.state = "paused"; publish(); }
            for (const k of Object.keys(wa)) if (k !== waKey(args.source) && wa[k].open) wa[k].muted = true;
            active = args.source;
            emit("webapps://state", wa);
            emit("sources://changed");
          }, 600);
          return;
        }
        case "webapp_set_muted":
          wa[waKey(args.source)].muted = args.muted;
          if (!args.muted && wa[waKey(args.source)].playing) { active = args.source; emit("sources://changed"); }
          emit("webapps://state", wa);
          return;
        case "webapp_close":
        case "webapp_clear_data":
          wa[waKey(args.source)] = { open: false, playing: false, muted: false };
          emit("webapps://state", wa);
          return;
        case "youtube_client_info":
          return { builtIn: true, overridden: false };
        case "youtube_sign_in":
          await new Promise((r) => setTimeout(r, 600));
          ytConnected = true;
          emit("sources://changed");
          return;
        case "youtube_disconnect":
          ytConnected = false;
          emit("sources://changed");
          return;
        case "youtube_me":
          return "Demo listener";
        case "youtube_playlists":
          return { items: [{ id: "PLx", title: "Techno", thumbnail: YT_VIDEOS[0].thumbnail, count: 3 }, { id: "PLy", title: "Linux", thumbnail: YT_VIDEOS[0].thumbnail, count: 3 }], next: null };
        case "youtube_playlist_items":
        case "youtube_liked":
          return { items: YT_VIDEOS, next: null };
        case "youtube_search":
          return { items: YT_VIDEOS.slice(0, 2), next: null };
        case "youtube_playing":
          if (snap.state === "playing") { snap.state = "paused"; publish(); }
          if (spState?.is_playing) { spState = { ...spState, is_playing: false }; emit("spotify://state", spState); }
          active = "youtube";
          emit("sources://changed");
          return;
        case "youtube_set_client":
          return;
        case "spotify_client_id_info":
          return { builtIn: spBuiltIn, overridden: !!spClientId };
        case "spotify_me":
          return { id: "demo", display_name: "Demo listener" };
        case "spotify_playlists":
          return { items: SP_PLAYLISTS, total: SP_PLAYLISTS.length, offset: 0, limit: 50, next: null };
        case "spotify_playlist":
          return SP_PLAYLISTS.find((p) => p.id === args.id);
        case "spotify_playlist_items":
          if (args.id === "p2") throw { kind: "api", message: "forbidden" };
          return { items: SP_TRACKS.map((item) => ({ item })), total: SP_TRACKS.length, offset: 0, limit: 50, next: null };
        case "spotify_saved_albums":
          return { items: [{ album: SP_ALBUM }], total: 1, offset: 0, limit: 50, next: null };
        case "spotify_saved_tracks":
          return { items: SP_TRACKS.map((track) => ({ track })), total: SP_TRACKS.length, offset: 0, limit: 50, next: null };
        case "spotify_album":
          return { ...SP_ALBUM, tracks: { items: SP_TRACKS, total: SP_TRACKS.length, offset: 0, limit: 50, next: null } };
        case "spotify_search":
          return {
            tracks: { items: SP_TRACKS.slice(0, 2), offset: 0, limit: 10, next: null, total: 2 },
            albums: { items: [SP_ALBUM], offset: 0, limit: 10, next: null, total: 1 },
            artists: null,
            playlists: { items: [null, SP_PLAYLISTS[0]], offset: 0, limit: 10, next: null, total: 2 },
          };
        case "spotify_state":
          return spState;
        case "spotify_queue":
          return { currently_playing: spState?.item ?? null, queue: SP_TRACKS.slice(1) };
        case "spotify_devices":
          return [SP_DEVICE, { ...SP_DEVICE, id: "phone", name: "Pixel", type: "Smartphone", is_active: false }];
        case "spotify_play":
          if (snap.state === "playing") {
            snap.state = "paused";
            publish();
          }
          active = "spotify";
          spState = { device: SP_DEVICE, is_playing: true, progress_ms: 0, shuffle_state: false, repeat_state: "off", item: SP_TRACKS[(args.offset ?? 0) % SP_TRACKS.length], context: null };
          emit("sources://changed");
          emit("spotify://state", spState);
          return;
        case "spotify_toggle":
          if (spState) {
            spState = { ...spState, is_playing: !spState.is_playing };
            emit("spotify://state", spState);
          }
          return;
        case "spotify_next":
        case "spotify_previous":
        case "spotify_seek":
        case "spotify_volume":
        case "spotify_shuffle":
        case "spotify_repeat":
        case "spotify_transfer":
        case "spotify_add_to_queue":
        case "open_external":
          return;
        case "audio_devices":
          return [{ id: "spk", name: "Speakers", isDefault: true }, { id: "dac", name: "USB DAC", isDefault: false }];
        default:
          return null;
      }
    },
    { shouldMockEvents: true },
  );
}
