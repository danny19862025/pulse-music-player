<script lang="ts">
  import { addToNewPlaylist } from "../actions";
  import { library, nav, sources, type View } from "../state.svelte";
  import { isWebApp, web } from "../webapps.svelte";
  import { ytPlayer } from "../youtube.svelte";

  function badge(s: (typeof sources.list)[number]): string {
    if (s.id === "youtube" && (s.connected || ytPlayer.shown)) return ytPlayer.playing ? "playing" : s.active ? "active" : "connected";
    if (isWebApp(s.id)) {
      const w = web.of(s.id);
      return w.playing ? (w.muted ? "muted" : "playing") : w.open ? "open" : "open ↗";
    }
    return s.active ? "active" : s.connected ? "connected" : s.available ? "connect" : "soon";
  }

  const v = $derived(nav.view);
  const is = (k: View["kind"]) => v.kind === k;
</script>

<nav class="side">
  <h4>Local library</h4>
  <button class="nav" class:on={is("albums") || is("album")} onclick={() => nav.go({ kind: "albums" }, true)}>♫ Albums</button>
  <button class="nav" class:on={is("artists") || is("artist")} onclick={() => nav.go({ kind: "artists" }, true)}>👤 Artists</button>
  <button class="nav" class:on={is("tracks")} onclick={() => nav.go({ kind: "tracks" }, true)}>≡ Tracks</button>
  <button class="nav" class:on={is("recent")} onclick={() => nav.go({ kind: "recent" }, true)}>🕘 Recently added</button>

  <h4>
    Playlists
    <button class="add" title="New playlist" aria-label="New playlist" onclick={() => addToNewPlaylist([])}>＋</button>
  </h4>
  {#each library.playlists as p (p.id)}
    <button class="nav" class:on={v.kind === "playlist" && v.id === p.id} onclick={() => nav.go({ kind: "playlist", id: p.id }, true)}>
      <span class="ellipsis">{p.name}</span><span class="count">{p.trackCount}</span>
    </button>
  {:else}
    <p class="note">No playlists yet.</p>
  {/each}

  <h4>Sources</h4>
  {#each sources.list as s (s.id)}
    {#if s.id === "local"}
      <button class="nav svc" class:on-src={s.active} onclick={() => nav.go({ kind: "albums" }, true)}>
        Local files {#if s.active}<span class="badge live">active</span>{/if}
      </button>
    {:else}
      <button class="nav svc" class:on={v.kind === "source" && v.id === s.id} onclick={() => nav.go({ kind: "source", id: s.id }, true)}>
        <span class="ellipsis">{s.name}</span>
        <span class="badge" class:live={s.active || s.connected || (isWebApp(s.id) && web.of(s.id).open)}>{badge(s)}</span>
      </button>
    {/if}
  {/each}
  <button class="nav svc" disabled>Amazon Music <span class="badge">no API</span></button>
  <p class="note">Each source has its own section, queue and player. Only one plays at a time.</p>

  <div class="spacer"></div>
  {#if library.scan}
    <div class="scan">
      Scanning… {library.scan.done.toLocaleString()} / {library.scan.total.toLocaleString()}
      <div class="bar"><div style:width="{library.scan.total ? (library.scan.done / library.scan.total) * 100 : 0}%"></div></div>
    </div>
  {/if}
  <button class="nav" class:on={is("settings")} onclick={() => nav.go({ kind: "settings" }, true)}>⚙ Settings</button>
</nav>

<style>
  .side {
    display: flex;
    flex-direction: column;
    padding: 14px 10px;
    overflow-y: auto;
    height: 100%;
  }
  h4 {
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 1px;
    color: var(--muted);
    margin: 16px 8px 6px;
    font-weight: 600;
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  h4:first-child {
    margin-top: 0;
  }
  .add {
    color: var(--muted);
    font-size: 15px;
    padding: 0 4px;
    border-radius: 4px;
  }
  .add:hover {
    color: var(--text);
    background: var(--panel);
  }
  .nav {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 8px;
    width: 100%;
    text-align: left;
    padding: 7px 10px;
    border-radius: 8px;
    flex: none;
  }
  .nav:hover:not(:disabled) {
    background: var(--panel);
  }
  .nav.on {
    background: color-mix(in srgb, var(--accent) 18%, transparent);
    color: var(--accent);
  }
  .nav:disabled {
    cursor: default;
    color: var(--muted);
  }
  .nav.on-src {
    color: var(--text);
  }
  .ellipsis {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .count {
    color: var(--muted);
    font-size: 11.5px;
  }
  .badge {
    font-size: 10.5px;
    padding: 2px 6px;
    border-radius: 6px;
    border: 1px solid var(--line);
    color: var(--muted);
    white-space: nowrap;
  }
  .badge.live {
    color: var(--accent);
    border-color: color-mix(in srgb, var(--accent) 50%, transparent);
  }
  .note {
    font-size: 11.5px;
    color: var(--muted);
    margin: 4px 10px;
    line-height: 1.4;
  }
  .spacer {
    flex: 1;
    min-height: 12px;
  }
  .scan {
    font-size: 12px;
    color: var(--muted);
    padding: 8px 10px;
  }
  .bar {
    height: 3px;
    background: var(--line);
    border-radius: 3px;
    margin-top: 6px;
    overflow: hidden;
  }
  .bar div {
    height: 100%;
    background: var(--accent);
    transition: width 0.3s;
  }
</style>
