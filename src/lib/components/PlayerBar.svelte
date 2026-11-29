<script lang="ts">
  import { type Repeat } from "../api";
  import { formatDuration, trackFormat } from "../format";
  import { library, nav, player as localPlayer, type Player } from "../state.svelte";
  import Cover from "./Cover.svelte";

  let { p = localPlayer }: { p?: Player } = $props();
  const player = $derived(p);
  const t = $derived(player.snap.track);
  const exclusive = $derived(player.snap.output?.exclusive ?? false);
  const pct = $derived(player.duration ? Math.min(100, (player.position / player.duration) * 100) : 0);

  let volTimer: ReturnType<typeof setTimeout>;
  function setVolume(v: number) {
    player.snap.volume = v;
    clearTimeout(volTimer);
    volTimer = setTimeout(() => player.cmd.setVolume(v), 60);
  }

  // Seek bar: preview while dragging, seek on release.
  let bar = $state<HTMLDivElement>();
  function seekAt(e: PointerEvent) {
    if (!bar || !player.duration) return 0;
    const r = bar.getBoundingClientRect();
    return Math.max(0, Math.min(1, (e.clientX - r.left) / r.width)) * player.duration;
  }
  function down(e: PointerEvent) {
    if (!t) return;
    player.scrubbing = true;
    bar!.setPointerCapture(e.pointerId);
    player.position = seekAt(e);
  }
  function move(e: PointerEvent) {
    if (player.scrubbing) player.position = seekAt(e);
  }
  function up(e: PointerEvent) {
    if (!player.scrubbing) return;
    player.scrubbing = false;
    player.cmd.seek(seekAt(e));
  }

  function goAlbum() {
    if (player.source === "server") return nav.go({ kind: "source", id: "server" }, true);
    const album = t && library.albums.find((a) => a.title === t.album && a.artist === t.albumArtist);
    if (album) nav.go({ kind: "album", album });
  }

  const nextRepeat: Record<Repeat, Repeat> = { off: "all", all: "one", one: "off" };
</script>

<footer class="player">
  <div class="now">
    {#if t}
      <button class="thumb" aria-label="Show album" onclick={goAlbum}>
        <Cover art={t.artwork} seed={t.albumArtist + t.album} size="52px" radius="8px" />
      </button>
      <div class="text">
        <b title={t.title}>{t.title}</b>
        <small title={t.artist}>{t.artist}</small>
      </div>
    {/if}
  </div>

  <div class="center">
    <div class="ctrls">
      <button class:on={player.snap.shuffle} title="Shuffle (S)" aria-label="Shuffle" onclick={() => player.cmd.setShuffle(!player.snap.shuffle)}>⤨</button>
      <button title="Previous (Ctrl+←)" aria-label="Previous" onclick={() => player.cmd.previous()}>⏮</button>
      <button class="play" title="Play/Pause (Space)" aria-label={player.playing ? "Pause" : "Play"} onclick={() => player.cmd.toggle()}>
        {player.playing ? "⏸" : "▶"}
      </button>
      <button title="Next (Ctrl+→)" aria-label="Next" onclick={() => player.cmd.next()}>⏭</button>
      <button
        class:on={player.snap.repeat !== "off"}
        title="Repeat: {player.snap.repeat} (R)"
        aria-label="Repeat {player.snap.repeat}"
        onclick={() => player.cmd.setRepeat(nextRepeat[player.snap.repeat])}
      >
        {player.snap.repeat === "one" ? "↻¹" : "↻"}
      </button>
    </div>
    <div class="seek">
      <span>{formatDuration(player.position)}</span>
      <div
        class="bar"
        class:disabled={!t}
        bind:this={bar}
        role="slider"
        tabindex="0"
        aria-label="Seek"
        aria-valuemin={0}
        aria-valuemax={player.duration}
        aria-valuenow={player.position}
        onpointerdown={down}
        onpointermove={move}
        onpointerup={up}
        onkeydown={(e) => {
          if (e.key === "ArrowRight") player.cmd.seek(player.position + 5);
          if (e.key === "ArrowLeft") player.cmd.seek(player.position - 5);
        }}
      >
        <div class="fill" style:width="{pct}%"></div>
        <div class="knob" style:left="{pct}%"></div>
      </div>
      <span>{formatDuration(player.duration)}</span>
    </div>
  </div>

  <div class="right">
    {#if t}<span class="pill" title="Source format">{trackFormat(t)}</span>{/if}
    {#if player.snap.output}
      <span class="pill" class:on={exclusive} title={player.snap.output.description}>
        {exclusive ? "BIT-PERFECT" : `${player.snap.output.format.rate / 1000} kHz`}
      </span>
    {/if}
    <button class="pill" title="Audio settings" onclick={() => nav.go({ kind: "settings" }, true)}>EQ</button>
    <input
      class="vol"
      type="range"
      min="0"
      max="1"
      step="0.01"
      aria-label="Volume"
      title={exclusive ? "Volume is fixed at 100% in bit-perfect mode — use your DAC/amp volume" : "Volume"}
      disabled={exclusive}
      value={player.snap.volume}
      oninput={(e) => setVolume(+e.currentTarget.value)}
    />
  </div>
</footer>

<style>
  .player {
    display: grid;
    grid-template-columns: minmax(180px, 1fr) minmax(320px, 1.6fr) minmax(180px, 1fr);
    align-items: center;
    gap: 16px;
    padding: 0 16px;
    height: 100%;
    border-top: 1px solid var(--line);
    background: color-mix(in srgb, var(--bg) 75%, transparent);
    backdrop-filter: blur(20px);
  }
  .now {
    display: flex;
    gap: 10px;
    align-items: center;
    min-width: 0;
  }
  .thumb {
    flex: none;
  }
  .text {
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
  }
  .center {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
  }
  .ctrls {
    display: flex;
    gap: 14px;
    align-items: center;
  }
  .ctrls button {
    font-size: 16px;
    color: var(--muted);
    min-width: 24px;
  }
  .ctrls button:hover {
    color: var(--text);
  }
  .ctrls button.on {
    color: var(--accent);
  }
  .play {
    width: 38px;
    height: 38px;
    border-radius: 50%;
    background: var(--text) !important;
    color: var(--bg) !important;
    font-size: 14px !important;
  }
  .seek {
    display: flex;
    gap: 10px;
    align-items: center;
    width: 100%;
    max-width: 620px;
    font-size: 11.5px;
    color: var(--muted);
    font-variant-numeric: tabular-nums;
  }
  .bar {
    flex: 1;
    height: 16px;
    position: relative;
    cursor: pointer;
    touch-action: none;
  }
  .bar::before {
    content: "";
    position: absolute;
    left: 0;
    right: 0;
    top: 6px;
    height: 4px;
    border-radius: 4px;
    background: var(--line);
  }
  .bar .fill {
    position: absolute;
    left: 0;
    top: 6px;
    height: 4px;
    border-radius: 4px;
    background: var(--accent);
  }
  .knob {
    position: absolute;
    top: 3px;
    width: 10px;
    height: 10px;
    margin-left: -5px;
    border-radius: 50%;
    background: var(--text);
    opacity: 0;
    transition: opacity 0.15s;
  }
  .bar:hover .knob {
    opacity: 1;
  }
  .bar.disabled {
    pointer-events: none;
  }
  .right {
    display: flex;
    gap: 8px;
    justify-content: flex-end;
    align-items: center;
  }
  .pill {
    font-size: 10.5px;
    padding: 3px 7px;
    border-radius: 6px;
    border: 1px solid var(--line);
    color: var(--muted);
    white-space: nowrap;
  }
  .pill.on {
    border-color: var(--accent);
    color: var(--accent);
  }
  .vol {
    width: 96px;
  }
  .vol:disabled {
    opacity: 0.4;
  }
</style>
