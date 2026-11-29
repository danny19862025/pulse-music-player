<!-- Layout: panel visibility/width and saved presets. -->
<script lang="ts">
  import { prefs } from "../prefs.svelte";
  import { ask } from "./Prompt.svelte";

  const l = $derived(prefs.layout);
  const set = (patch: Partial<typeof prefs.layout>) => {
    prefs.layout = { ...prefs.layout, ...patch };
    prefs.save();
  };
  const same = (a: typeof l, b: typeof l) =>
    a.left === b.left && a.right === b.right && a.showLeft === b.showLeft && a.showRight === b.showRight;

  async function saveAs() {
    const name = await ask("Save current layout as", "My layout", "Save");
    if (name) prefs.savePreset(name);
  }
</script>

<section>
  <h2>Panels</h2>
  <label class="check"><input type="checkbox" checked={l.showLeft} onchange={(e) => set({ showLeft: e.currentTarget.checked })} /> Sidebar <kbd>{prefs.keys.toggleSidebar}</kbd></label>
  <label class="check"><input type="checkbox" checked={l.showRight} onchange={(e) => set({ showRight: e.currentTarget.checked })} /> Now-playing panel <kbd>{prefs.keys.togglePanel}</kbd></label>
  <div class="grid2">
    <label for="lw">Sidebar width</label>
    <div class="slider"><input id="lw" type="range" min="180" max="420" value={l.left} oninput={(e) => set({ left: +e.currentTarget.value })} /><span>{l.left}px</span></div>
    <label for="rw">Panel width</label>
    <div class="slider"><input id="rw" type="range" min="260" max="560" value={l.right} oninput={(e) => set({ right: +e.currentTarget.value })} /><span>{l.right}px</span></div>
  </div>
  <p class="hint">You can also drag the edges between panels.</p>
</section>

<section>
  <h2>Layout presets</h2>
  <div class="presets">
    {#each prefs.presets as p, i (p.name)}
      <div class="preset" class:on={same(p.layout, l)}>
        <button class="apply" onclick={() => prefs.applyPreset(p)}>
          <span class="mini" class:noleft={!p.layout.showLeft} class:noright={!p.layout.showRight}><i></i><b></b><u></u></span>
          <span class="name">{p.name}</span>
          {#if i < 4}<kbd>{prefs.keys[`preset${i + 1}` as "preset1"]}</kbd>{/if}
        </button>
        {#if !p.builtIn}<button class="del" aria-label="Delete {p.name}" onclick={() => prefs.deletePreset(p.name)}>✕</button>{/if}
      </div>
    {/each}
  </div>
  <button class="ghost" onclick={saveAs}>＋ Save current layout…</button>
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
  .check {
    display: flex;
    gap: 8px;
    align-items: center;
    margin: 6px 0;
  }
  kbd {
    font-family: inherit;
    font-size: 11px;
    border: 1px solid var(--line);
    border-bottom-width: 2px;
    border-radius: 5px;
    padding: 0 6px;
    color: var(--muted);
  }
  .grid2 {
    display: grid;
    grid-template-columns: 150px 1fr;
    gap: 10px 14px;
    align-items: center;
    margin-top: 10px;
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
    max-width: 280px;
  }
  .hint {
    color: var(--muted);
    font-size: 12.5px;
  }
  .presets {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(180px, 1fr));
    gap: 10px;
    margin-bottom: 12px;
  }
  .preset {
    position: relative;
    border: 2px solid var(--line);
    border-radius: 12px;
  }
  .preset.on {
    border-color: var(--accent);
  }
  .apply {
    width: 100%;
    padding: 10px;
    display: flex;
    flex-direction: column;
    gap: 8px;
    align-items: flex-start;
  }
  .name {
    font-weight: 600;
  }
  .mini {
    display: grid;
    grid-template-columns: 1fr 3fr 1.4fr;
    gap: 3px;
    width: 100%;
    height: 44px;
  }
  .mini i,
  .mini b,
  .mini u {
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: 4px;
  }
  .mini b {
    background: color-mix(in srgb, var(--accent) 22%, transparent);
  }
  .mini.noleft {
    grid-template-columns: 0 3fr 1.4fr;
  }
  .mini.noright {
    grid-template-columns: 1fr 3fr 0;
  }
  .mini.noleft.noright {
    grid-template-columns: 0 1fr 0;
  }
  .mini.noleft i,
  .mini.noright u {
    display: none;
  }
  .del {
    position: absolute;
    right: 6px;
    top: 6px;
    color: var(--muted);
    font-size: 11px;
  }
</style>
