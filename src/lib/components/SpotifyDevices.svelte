<!-- Pick which Spotify Connect device plays. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { sp, spTry, spotify, type SpDevice } from "../spotify.svelte";

  let devices = $state<SpDevice[]>([]);
  let loading = $state(false);

  async function load() {
    loading = true;
    devices = (await spTry(sp.devices())) ?? [];
    loading = false;
  }
  $effect(() => {
    if (spotify.devicePicker) untrack(load);
  });

  async function pick(d: SpDevice) {
    if (!d.id) return;
    await spTry(sp.transfer(d.id, true));
    spotify.devicePicker = false;
  }
  const icon = (t: string) => ({ Computer: "💻", Smartphone: "📱", Speaker: "🔊", TV: "📺" })[t] ?? "🎵";
</script>

{#if spotify.devicePicker}
  <div class="backdrop" role="presentation" onclick={() => (spotify.devicePicker = false)}>
    <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
    <div class="dialog" role="dialog" aria-label="Spotify devices" tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={(e) => e.key === "Escape" && (spotify.devicePicker = false)}>
      <h3>Play Spotify on…</h3>
      {#if loading}
        <p class="muted">Looking for devices…</p>
      {:else if devices.length}
        {#each devices as d (d.id)}
          <button class="dev" class:active={d.is_active} disabled={d.is_restricted} onclick={() => pick(d)}>
            <span>{icon(d.type)}</span><span class="name">{d.name}</span>
            {#if d.is_active}<small>playing here</small>{/if}
          </button>
        {/each}
      {:else}
        <p class="muted">
          No devices found. Open the Spotify app on this PC (or your phone or speaker), then
          <button class="link" onclick={load}>refresh</button>.
        </p>
      {/if}
      <p class="hint">Resonance controls Spotify; the sound comes from the device you choose.</p>
    </div>
  </div>
{/if}

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    z-index: 200;
    background: rgb(0 0 0 / 0.45);
    display: grid;
    place-items: center;
  }
  .dialog {
    width: 380px;
    background: var(--bg-2);
    border: 1px solid var(--line);
    border-radius: 14px;
    padding: 18px;
    box-shadow: 0 30px 80px rgb(0 0 0 / 0.6);
  }
  h3 {
    margin: 0 0 12px;
    font-size: 15px;
  }
  .dev {
    display: flex;
    gap: 10px;
    align-items: center;
    width: 100%;
    padding: 10px;
    border-radius: 10px;
    text-align: left;
  }
  .dev:hover:not(:disabled) {
    background: var(--panel);
  }
  .dev.active {
    color: #1ed760;
  }
  .name {
    flex: 1;
  }
  small {
    color: var(--muted);
  }
  .link {
    color: #1ed760;
  }
  .hint {
    color: var(--muted);
    font-size: 12px;
    margin-top: 12px;
  }
</style>
