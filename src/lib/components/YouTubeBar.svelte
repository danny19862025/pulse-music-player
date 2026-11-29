<!-- Player bar while YouTube is active: Resonance's controls drive YouTube's official player. -->
<script lang="ts">
  import { formatDuration } from "../format";
  import { ytPlayer } from "../youtube.svelte";

  const v = $derived(ytPlayer.current);
  const dur = $derived(ytPlayer.duration || v?.duration || 0);
  const pct = $derived(dur ? Math.min(100, (ytPlayer.position / dur) * 100) : 0);
  let bar = $state<HTMLDivElement>();
  let drag = $state<number | null>(null);
  const at = (e: PointerEvent) => {
    const r = bar!.getBoundingClientRect();
    return Math.max(0, Math.min(1, (e.clientX - r.left) / r.width)) * dur;
  };
  const nextRepeat = { off: "all", all: "one", one: "off" } as const;
</script>

<footer class="player">
  <div class="now">
    {#if v}
      {#if v.thumbnail}<img src={v.thumbnail} alt="" />{/if}
      <div class="text"><b title={v.title}>{v.title}</b><small>{v.channel}</small></div>
    {:else}
      <small class="muted">Nothing playing on YouTube</small>
    {/if}
  </div>
  <div class="center">
    <div class="ctrls">
      <button aria-label="Previous" onclick={() => ytPlayer.previous()}>⏮</button>
      <button class="play" aria-label={ytPlayer.playing ? "Pause" : "Play"} onclick={() => ytPlayer.toggle()}>{ytPlayer.playing ? "⏸" : "▶"}</button>
      <button aria-label="Next" onclick={() => ytPlayer.next()}>⏭</button>
      <button class:on={ytPlayer.repeat !== "off"} aria-label="Repeat {ytPlayer.repeat}" onclick={() => (ytPlayer.repeat = nextRepeat[ytPlayer.repeat])}>
        {ytPlayer.repeat === "one" ? "↻¹" : "↻"}
      </button>
    </div>
    <div class="seek">
      <span>{formatDuration(drag ?? ytPlayer.position)}</span>
      <div
        class="bar"
        bind:this={bar}
        role="slider"
        tabindex="0"
        aria-label="Seek"
        aria-valuemin={0}
        aria-valuemax={dur}
        aria-valuenow={ytPlayer.position}
        onpointerdown={(e) => {
          if (!v) return;
          bar!.setPointerCapture(e.pointerId);
          drag = at(e);
        }}
        onpointermove={(e) => drag !== null && (drag = at(e))}
        onpointerup={(e) => {
          if (drag === null) return;
          drag = null;
          ytPlayer.seek(at(e));
        }}
      >
        <div class="fill" style:width="{drag !== null && dur ? (drag / dur) * 100 : pct}%"></div>
      </div>
      <span>{formatDuration(dur)}</span>
    </div>
  </div>
  <div class="right">
    <span class="badge">● YouTube</span>
    <input class="vol" type="range" min="0" max="100" aria-label="YouTube volume" value={ytPlayer.volume} oninput={(e) => ytPlayer.setVolume(+e.currentTarget.value)} />
  </div>
</footer>

<style>
  .player {
    --ytc: #ff0033;
    display: grid;
    grid-template-columns: minmax(180px, 1fr) minmax(320px, 1.6fr) minmax(180px, 1fr);
    align-items: center;
    gap: 16px;
    padding: 0 16px;
    height: 100%;
    border-top: 1px solid color-mix(in srgb, var(--ytc) 40%, var(--line));
    background: color-mix(in srgb, var(--bg) 75%, transparent);
    backdrop-filter: blur(20px);
  }
  .now {
    display: flex;
    gap: 10px;
    align-items: center;
    min-width: 0;
  }
  .now img {
    width: 80px;
    height: 45px;
    object-fit: cover;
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
    color: var(--ytc);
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
    background: var(--ytc);
  }
  .right {
    display: flex;
    gap: 10px;
    justify-content: flex-end;
    align-items: center;
  }
  .badge {
    font-size: 11px;
    color: #ff4e6a;
    white-space: nowrap;
  }
  .vol {
    width: 90px;
    accent-color: var(--ytc);
  }
</style>
