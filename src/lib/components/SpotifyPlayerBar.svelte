<!-- Player bar while Spotify is the active source: controls the Spotify app remotely. -->
<script lang="ts">
  import { formatDuration } from "../format";
  import { artists, img, sp, spTry, spotify } from "../spotify.svelte";

  const st = $derived(spotify.state);
  const t = $derived(st?.item ?? null);
  const dur = $derived((t?.duration_ms ?? 0) / 1000);
  const pct = $derived(dur ? Math.min(100, (spotify.position / dur) * 100) : 0);
  const canVolume = $derived(st?.device?.supports_volume ?? false);

  let bar = $state<HTMLDivElement>();
  let drag = $state<number | null>(null);
  const at = (e: PointerEvent) => {
    const r = bar!.getBoundingClientRect();
    return Math.max(0, Math.min(1, (e.clientX - r.left) / r.width)) * dur;
  };

  let volTimer: ReturnType<typeof setTimeout>;
  let vol = $state<number | null>(null);
  function setVol(v: number) {
    vol = v;
    clearTimeout(volTimer);
    volTimer = setTimeout(() => spTry(sp.volume(v)), 200); // Spotify rate-limits rapid changes
  }
  const nextRepeat = { off: "context", context: "track", track: "off" } as const;
</script>

<footer class="player">
  <div class="now">
    {#if t}
      {#if img(t.album?.images, 64)}<img class="thumb" src={img(t.album?.images, 64)} alt="" />{/if}
      <div class="text">
        <b title={t.name}>{t.name}</b>
        <small>{artists(t)}</small>
      </div>
    {:else}
      <small class="muted">Nothing playing on Spotify</small>
    {/if}
  </div>

  <div class="center">
    <div class="ctrls">
      <button class:on={st?.shuffle_state} aria-label="Shuffle" onclick={() => spTry(sp.shuffle(!st?.shuffle_state))}>⤨</button>
      <button aria-label="Previous" onclick={() => spTry(sp.previous())}>⏮</button>
      <button class="play" aria-label={st?.is_playing ? "Pause" : "Play"} onclick={() => spTry(sp.toggle())}>
        {st?.is_playing ? "⏸" : "▶"}
      </button>
      <button aria-label="Next" onclick={() => spTry(sp.next())}>⏭</button>
      <button
        class:on={st && st.repeat_state !== "off"}
        aria-label="Repeat {st?.repeat_state ?? 'off'}"
        onclick={() => spTry(sp.repeat(nextRepeat[st?.repeat_state ?? "off"]))}
      >
        {st?.repeat_state === "track" ? "↻¹" : "↻"}
      </button>
    </div>
    <div class="seek">
      <span>{formatDuration(drag ?? spotify.position)}</span>
      <div
        class="bar"
        bind:this={bar}
        role="slider"
        tabindex="0"
        aria-label="Seek"
        aria-valuemin={0}
        aria-valuemax={dur}
        aria-valuenow={spotify.position}
        onpointerdown={(e) => {
          if (!t) return;
          bar!.setPointerCapture(e.pointerId);
          drag = at(e);
        }}
        onpointermove={(e) => drag !== null && (drag = at(e))}
        onpointerup={(e) => {
          if (drag === null) return;
          const s = at(e);
          drag = null;
          spotify.apply(st ? { ...st, progress_ms: s * 1000 } : st);
          spTry(sp.seek(s * 1000));
        }}
      >
        <div class="fill" style:width="{drag !== null ? (drag / dur) * 100 : pct}%"></div>
      </div>
      <span>{formatDuration(dur)}</span>
    </div>
  </div>

  <div class="right">
    <span class="badge">● Spotify</span>
    <button class="pill" title="Choose device" onclick={() => (spotify.devicePicker = true)}>
      🔈 {st?.device?.name ?? "No device"}
    </button>
    <input
      class="vol"
      type="range"
      min="0"
      max="100"
      aria-label="Spotify volume"
      disabled={!canVolume}
      title={canVolume ? "Spotify volume" : "This device doesn't allow remote volume"}
      value={vol ?? st?.device?.volume_percent ?? 50}
      oninput={(e) => setVol(+e.currentTarget.value)}
    />
  </div>
</footer>

<style>
  .player {
    --spotify: #1ed760;
    display: grid;
    grid-template-columns: minmax(180px, 1fr) minmax(320px, 1.6fr) minmax(180px, 1fr);
    align-items: center;
    gap: 16px;
    padding: 0 16px;
    height: 100%;
    border-top: 1px solid color-mix(in srgb, var(--spotify) 35%, var(--line));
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
    width: 52px;
    height: 52px;
    border-radius: 6px;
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
    color: var(--spotify);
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
    inset: 6px 0;
    border-radius: 4px;
    background: var(--line);
  }
  .bar .fill {
    position: absolute;
    left: 0;
    top: 6px;
    height: 4px;
    border-radius: 4px;
    background: var(--spotify);
  }
  .right {
    display: flex;
    gap: 8px;
    justify-content: flex-end;
    align-items: center;
    min-width: 0;
  }
  .badge {
    font-size: 11px;
    color: var(--spotify);
    white-space: nowrap;
  }
  .pill {
    font-size: 11px;
    padding: 3px 8px;
    border-radius: 6px;
    border: 1px solid var(--line);
    color: var(--muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    max-width: 160px;
  }
  .vol {
    width: 90px;
    accent-color: var(--spotify);
  }
</style>
