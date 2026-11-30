<!-- Appearance: theme, accent, font, size, corners, background glow. Changes apply instantly. -->
<script lang="ts">
  import { open, save } from "@tauri-apps/plugin-dialog";
  import { invoke } from "@tauri-apps/api/core";
  import { ACCENTS, DEFAULT_THEME, FONTS, PALETTES, prefs } from "../prefs.svelte";
  import { toasts } from "../state.svelte";

  const t = $derived(prefs.theme);
  const set = (patch: Partial<typeof prefs.theme>) => {
    prefs.theme = { ...prefs.theme, ...patch };
    prefs.save();
  };

  async function exportTheme() {
    const path = await save({ defaultPath: "my-theme.resonance-theme.json", filters: [{ name: "Resonance theme", extensions: ["json"] }] });
    if (!path) return;
    await invoke("write_text_file", { path, contents: prefs.exportTheme() })
      .then(() => toasts.show("Theme exported"))
      .catch((e) => toasts.show(String(e), "error"));
  }
  async function importTheme() {
    const path = await open({ multiple: false, filters: [{ name: "Resonance theme", extensions: ["json"] }] });
    if (typeof path !== "string") return;
    const text = await invoke<string>("read_text_file", { path }).catch((e) => (toasts.show(String(e), "error"), null));
    if (text === null) return;
    const err = prefs.importTheme(text);
    toasts.show(err ?? "Theme imported", err ? "error" : "info");
  }
</script>

<section>
  <h2>Theme</h2>
  <div class="palettes">
    {#each Object.entries(PALETTES) as [key, p] (key)}
      <button class="pal" class:on={t.palette === key} onclick={() => set({ palette: key })} style:background={p.bg} style:color={p.text}>
        <span class="swatch" style:background={p.bg2}></span>
        <span class="dot" style:background={t.accent}></span>
        {p.label}
      </button>
    {/each}
  </div>
</section>

<section>
  <h2>Accent colour</h2>
  <div class="accents">
    {#each ACCENTS as a (a)}
      <button class="acc" class:on={!t.accentFromArt && t.accent === a} style:background={a} aria-label="Accent {a}" onclick={() => set({ accent: a, accentFromArt: false })}></button>
    {/each}
    <label class="custom" title="Custom colour">
      <input type="color" value={t.accent} oninput={(e) => set({ accent: e.currentTarget.value, accentFromArt: false })} />
      Custom…
    </label>
  </div>
  <label class="check">
    <input type="checkbox" checked={t.accentFromArt} onchange={(e) => set({ accentFromArt: e.currentTarget.checked })} />
    Take the accent from the current album art
  </label>
  <label class="check">
    <input type="checkbox" checked={t.platformColors} onchange={(e) => set({ platformColors: e.currentTarget.checked })} />
    Each platform uses its own colour (YouTube red, Spotify green, Apple pink, server purple); local music uses your accent
  </label>
  <label class="check">
    <input type="checkbox" checked={t.ambient} onchange={(e) => set({ ambient: e.currentTarget.checked })} />
    Soft background glow from the album art
  </label>
</section>

<section>
  <h2>Text and size</h2>
  <div class="grid2">
    <label for="font">Font</label>
    <select id="font" value={t.font} onchange={(e) => set({ font: e.currentTarget.value })}>
      {#each Object.keys(FONTS) as f (f)}<option value={f}>{f}</option>{/each}
    </select>
    <label for="scale">Interface size</label>
    <div class="slider">
      <input id="scale" type="range" min="0.8" max="1.4" step="0.05" value={t.scale} onchange={(e) => set({ scale: +e.currentTarget.value })} />
      <span>{Math.round(t.scale * 100)}%</span>
    </div>
    <label for="radius">Corner roundness</label>
    <div class="slider">
      <input id="radius" type="range" min="0" max="24" step="1" value={t.radius} oninput={(e) => set({ radius: +e.currentTarget.value })} />
      <span>{t.radius}px</span>
    </div>
  </div>
</section>

<section>
  <h2>Share or reset</h2>
  <div class="row">
    <button class="ghost" onclick={exportTheme}>Export theme…</button>
    <button class="ghost" onclick={importTheme}>Import theme…</button>
    <button class="ghost" onclick={() => set({ ...DEFAULT_THEME })}>Reset to default</button>
  </div>
</section>

<style>
  section {
    padding: 14px 0;
    border-bottom: 1px solid var(--line);
  }
  h2 {
    font-size: 15px;
    margin: 0 0 10px;
  }
  .palettes {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(130px, 1fr));
    gap: 10px;
  }
  .pal {
    position: relative;
    height: 70px;
    border-radius: 12px;
    border: 2px solid var(--line);
    text-align: left;
    padding: 10px;
    display: flex;
    align-items: flex-end;
    font-weight: 600;
    overflow: hidden;
  }
  .pal.on {
    border-color: var(--accent);
  }
  .swatch {
    position: absolute;
    right: 10px;
    top: 10px;
    width: 34px;
    height: 22px;
    border-radius: 6px;
  }
  .dot {
    position: absolute;
    left: 10px;
    top: 10px;
    width: 12px;
    height: 12px;
    border-radius: 50%;
  }
  .accents {
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
    align-items: center;
    margin-bottom: 10px;
  }
  .acc {
    width: 30px;
    height: 30px;
    border-radius: 50%;
    border: 3px solid transparent;
  }
  .acc.on {
    border-color: var(--text);
  }
  .custom {
    display: flex;
    gap: 6px;
    align-items: center;
    color: var(--muted);
    font-size: 12.5px;
    cursor: pointer;
  }
  .custom input {
    width: 30px;
    height: 30px;
    padding: 0;
    border: 0;
    background: none;
  }
  .check {
    display: flex;
    gap: 8px;
    align-items: center;
    margin: 6px 0;
  }
  .grid2 {
    display: grid;
    grid-template-columns: 150px 1fr;
    gap: 10px 14px;
    align-items: center;
  }
  .grid2 > label {
    color: var(--muted);
  }
  .grid2 select {
    max-width: 260px;
  }
  .slider {
    display: flex;
    gap: 10px;
    align-items: center;
  }
  .slider input {
    flex: 1;
    max-width: 280px;
  }
  .row {
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
  }
</style>
