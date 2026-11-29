<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { onMount } from "svelte";

  type AppInfo = { name: string; version: string; os: string; arch: string };

  let info = $state<AppInfo | null>(null);
  let error = $state("");

  onMount(async () => {
    try {
      info = await invoke<AppInfo>("app_info");
    } catch (e) {
      error = String(e);
    }
  });
</script>

<main>
  <div class="logo"></div>
  <h1>Resonance</h1>
  <p class="muted">Phase 0 — project skeleton. The library and player arrive in Phase 1.</p>

  {#if info}
    <p class="ok" data-testid="ipc-ok">
      Rust core connected · v{info.version} · {info.os}/{info.arch}
    </p>
  {:else if error}
    <p class="err">Core not reachable: {error}</p>
  {:else}
    <p class="muted">Connecting to core…</p>
  {/if}
</main>

<style>
  :global(:root) {
    --accent: #ff6b4a;
    --bg: #0d0e12;
    --text: #ecedf1;
    --muted: #8a8f9c;
    font-family: "Segoe UI Variable", "Segoe UI", system-ui, sans-serif;
    color: var(--text);
    background: var(--bg);
  }
  :global(body) {
    margin: 0;
  }
  main {
    min-height: 100vh;
    display: grid;
    place-content: center;
    text-align: center;
    gap: 6px;
    background: radial-gradient(50% 40% at 70% 15%, color-mix(in srgb, var(--accent) 22%, transparent), transparent 70%);
  }
  .logo {
    width: 56px;
    height: 56px;
    margin: 0 auto 8px;
    border-radius: 50%;
    background: conic-gradient(var(--accent), #ffb199, var(--accent));
  }
  h1 {
    margin: 0;
    font-size: 32px;
  }
  p {
    margin: 0;
  }
  .muted {
    color: var(--muted);
  }
  .ok {
    color: var(--accent);
    margin-top: 12px;
  }
  .err {
    color: #ff5c7a;
    margin-top: 12px;
  }
</style>
