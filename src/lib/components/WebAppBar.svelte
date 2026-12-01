<!-- Player bar while YouTube Music, Apple Music or SoundCloud is the active source. -->
<script lang="ts">
  import { nav } from "../state.svelte";
  import { web, webapps, wTry, WEB_NAME, type WebSource } from "../webapps.svelte";

  let { id }: { id: WebSource } = $props();
  const st = $derived(web.of(id));
  const name = $derived(WEB_NAME[id]);
  const color = $derived({ youtube: "#ff0033", apple: "#fa2d48", soundcloud: "#ff5500" }[id]);
</script>

<footer class="player" style:--svc={color}>
  <div class="now">
    <span class="dot" class:live={st.playing && !st.muted}></span>
    <div>
      <b>{name}</b>
      <small>
        {#if !st.open}Closed{:else if st.playing && st.muted}Playing, muted{:else if st.playing}Playing{:else}Open, not playing{/if}
      </small>
    </div>
  </div>
  <div class="center">
    <button class="primary svc" onclick={() => nav.go({ kind: "source", id }, true)}>{st.open ? `Show ${name}` : `Open ${name}`}</button>
    {#if st.open}
      <button class="ghost" onclick={() => wTry(webapps.setMuted(id, !st.muted))}>{st.muted ? "🔇 Unmute" : "🔊 Mute"}</button>
    {/if}
  </div>
  <div class="right">
    <button class="link" onclick={() => nav.go({ kind: "source", id }, true)}>About this source</button>
  </div>
</footer>

<style>
  .player {
    display: grid;
    grid-template-columns: minmax(180px, 1fr) auto minmax(180px, 1fr);
    align-items: center;
    gap: 16px;
    padding: 0 16px;
    height: 100%;
    border-top: 1px solid color-mix(in srgb, var(--svc) 40%, var(--line));
    background: color-mix(in srgb, var(--bg) 75%, transparent);
    backdrop-filter: blur(20px);
  }
  .now {
    display: flex;
    gap: 12px;
    align-items: center;
  }
  .now small {
    display: block;
    color: var(--muted);
  }
  .dot {
    width: 12px;
    height: 12px;
    border-radius: 50%;
    background: var(--line);
  }
  .dot.live {
    background: var(--svc);
    box-shadow: 0 0 12px var(--svc);
  }
  .center {
    display: flex;
    gap: 8px;
  }
  .primary.svc {
    background: var(--svc);
  }
  .right {
    text-align: right;
  }
  .link {
    color: var(--muted);
    font-size: 12.5px;
  }
  .link:hover {
    color: var(--text);
  }
</style>
