// App-wide reactive state, kept in sync with the Rust core through events.
import { listen } from "@tauri-apps/api/event";
import {
  api,
  playerApi,
  setArtworkDir,
  type PlayerApi,
  type Album,
  type LibraryInfo,
  type Playlist,
  type QueueView,
  type ScanReport,
  type Snapshot,
  type SourceId,
  type SourceStatus,
  type Stats,
} from "./api";
import { platformOf, startView, type PlatformId } from "./platforms";

// ───────────── navigation ─────────────
export type SettingsTab = "equalizer" | "library" | "appearance" | "layout" | "shortcuts" | "about";
export type View =
  | { kind: "home" }
  | { kind: "albums" }
  | { kind: "artists" }
  | { kind: "artist"; name: string }
  | { kind: "album"; album: Album }
  | { kind: "tracks" }
  | { kind: "recent" }
  | { kind: "playlist"; id: number }
  | { kind: "search"; query: string }
  | { kind: "settings"; tab?: SettingsTab }
  | { kind: "source"; id: SourceId; tab?: string; q?: string }
  | { kind: "spotify-list"; list: "playlist" | "album"; id: string; title: string };

class Nav {
  // The app opens on the platform picker.
  stack = $state<View[]>([{ kind: "home" }]);
  /** The workspace you are browsing (null = the start page). Not the same as what is playing. */
  platform = $state<PlatformId | null>(null);
  get view(): View {
    return this.stack[this.stack.length - 1];
  }
  /** Top-level destinations replace the stack; drill-downs push. */
  go(v: View, root = false) {
    this.stack = root ? [v] : [...this.stack, v];
    this.#track();
  }
  back() {
    if (this.stack.length > 1) this.stack = this.stack.slice(0, -1);
    this.#track();
  }
  /** Open a workspace on its first page. */
  open(id: PlatformId) {
    this.go(startView(id), true);
  }
  home() {
    this.go({ kind: "home" }, true);
  }
  #track() {
    const p = platformOf(this.view);
    if (p !== undefined) this.platform = p;
  }
}
export const nav = new Nav();

// ───────────── toasts ─────────────
export type Toast = { id: number; text: string; kind: "info" | "error" };
class Toasts {
  list = $state<Toast[]>([]);
  #id = 0;
  show(text: string, kind: Toast["kind"] = "info", ms = 3500) {
    const id = ++this.#id;
    this.list = [...this.list.slice(-3), { id, text, kind }];
    setTimeout(() => (this.list = this.list.filter((t) => t.id !== id)), ms);
  }
}
export const toasts = new Toasts();

/** Run a command and show its error as a toast instead of failing silently. */
export async function attempt<T>(p: Promise<T>): Promise<T | undefined> {
  try {
    return await p;
  } catch (e) {
    toasts.show(String(e), "error", 6000);
    return undefined;
  }
}

// ───────────── players ─────────────
// One store per Pulse player: the local library's and your media server's.
export class Player {
  readonly cmd: PlayerApi;
  constructor(readonly source: "local" | "server") {
    this.cmd = playerApi(source === "server" ? "server" : undefined);
  }
  snap = $state<Snapshot>({
    state: "stopped",
    track: null,
    entryId: null,
    position: 0,
    volume: 0.8,
    shuffle: false,
    repeat: "off",
    queueVersion: 0,
    output: null,
  });
  position = $state(0);
  queue = $state<QueueView>({ items: [], currentIndex: null });
  /** True while the user drags the seek bar (ignore position events meanwhile). */
  scrubbing = false;

  get playing() {
    return this.snap.state === "playing";
  }
  get duration() {
    return (this.snap.track?.durationMs ?? 0) / 1000;
  }

  apply(s: Snapshot) {
    this.snap = s;
    if (!this.scrubbing) this.position = s.position;
  }

  async refreshQueue() {
    const q = await attempt(this.cmd.queue());
    if (q) this.queue = q;
  }
}
export const player = new Player("local");
export const serverPlayer = new Player("server");

// ───────────── library ─────────────
class Library {
  info = $state<LibraryInfo>({ folders: [], scanning: false, artworkDir: "", watchFolders: true });
  stats = $state<Stats>({ tracks: 0, albums: 0, artists: 0, totalDurationMs: 0 });
  albums = $state<Album[]>([]);
  playlists = $state<Playlist[]>([]);
  scan = $state<{ done: number; total: number } | null>(null);
  lastScan = $state<ScanReport | null>(null);
  /** Bumped whenever library contents change, so views can reload. */
  revision = $state(0);

  async refresh() {
    const [info, stats, albums, playlists] = await Promise.all([
      api.libraryInfo(),
      api.stats(),
      api.albums(),
      api.playlists(),
    ]);
    setArtworkDir(info.artworkDir);
    this.info = info;
    this.stats = stats;
    this.albums = albums;
    this.playlists = playlists;
    this.revision++;
  }

  async refreshPlaylists() {
    const p = await attempt(api.playlists());
    if (p) this.playlists = p;
  }
}
export const library = new Library();

// ───────────── sources (each service is separate) ─────────────
class Sources {
  list = $state<SourceStatus[]>([]);
  get(id: SourceId) {
    return this.list.find((s) => s.id === id);
  }
  async refresh() {
    const l = await attempt(api.sources());
    if (l) this.list = l;
  }
}
export const sources = new Sources();

// ───────────── startup ─────────────
export async function init() {
  await library.refresh();
  player.apply(await api.snapshot());
  await player.refreshQueue();

  await listen<Snapshot>("player://snapshot", (e) => player.apply(e.payload));
  await listen<number>("player://position", (e) => {
    if (!player.scrubbing) player.position = e.payload;
  });
  await listen("player://queue", () => player.refreshQueue());
  serverPlayer.apply(await serverPlayer.cmd.snapshot());
  await listen<Snapshot>("server://snapshot", (e) => serverPlayer.apply(e.payload));
  await listen<number>("server://position", (e) => {
    if (!serverPlayer.scrubbing) serverPlayer.position = e.payload;
  });
  await listen("server://queue", () => serverPlayer.refreshQueue());
  await sources.refresh();
  await listen("sources://changed", () => sources.refresh());
  await listen<string>("app://error", (e) => toasts.show(e.payload, "error", 6000));
  await listen<{ done: number; total: number }>("library://scan-progress", (e) => {
    library.scan = e.payload;
    library.info.scanning = true;
  });
  await listen<{ report: ScanReport }>("library://changed", async (e) => {
    library.scan = null;
    library.lastScan = e.payload.report;
    await library.refresh();
    const r = e.payload.report;
    const changes = r.added + r.updated + r.removed;
    if (changes > 0) toasts.show(`Library updated: ${r.added} added, ${r.updated} updated, ${r.removed} removed`);
    if (r.errors.length) toasts.show(`${r.errors.length} file(s) couldn't be read`, "error");
  });
}
