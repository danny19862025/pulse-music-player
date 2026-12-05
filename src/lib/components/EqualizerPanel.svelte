<!-- 10-band equaliser (Pulse style): on/off switch, presets, a live frequency
     curve and vertical sliders. Edits the same audio settings the engine uses. -->
<script lang="ts" module>
  export const BANDS = ["31", "62", "125", "250", "500", "1k", "2k", "4k", "8k", "16k"];
  export const PRESETS: Record<string, number[]> = {
    Flat: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    "Bass Boost": [6, 5, 4, 2, 0, 0, 0, 0, 0, 0],
    Pop: [-1, 1, 3, 4, 3, 0, -1, -1, 1, 2],
    Rock: [5, 4, 2, -1, -2, 0, 2, 3, 4, 4],
    Electronic: [5, 4, 1, 0, -2, 1, 0, 1, 4, 5],
    "Hip-Hop": [6, 5, 2, 3, -1, -1, 1, 0, 2, 3],
    Jazz: [3, 2, 1, 2, -1, -1, 0, 1, 2, 3],
    Acoustic: [4, 3, 2, 1, 1, 1, 2, 3, 3, 2],
    "Vocal Boost": [-2, -1, 0, 2, 4, 4, 3, 1, 0, -1],
    "Treble Boost": [0, 0, 0, 0, 0, 1, 3, 4, 5, 6],
    "Late Night": [2, 2, 1, 0, -1, -1, 0, -1, -2, -3],
  };
</script>

<script lang="ts">
  import type { AudioSettings } from "../api";

  let { audio, onchange }: { audio: AudioSettings; onchange: () => void } = $props();
  const eq = $derived(audio.eq);
  const blocked = $derived(audio.exclusive);

  const active = $derived(Object.keys(PRESETS).find((p) => PRESETS[p].every((g, i) => g === eq.gainsDb[i])) ?? null);

  function preset(name: string) {
    audio.eq.gainsDb = [...PRESETS[name]];
    if (name !== "Flat") audio.eq.enabled = true;
    onchange();
  }
  function reset() {
    audio.eq.gainsDb = [...PRESETS.Flat];
    audio.eq.preampDb = 0;
    onchange();
  }

  // Frequency curve: a smooth line through the ten band gains (±12 dB).
  const W = 1000;
  const H = 220;
  const y = (g: number) => H / 2 - (g / 12) * (H / 2 - 12);
  const curve = $derived.by(() => {
    const pts = eq.gainsDb.map((g, i) => [(i / (BANDS.length - 1)) * W, y(g)] as const);
    let d = `M ${pts[0][0]} ${pts[0][1]}`;
    for (let i = 0; i < pts.length - 1; i++) {
      const [p0, p1, p2, p3] = [pts[i - 1] ?? pts[i], pts[i], pts[i + 1], pts[i + 2] ?? pts[i + 1]];
      const c1 = [p1[0] + (p2[0] - p0[0]) / 6, p1[1] + (p2[1] - p0[1]) / 6];
      const c2 = [p2[0] - (p3[0] - p1[0]) / 6, p2[1] - (p3[1] - p1[1]) / 6];
      d += ` C ${c1[0]} ${c1[1]}, ${c2[0]} ${c2[1]}, ${p2[0]} ${p2[1]}`;
    }
    return { line: d, area: `${d} L ${W} ${H} L 0 ${H} Z` };
  });
  const fmt = (n: number) => `${n > 0 ? "+" : ""}${n.toFixed(1)}`;
</script>

<section class="card" class:off={!eq.enabled || blocked}>
  <div class="head">
    <label class="switch" title={eq.enabled ? "Turn the equaliser off" : "Turn the equaliser on"}>
      <input type="checkbox" bind:checked={audio.eq.enabled} onchange={onchange} disabled={blocked} />
      <span></span>
    </label>
    <div class="title">
      <b>10-Band Audio Equalizer</b>
      <small>
        {#if blocked}Unavailable in bit-perfect mode · turn it off under Library &amp; audio → Output
        {:else if eq.enabled}On · shaping {active ? `“${active}”` : "a custom curve"} for local and server music
        {:else}Bypassed · enable to shape your music{/if}
      </small>
    </div>
    <button class="ghost" onclick={reset}>Reset Flat</button>
  </div>

  <div class="presets">
    {#each Object.keys(PRESETS) as p (p)}
      <button class="chip" class:on={active === p} onclick={() => preset(p)}>{p}</button>
    {/each}
  </div>

  <div class="graph">
    <span class="lbl top">+12 dB</span><span class="lbl mid">0 dB</span><span class="lbl bot">-12 dB</span>
    <svg viewBox="0 0 {W} {H}" preserveAspectRatio="none" aria-hidden="true">
      <defs>
        <linearGradient id="eqfill" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0" stop-color="var(--accent)" stop-opacity="0.55" />
          <stop offset="1" stop-color="var(--accent)" stop-opacity="0.04" />
        </linearGradient>
      </defs>
      <line x1="0" x2={W} y1={H / 2} y2={H / 2} class="zero" />
      <line x1="0" x2={W} y1={y(6)} y2={y(6)} class="grid" />
      <line x1="0" x2={W} y1={y(-6)} y2={y(-6)} class="grid" />
      <path d={curve.area} fill="url(#eqfill)" />
      <path d={curve.line} class="line" />
    </svg>
  </div>

  <div class="sliders">
    <div class="band pre">
      <span class="val">{fmt(eq.preampDb)}</span>
      <input type="range" min="-12" max="0" step="0.5" aria-label="Headroom (pre-amp)" bind:value={audio.eq.preampDb} oninput={onchange} />
      <span class="hz">Pre</span>
    </div>
    <div class="sep"></div>
    {#each BANDS as b, i (b)}
      <div class="band">
        <span class="val">{fmt(eq.gainsDb[i])}</span>
        <input type="range" min="-12" max="12" step="0.5" aria-label="{b} Hz" bind:value={audio.eq.gainsDb[i]} oninput={onchange} />
        <span class="hz">{b}</span>
      </div>
    {/each}
  </div>
  <p class="hint">“Pre” lowers the level before the equaliser so boosted bands don't clip. Applies to your local library and your server.</p>
</section>

<style>
  .card {
    background: color-mix(in srgb, var(--bg-2) 85%, transparent);
    border: 1px solid var(--line);
    border-radius: 18px;
    padding: 20px 22px;
    display: flex;
    flex-direction: column;
    gap: 16px;
    max-width: 860px;
  }
  .head {
    display: flex;
    align-items: center;
    gap: 14px;
  }
  .title {
    flex: 1;
    display: flex;
    flex-direction: column;
  }
  .title b {
    font-size: 15px;
  }
  .title small {
    color: var(--muted);
  }
  .switch {
    position: relative;
    width: 44px;
    height: 24px;
    flex: none;
  }
  .switch input {
    opacity: 0;
    width: 100%;
    height: 100%;
    margin: 0;
    position: absolute;
    cursor: pointer;
  }
  .switch span {
    position: absolute;
    inset: 0;
    border-radius: 999px;
    background: var(--line);
    transition: background 0.18s;
    pointer-events: none;
  }
  .switch span::after {
    content: "";
    position: absolute;
    top: 3px;
    left: 3px;
    width: 18px;
    height: 18px;
    border-radius: 50%;
    background: #fff;
    transition: transform 0.18s;
  }
  .switch input:checked + span {
    background: var(--accent);
  }
  .switch input:checked + span::after {
    transform: translateX(20px);
  }
  .presets {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .chip {
    padding: 5px 13px;
    border-radius: 999px;
    border: 1px solid var(--line);
    background: var(--panel);
    font-size: 12.5px;
  }
  .chip:hover {
    border-color: color-mix(in srgb, var(--accent) 60%, transparent);
  }
  .chip.on {
    background: var(--accent);
    border-color: var(--accent);
    color: var(--on-accent, #fff);
    font-weight: 600;
  }
  .graph {
    position: relative;
    height: 120px;
    border: 1px solid var(--line);
    border-radius: 12px;
    background: rgb(0 0 0 / 0.18);
    overflow: hidden;
  }
  .graph svg {
    width: 100%;
    height: 100%;
    display: block;
  }
  .lbl {
    position: absolute;
    left: 8px;
    font-size: 10px;
    color: var(--muted);
  }
  .top {
    top: 4px;
  }
  .mid {
    top: calc(50% - 7px);
  }
  .bot {
    bottom: 4px;
  }
  .zero {
    stroke: var(--muted);
    stroke-dasharray: 6 6;
    stroke-width: 1.5;
    vector-effect: non-scaling-stroke;
  }
  .grid {
    stroke: var(--line);
    stroke-width: 1;
    vector-effect: non-scaling-stroke;
  }
  .line {
    fill: none;
    stroke: var(--accent);
    stroke-width: 2.5;
    vector-effect: non-scaling-stroke;
  }
  .off .graph,
  .off .sliders,
  .off .presets {
    opacity: 0.55;
  }
  .sliders {
    display: flex;
    justify-content: space-between;
    align-items: stretch;
    gap: 4px;
  }
  .sep {
    width: 1px;
    background: var(--line);
    margin: 0 6px;
  }
  .band {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
    flex: 1;
  }
  .val {
    font-size: 11.5px;
    font-variant-numeric: tabular-nums;
    color: var(--muted);
  }
  .hz {
    font-size: 11px;
    color: var(--muted);
  }
  .band input {
    writing-mode: vertical-lr;
    direction: rtl;
    height: 150px;
    width: 22px;
    margin: 0;
    -webkit-appearance: none;
    appearance: none;
    background: transparent;
    cursor: pointer;
  }
  .band input::-webkit-slider-runnable-track {
    width: 4px;
    border-radius: 4px;
    background: var(--line);
  }
  .band input::-webkit-slider-thumb {
    -webkit-appearance: none;
    width: 16px;
    height: 16px;
    border-radius: 50%;
    background: #fff;
    border: 3px solid var(--accent);
    margin-left: -6px;
    box-shadow: 0 0 0 4px color-mix(in srgb, var(--accent) 20%, transparent);
  }
  .pre input::-webkit-slider-thumb {
    border-color: #8b5cf6;
    box-shadow: 0 0 0 4px rgb(139 92 246 / 0.2);
  }
  .hint {
    color: var(--muted);
    font-size: 12px;
    margin: 0;
  }
</style>
