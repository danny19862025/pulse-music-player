// YouTube section: official Data API (via Rust) + YouTube's official IFrame player.
// Its queue is its own: never mixed with local files or other services.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { toasts } from "./state.svelte";
import { web, webapps } from "./webapps.svelte";

export type YtVideo = { id: string; title: string; channel: string; thumbnail: string | null; duration: number };
export type YtPlaylist = { id: string; title: string; thumbnail: string | null; count: number };
export type YtPage<T> = { items: T[]; next: string | null };
type YtErr = { kind: string; message: string };

export const yt = {
  signIn: () => invoke<void>("youtube_sign_in"),
  disconnect: () => invoke<void>("youtube_disconnect"),
  me: () => invoke<string | null>("youtube_me"),
  playlists: (page?: string | null) => invoke<YtPage<YtPlaylist>>("youtube_playlists", { page }),
  playlistItems: (id: string, page?: string | null) => invoke<YtPage<YtVideo>>("youtube_playlist_items", { id, page }),
  liked: (page?: string | null) => invoke<YtPage<YtVideo>>("youtube_liked", { page }),
  search: (query: string, page?: string | null) => invoke<YtPage<YtVideo>>("youtube_search", { query, page }),
  clientInfo: () => invoke<{ builtIn: boolean; overridden: boolean }>("youtube_client_info"),
  setClient: (clientId: string | null, clientSecret: string | null) => invoke<void>("youtube_set_client", { clientId, clientSecret }),
};

export async function ytTry<T>(p: Promise<T>): Promise<T | undefined> {
  try {
    return await p;
  } catch (e) {
    toasts.show((e as YtErr)?.message ?? String(e), "error", 7000);
    return undefined;
  }
}

// ───────────── YouTube IFrame Player API (loaded once) ─────────────
declare global {
  interface Window {
    YT?: any;
    onYouTubeIframeAPIReady?: () => void;
  }
}
let apiReady: Promise<void> | null = null;
function loadApi(): Promise<void> {
  apiReady ??= new Promise((resolve, reject) => {
    if (window.YT?.Player) return resolve();
    window.onYouTubeIframeAPIReady = () => resolve();
    const s = document.createElement("script");
    s.src = "https://www.youtube.com/iframe_api";
    s.onerror = () => {
      apiReady = null;
      reject(new Error("Couldn't load YouTube's player. Check your internet connection."));
    };
    document.head.appendChild(s);
  });
  return apiReady;
}

const PLAYING = 1,
  ENDED = 0,
  PAUSED = 2;

class YouTubePlayer {
  queue = $state<YtVideo[]>([]);
  index = $state(-1);
  playing = $state(false);
  position = $state(0);
  duration = $state(0);
  volume = $state(80);
  repeat = $state<"off" | "all" | "one">("off");
  /** The YouTube player panel is on screen (YouTube is the source in use). */
  shown = $state(false);
  #autoplay = false;
  #player: any = null;
  #timer: ReturnType<typeof setInterval> | undefined;
  /** Position to resume at when the player is re-created. */
  #resumeAt = 0;

  get current(): YtVideo | null {
    return this.queue[this.index] ?? null;
  }

  /** Create the official player inside `el` (must stay visible: YouTube's rules). */
  async mount(el: HTMLElement) {
    await loadApi();
    const v = this.current;
    this.#player = new window.YT.Player(el, {
      width: "100%",
      height: "100%",
      videoId: v?.id,
      playerVars: { autoplay: this.#autoplay ? 1 : 0, playsinline: 1, rel: 0, start: Math.floor(this.#resumeAt), origin: location.origin },
      events: {
        onReady: () => {
          this.#player?.setVolume(this.volume);
          if (this.#autoplay) this.#player?.playVideo();
          this.#autoplay = false;
        },
        onStateChange: (e: { data: number }) => this.#onState(e.data),
        onError: (e: { data: number }) => this.#onError(e.data),
      },
    });
    clearInterval(this.#timer);
    this.#timer = setInterval(() => {
      if (!this.#player?.getCurrentTime) return;
      this.position = this.#player.getCurrentTime() || 0;
      this.duration = this.#player.getDuration() || this.current?.duration || 0;
    }, 250);
  }

  unmount() {
    clearInterval(this.#timer);
    this.#resumeAt = this.position;
    try {
      this.#player?.destroy();
    } catch {}
    this.#player = null;
    this.playing = false;
  }

  #onState(s: number) {
    this.playing = s === PLAYING;
    if (s === PLAYING) {
      invoke("youtube_playing"); // pauses local/Spotify via the source arbiter
      if (web.of("youtube").open && !web.of("youtube").muted) webapps.setMuted("youtube", true);
    }
    if (s === ENDED) this.#advance(true);
  }

  #onError(code: number) {
    const why = code === 101 || code === 150 ? "the owner doesn't allow playing it outside YouTube" : `error ${code}`;
    toasts.show(`Skipped “${this.current?.title ?? "video"}”: ${why}.`, "error");
    this.#advance(true);
  }

  #load(i: number, autoplay = true) {
    this.index = i;
    this.position = 0;
    this.#resumeAt = 0;
    const v = this.current;
    if (!v) return;
    if (this.#player?.loadVideoById) {
      if (autoplay) this.#player.loadVideoById(v.id);
      else this.#player.cueVideoById(v.id);
    }
  }

  /** Replace the YouTube queue and start at `start`. */
  play(videos: YtVideo[], start = 0) {
    this.queue = videos;
    this.#autoplay = !this.#player; // the panel mounts the player, then starts it
    this.shown = true;
    this.#load(start);
  }

  enqueue(v: YtVideo) {
    this.queue = [...this.queue, v];
    if (this.index < 0) this.#load(0);
  }

  #advance(auto: boolean) {
    if (auto && this.repeat === "one") return this.#load(this.index);
    const n = this.index + 1;
    if (n < this.queue.length) this.#load(n);
    else if (this.repeat === "all" && this.queue.length) this.#load(0);
    else this.playing = false;
  }

  next() {
    this.#advance(false);
  }
  previous() {
    if (this.position > 3) return this.seek(0);
    if (this.index > 0) this.#load(this.index - 1);
  }
  toggle() {
    if (!this.#player) {
      if (this.current) [this.#autoplay, this.shown] = [true, true];
      return;
    }
    if (this.playing) this.#player.pauseVideo();
    else this.#player.playVideo();
  }
  pause() {
    this.#player?.pauseVideo?.();
  }
  seek(secs: number) {
    this.#player?.seekTo?.(secs, true);
    this.position = secs;
  }
  setVolume(v: number) {
    this.volume = v;
    this.#player?.setVolume?.(v);
  }
  jump(i: number) {
    this.#load(i);
  }
}
export const ytPlayer = new YouTubePlayer();

export async function initYouTube() {
  // Another source started: pause (YouTube's rules don't allow muting a playing video to hide it).
  await listen("youtube://pause", () => {
    ytPlayer.pause();
    ytPlayer.shown = false;
  });
}

/** If the YouTube Music website tab starts playing, pause the API player (one at a time). */
export function watchWebsiteTab() {
  $effect.root(() => {
    $effect(() => {
      const w = web.of("youtube");
      if (w.playing && !w.muted) {
        ytPlayer.pause();
        ytPlayer.shown = false;
      }
    });
  });
}
