<script lang="ts">
  import { hasExclusiveMode } from "../os";
  import { open } from "@tauri-apps/plugin-dialog";
  import AppearanceSettings from "../components/AppearanceSettings.svelte";
  import LayoutSettings from "../components/LayoutSettings.svelte";
  import ShortcutSettings from "../components/ShortcutSettings.svelte";
  import { api, type AppSettings, type AudioSettings, type DeviceInfo } from "../api";
  import { formatLong, plural } from "../format";
  import { attempt, library, player, toasts } from "../state.svelte";

  const BANDS = ["31", "62", "125", "250", "500", "1k", "2k", "4k", "8k", "16k"];
  const PRESETS: Record<string, number[]> = {
    Flat: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    "Bass boost": [6, 5, 4, 2, 0, 0, 0, 0, 0, 0],
    Vocal: [-2, -1, 0, 2, 4, 4, 3, 1, 0, -1],
    Treble: [0, 0, 0, 0, 0, 1, 3, 4, 5, 6],
    Loudness: [5, 4, 1, 0, -1, 0, 0, 1, 3, 4],
  };

  let tab = $state<"library" | "appearance" | "layout" | "shortcuts">("appearance");
  let settings = $state<AppSettings | null>(null);
  let devices = $state<DeviceInfo[]>([]);

  $effect(() => {
    api.settings().then((s) => (settings = s));
    api.devices().then((d) => (devices = d));
  });

  let saveTimer: ReturnType<typeof setTimeout>;
  /** Apply audio changes (debounced so slider drags don't flood the engine). */
  function saveAudio() {
    clearTimeout(saveTimer);
    const audio = $state.snapshot(settings!.audio) as AudioSettings;
    saveTimer = setTimeout(() => attempt(api.setAudio(audio)), 150);
  }

  async function addFolder() {
    const dir = await open({ directory: true, multiple: false, title: "Choose a music folder" });
    if (typeof dir !== "string") return;
    const ok = (await attempt(api.addFolder(dir))) !== undefined;
    settings = await api.settings();
    await library.refresh();
    if (ok) toasts.show("Scanning your music…");
  }

  async function removeFolder(path: string) {
    if (!confirm(`Remove “${path}” from the library? Your files are not deleted.`)) return;
    const n = await attempt(api.removeFolder(path));
    settings = await api.settings();
    await library.refresh();
    if (n !== undefined) toasts.show(`Removed ${plural(n, "track")} from the library`);
  }

  async function importM3u() {
    const file = await open({ multiple: false, filters: [{ name: "Playlist", extensions: ["m3u", "m3u8"] }] });
    if (typeof file !== "string") return;
    const r = await attempt(api.playlistImport(file));
    if (r) {
      await library.refreshPlaylists();
      toasts.show(`Imported ${plural(r.matched, "track")}${r.missing.length ? ` (${r.missing.length} not in library)` : ""}`);
    }
  }

  function preset(name: string) {
    settings!.audio.eq.gainsDb = [...PRESETS[name]];
    settings!.audio.eq.enabled = true;
    saveAudio();
  }
</script>

<div class="view">
  <header><h1>Settings</h1></header>
  <div class="tabs">
    <button class:on={tab === "library"} onclick={() => (tab = "library")}>Library &amp; audio</button>
    <button class:on={tab === "appearance"} onclick={() => (tab = "appearance")}>Appearance</button>
    <button class:on={tab === "layout"} onclick={() => (tab = "layout")}>Layout</button>
    <button class:on={tab === "shortcuts"} onclick={() => (tab = "shortcuts")}>Shortcuts</button>
  </div>
  {#if tab === "appearance"}
    <div class="scroll"><AppearanceSettings /></div>
  {:else if tab === "layout"}
    <div class="scroll"><LayoutSettings /></div>
  {:else if tab === "shortcuts"}
    <div class="scroll"><ShortcutSettings /></div>
  {:else if settings}
    <div class="scroll">
      <section>
        <h2>Music folders</h2>
        <p class="hint">Pulse reads these folders and never changes your files.</p>
        {#each settings.musicFolders as f (f)}
          <div class="row folder">
            <span class="path" title={f}>🗀 {f}</span>
            <button class="ghost" onclick={() => removeFolder(f)}>Remove</button>
          </div>
        {/each}
        <div class="row">
          <button class="primary" onclick={addFolder}>＋ Add folder</button>
          <button class="ghost" disabled={!settings.musicFolders.length || library.info.scanning} onclick={() => api.rescan()}>
            {library.info.scanning ? "Scanning…" : "Rescan now"}
          </button>
          <label class="check">
            <input
              type="checkbox"
              checked={settings.watchFolders}
              onchange={(e) => attempt(api.setWatch(e.currentTarget.checked))}
            />
            Watch folders for changes
          </label>
        </div>
        <p class="hint">
          {plural(library.stats.tracks, "track")} · {plural(library.stats.albums, "album")} · {formatLong(library.stats.totalDurationMs)}
          {#if library.lastScan}· last scan took {(library.lastScan.durationMs / 1000).toFixed(1)} s{/if}
        </p>
        {#if library.lastScan?.errors.length}
          <details>
            <summary>{plural(library.lastScan.errors.length, "file")} couldn't be read</summary>
            <ul class="errors">
              {#each library.lastScan.errors.slice(0, 50) as [path, why] (path)}<li><b>{path}</b> — {why}</li>{/each}
            </ul>
          </details>
        {/if}
      </section>

      <section>
        <h2>Playlists</h2>
        <button class="ghost" onclick={importM3u}>Import M3U / M3U8…</button>
      </section>

      <section>
        <h2>Output</h2>
        <div class="grid2">
          <label for="device">Device</label>
          <select
            id="device"
            value={settings.audio.device ?? ""}
            onchange={(e) => ((settings!.audio.device = e.currentTarget.value || null), saveAudio())}
          >
            <option value="">System default</option>
            {#each devices as d (d.id)}<option value={d.id}>{d.name}{d.isDefault ? " (default)" : ""}</option>{/each}
          </select>

          {#if hasExclusiveMode || settings.audio.exclusive}
          <label for="excl">Exclusive mode</label>
          <div>
            <label class="check">
              <input id="excl" type="checkbox" bind:checked={settings.audio.exclusive} onchange={saveAudio} />
              Bit-perfect output (WASAPI exclusive)
            </label>
            <p class="hint">
              Sends each file's samples to your DAC untouched, at the file's own sample rate. EQ, ReplayGain, crossfade
              and volume are bypassed, and other apps can't play sound while Pulse is playing.
            </p>
            {#if !hasExclusiveMode}<p class="hint">Exclusive mode is only available on Windows for now. Turn it off to hear sound here.</p>{/if}
          </div>
          {/if}
        </div>
        {#if player.snap.output}<p class="status">Now using: {player.snap.output.description}</p>{/if}
      </section>

      <fieldset disabled={settings.audio.exclusive}>
        <section>
          <h2>Volume levelling (ReplayGain)</h2>
          <div class="grid2">
            <label for="rg">Mode</label>
            <select id="rg" bind:value={settings.audio.replaygain.mode} onchange={saveAudio}>
              <option value="album">Album (keeps an album's dynamics)</option>
              <option value="track">Track</option>
              <option value="off">Off</option>
            </select>
            <label for="pre">Pre-amp</label>
            <div class="slider">
              <input id="pre" type="range" min="-12" max="12" step="0.5" bind:value={settings.audio.replaygain.preampDb} oninput={saveAudio} />
              <span>{settings.audio.replaygain.preampDb > 0 ? "+" : ""}{settings.audio.replaygain.preampDb} dB</span>
            </div>
            <label for="untag">Untagged files</label>
            <div class="slider">
              <input id="untag" type="range" min="-12" max="0" step="0.5" bind:value={settings.audio.replaygain.untaggedDb} oninput={saveAudio} />
              <span>{settings.audio.replaygain.untaggedDb} dB</span>
            </div>
            <span></span>
            <label class="check">
              <input type="checkbox" bind:checked={settings.audio.replaygain.preventClipping} onchange={saveAudio} />
              Prevent clipping
            </label>
          </div>
        </section>

        <section>
          <h2>Crossfade</h2>
          <div class="slider wide">
            <input type="range" min="0" max="12" step="0.5" bind:value={settings.audio.crossfadeSecs} oninput={saveAudio} />
            <span>{settings.audio.crossfadeSecs ? `${settings.audio.crossfadeSecs} s` : "Off (gapless)"}</span>
          </div>
          <p class="hint">Consecutive tracks from the same album are always played gaplessly, never crossfaded.</p>
        </section>

        <section>
          <h2>
            Equaliser
            <label class="check inline">
              <input type="checkbox" bind:checked={settings.audio.eq.enabled} onchange={saveAudio} /> On
            </label>
          </h2>
          <div class="presets">
            {#each Object.keys(PRESETS) as p (p)}<button class="chip" onclick={() => preset(p)}>{p}</button>{/each}
          </div>
          <div class="eq" class:off={!settings.audio.eq.enabled}>
            {#each BANDS as b, i (b)}
              <div class="band">
                <span class="db">{settings.audio.eq.gainsDb[i] > 0 ? "+" : ""}{settings.audio.eq.gainsDb[i]}</span>
                <input
                  type="range"
                  min="-12"
                  max="12"
                  step="0.5"
                  aria-label="{b} Hz"
                  bind:value={settings.audio.eq.gainsDb[i]}
                  oninput={saveAudio}
                />
                <span>{b}</span>
              </div>
            {/each}
          </div>
          <div class="grid2">
            <label for="eqpre">Headroom</label>
            <div class="slider">
              <input id="eqpre" type="range" min="-12" max="0" step="0.5" bind:value={settings.audio.eq.preampDb} oninput={saveAudio} />
              <span>{settings.audio.eq.preampDb} dB</span>
            </div>
          </div>
        </section>
      </fieldset>
      {#if settings.audio.exclusive}<p class="hint">Turn off exclusive mode to use ReplayGain, crossfade and the equaliser.</p>{/if}
    </div>
  {/if}
</div>

<style>
  .scroll {
    overflow-y: auto;
    flex: 1;
    padding-right: 8px;
    max-width: 820px;
  }
  section {
    padding: 16px 0;
    border-bottom: 1px solid var(--line);
  }
  fieldset {
    border: 0;
    padding: 0;
    margin: 0;
  }
  fieldset:disabled {
    opacity: 0.45;
  }
  h2 {
    font-size: 15px;
    margin: 0 0 10px;
    display: flex;
    align-items: center;
    gap: 14px;
  }
  .hint {
    color: var(--muted);
    font-size: 12.5px;
    margin: 6px 0;
    line-height: 1.45;
  }
  .status {
    color: var(--accent);
    font-size: 12.5px;
  }
  .row {
    display: flex;
    gap: 10px;
    align-items: center;
    margin: 8px 0;
  }
  .folder {
    justify-content: space-between;
    padding: 6px 10px;
    border-radius: 8px;
    background: var(--panel);
  }
  .path {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .check {
    display: inline-flex;
    gap: 8px;
    align-items: center;
  }
  .inline {
    font-size: 13px;
    font-weight: 400;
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
  .slider {
    display: flex;
    gap: 10px;
    align-items: center;
  }
  .slider input {
    flex: 1;
    max-width: 300px;
  }
  .slider.wide input {
    max-width: 420px;
  }
  .slider span {
    min-width: 90px;
    font-variant-numeric: tabular-nums;
  }
  .presets {
    display: flex;
    gap: 6px;
    flex-wrap: wrap;
    margin-bottom: 10px;
  }
  .chip {
    padding: 4px 10px;
    border-radius: 999px;
    border: 1px solid var(--line);
    background: var(--panel);
  }
  .eq {
    display: flex;
    gap: 6px;
    height: 180px;
    margin-bottom: 12px;
  }
  .eq.off {
    opacity: 0.5;
  }
  .band {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    flex: 1;
    font-size: 11px;
    color: var(--muted);
  }
  .band input {
    writing-mode: vertical-lr;
    direction: rtl;
    flex: 1;
    width: 22px;
  }
  .db {
    font-variant-numeric: tabular-nums;
    color: var(--text);
  }
  .errors {
    font-size: 12px;
    color: var(--muted);
    max-height: 200px;
    overflow: auto;
  }
</style>
