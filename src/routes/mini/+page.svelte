<!-- The mini player window. Shows what the main window is playing; buttons are sent back to it. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { emitTo, listen } from "@tauri-apps/api/event";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { formatDuration } from "../../lib/format";
  import type { MiniCommand, MiniState } from "../../lib/mini";
  import { applyTheme } from "../../lib/prefs.svelte";

  let s = $state<MiniState | null>(null);
  const send = (cmd: MiniCommand, arg?: number) => emitTo("main", "mini://command", { cmd, arg });

  onMount(() => {
    const un = listen<MiniState>("mini://state", (e) => {
      s = e.payload;
      applyTheme(e.payload.theme, e.payload.artAccent);
    });
    send("showMain", -1); // ask the main window for the current state right away
    return () => void un.then((f) => f());
  });

  const pct = $derived(s && s.duration ? Math.min(100, (s.position / s.duration) * 100) : 0);
  const label = $derived(
    s ? { local: "Local", server: "My server", spotify: "Spotify", youtube: "YouTube", apple: "Apple Music", soundcloud: "SoundCloud" }[s.source] : "",
  );

  function seek(e: MouseEvent) {
    if (!s?.duration) return;
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
    send("seek", ((e.clientX - r.left) / r.width) * s.duration);
  }
</script>

<div class="mini" data-tauri-drag-region>
  <div class="art" data-tauri-drag-region style:background-image={s?.art ? `url("${s.art}")` : "none"}>
    {#if !s?.art}♫{/if}
  </div>
  <div class="body" data-tauri-drag-region>
    <div class="top" data-tauri-drag-region>
      <div class="text" data-tauri-drag-region>
        <b>{s?.title ?? "Nothing playing"}</b>
        <small>{s?.artist ?? ""}{label ? ` · ${label}` : ""}</small>
      </div>
      <div class="win">
        <button title="Show Pulse" aria-label="Show Pulse" onclick={() => send("showMain")}>⤢</button>
        <button title="Close mini player" aria-label="Close" onclick={() => getCurrentWindow().close()}>✕</button>
      </div>
    </div>
    <div class="ctrls">
      <button aria-label="Previous" onclick={() => send("previous")}>⏮</button>
      <button class="play" aria-label={s?.playing ? "Pause" : "Play"} onclick={() => send("togglePlay")}>{s?.playing ? "⏸" : "▶"}</button>
      <button aria-label="Next" onclick={() => send("next")}>⏭</button>
      <span class="time">{s ? `${formatDuration(s.position)} / ${formatDuration(s.duration)}` : ""}</span>
    </div>
    <div class="bar" role="slider" tabindex="0" aria-label="Seek" aria-valuemin={0} aria-valuemax={s?.duration ?? 0} aria-valuenow={s?.position ?? 0} onclick={seek} onkeydown={() => {}}>
      <div style:width="{pct}%"></div>
    </div>
  </div>
</div>

<style>
  :global(html),
  :global(body) {
    background: var(--bg-2);
  }
  .mini {
    display: flex;
    gap: 10px;
    height: 100vh;
    padding: 8px;
    background: var(--bg-2);
    overflow: hidden;
    user-select: none;
  }
  .art {
    width: 94px;
    flex: none;
    border-radius: 8px;
    background: var(--panel) center / cover;
    display: grid;
    place-items: center;
    font-size: 30px;
    color: var(--muted);
  }
  .body {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
  }
  .top {
    display: flex;
    gap: 6px;
  }
  .text {
    flex: 1;
    min-width: 0;
  }
  .text b,
  .text small {
    display: block;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .text small {
    color: var(--muted);
    font-size: 11.5px;
  }
  .win {
    display: flex;
    gap: 2px;
  }
  .win button {
    color: var(--muted);
    width: 22px;
    height: 22px;
    border-radius: 6px;
    font-size: 12px;
  }
  .win button:hover {
    background: var(--panel);
    color: var(--text);
  }
  .ctrls {
    display: flex;
    gap: 10px;
    align-items: center;
  }
  .ctrls button {
    color: var(--muted);
    font-size: 15px;
  }
  .ctrls button:hover {
    color: var(--text);
  }
  .play {
    width: 32px;
    height: 32px;
    border-radius: 50%;
    background: var(--text) !important;
    color: var(--bg) !important;
    font-size: 12px !important;
  }
  .time {
    margin-left: auto;
    font-size: 11px;
    color: var(--muted);
    font-variant-numeric: tabular-nums;
  }
  .bar {
    height: 4px;
    border-radius: 4px;
    background: var(--line);
    cursor: pointer;
  }
  .bar div {
    height: 100%;
    border-radius: 4px;
    background: var(--accent);
  }
</style>
