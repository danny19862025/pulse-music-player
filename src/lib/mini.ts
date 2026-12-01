// Mini player: a small always-on-top window. The main window owns all playback;
// it broadcasts "now playing" to the mini window and runs the mini window's buttons.
import { invoke } from "@tauri-apps/api/core";
import { emitTo, listen } from "@tauri-apps/api/event";
import type { Theme } from "./prefs.svelte";

export type MiniState = {
  source: "local" | "server" | "spotify" | "youtube" | "apple" | "soundcloud";
  title: string | null;
  artist: string | null;
  art: string | null;
  playing: boolean;
  position: number;
  duration: number;
  theme: Theme;
  artAccent: string | null;
};

export type MiniCommand = "togglePlay" | "next" | "previous" | "showMain" | "seek";

export async function toggleMiniPlayer() {
  try {
    await invoke<boolean>("mini_toggle");
  } catch {
    /* browser preview: no windows */
  }
}

/** Main window: send the current state to the mini window (if it's open). */
export function sendMiniState(s: MiniState) {
  emitTo("mini", "mini://state", s).catch(() => {});
}

/** Main window: run the mini window's button presses. */
export function onMiniCommand(handler: (cmd: MiniCommand, arg?: number) => void) {
  return listen<{ cmd: MiniCommand; arg?: number }>("mini://command", (e) => handler(e.payload.cmd, e.payload.arg));
}
