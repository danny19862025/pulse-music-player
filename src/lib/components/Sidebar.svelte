<!-- Sidebar: brand, "Switch platform", then only the pages of the
     platform you're browsing. Shows where music is playing if that's elsewhere. -->
<script lang="ts">
  import { addToNewPlaylist } from "../actions";
  import { PLATFORMS, platformById, type NavItem, type PlatformId } from "../platforms";
  import { library, nav, sources, type View } from "../state.svelte";
  import Icon from "./Icon.svelte";
  import Logo from "./Logo.svelte";
  import PlatformIcon from "./PlatformIcon.svelte";

  let { playing = false }: { playing?: boolean } = $props();

  const v = $derived(nav.view);
  const plat = $derived(platformById(nav.platform));

  function isOn(item: NavItem): boolean {
    const a = item.view;
    if (a.kind === "source") {
      if (v.kind === "spotify-list") return a.id === "spotify" && a.tab === (v.list === "album" ? "albums" : "playlists");
      if (v.kind !== "source" || v.id !== a.id) return false;
      const first = (platformById(a.id as PlatformId)?.nav[0].view as Extract<View, { kind: "source" }>).tab;
      return (v.tab ?? first) === a.tab;
    }
    if (a.kind === "albums") return v.kind === "albums" || v.kind === "album";
    if (a.kind === "artists") return v.kind === "artists" || v.kind === "artist";
    return v.kind === a.kind;
  }

  // Music playing in another workspace: offer a shortcut back to it.
  const activeId = $derived(sources.list.find((s) => s.active)?.id as PlatformId | undefined);
  const elsewhere = $derived(activeId && activeId !== nav.platform && playing ? platformById(activeId) : null);
</script>

<nav class="side">
  <button class="brand" title="Start page" onclick={() => nav.home()}>
    <Logo size={38} text {playing} />
  </button>
  {#if plat}
    <div class="current"><PlatformIcon id={plat.id} size={16} /> {plat.name}</div>
    <button class="switch" onclick={() => nav.home()}><Icon name="swap" size={15} /> Switch platform</button>

    <div class="list">
      {#each plat.nav as item (item.label)}
        <button class="item" class:on={isOn(item)} onclick={() => nav.go(item.view, true)}>
          <Icon name={item.icon} />{item.label}
        </button>
      {/each}
    </div>

    {#if plat.id === "local"}
      <h4>
        Playlists
        <button class="add" title="New playlist" aria-label="New playlist" onclick={() => addToNewPlaylist([])}><Icon name="plus" size={14} /></button>
      </h4>
      <div class="list scroll">
        {#each library.playlists as p (p.id)}
          <button class="item small" class:on={v.kind === "playlist" && v.id === p.id} onclick={() => nav.go({ kind: "playlist", id: p.id }, true)}>
            <span class="ellipsis">{p.name}</span><span class="count">{p.trackCount}</span>
          </button>
        {:else}
          <p class="note">No playlists yet.</p>
        {/each}
      </div>
    {/if}
  {:else}
    <div class="list">
      {#each PLATFORMS as p (p.id)}
        <button class="item" onclick={() => nav.open(p.id)}><PlatformIcon id={p.id} size={18} />{p.name}</button>
      {/each}
    </div>
  {/if}

  <div class="spacer"></div>
  {#if elsewhere}
    <button class="elsewhere" onclick={() => nav.open(elsewhere.id)}>
      <PlatformIcon id={elsewhere.id} size={22} />
      <span><small>Playing in</small><b>{elsewhere.name}</b></span>
    </button>
  {/if}
  {#if library.scan}
    <div class="scan">
      Scanning… {library.scan.done.toLocaleString()} / {library.scan.total.toLocaleString()}
      <div class="bar"><div style:width="{library.scan.total ? (library.scan.done / library.scan.total) * 100 : 0}%"></div></div>
    </div>
  {/if}
  <button class="item" class:on={v.kind === "settings" && v.tab !== "about"} onclick={() => nav.go({ kind: "settings", tab: "equalizer" }, true)}>
    <Icon name="settings" />Settings &amp; EQ
  </button>
  <button class="item" class:on={v.kind === "settings" && v.tab === "about"} onclick={() => nav.go({ kind: "settings", tab: "about" }, true)}>
    <Icon name="info" />About
  </button>
</nav>

<style>
  .side {
    display: flex;
    flex-direction: column;
    padding: 16px 12px 12px;
    overflow: hidden;
    height: 100%;
  }
  .brand {
    display: flex;
    padding: 0 4px 10px;
    border-radius: 10px;
  }
  .current {
    display: flex;
    align-items: center;
    gap: 7px;
    font-size: 11.5px;
    color: var(--muted);
    padding: 0 6px 10px;
  }
  .switch {
    display: flex;
    align-items: center;
    gap: 7px;
    width: 100%;
    padding: 7px 11px;
    margin-bottom: 14px;
    border-radius: 8px;
    border: 1px solid var(--line);
    background: var(--panel);
    color: var(--muted);
    font-size: 12px;
    font-weight: 600;
    transition:
      color 0.14s,
      border-color 0.14s;
  }
  .switch:hover {
    color: var(--text);
    border-color: color-mix(in srgb, var(--accent) 60%, transparent);
  }
  .list {
    display: flex;
    flex-direction: column;
    gap: 3px;
  }
  .list.scroll {
    overflow-y: auto;
    min-height: 0;
    flex-shrink: 1;
  }
  .item {
    display: flex;
    align-items: center;
    gap: 11px;
    width: 100%;
    padding: 9px 12px;
    border-radius: 8px;
    color: var(--muted);
    font-weight: 500;
    text-align: left;
    flex: none;
    transition:
      background 0.15s,
      color 0.15s;
  }
  .item.small {
    padding: 7px 12px;
    justify-content: space-between;
  }
  .item:hover {
    background: var(--panel);
    color: var(--text);
  }
  .item.on {
    background: color-mix(in srgb, var(--accent) 16%, transparent);
    color: var(--text);
  }
  .item.on :global(svg) {
    color: var(--accent);
  }
  h4 {
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 1px;
    color: var(--muted);
    margin: 18px 12px 6px;
    padding-top: 14px;
    border-top: 1px solid var(--line);
    font-weight: 600;
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  .add {
    color: var(--muted);
    display: grid;
    padding: 2px;
    border-radius: 4px;
  }
  .add:hover {
    color: var(--text);
    background: var(--panel);
  }
  .ellipsis {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .count {
    font-size: 11px;
    padding: 1px 7px;
    border-radius: 999px;
    background: var(--panel);
  }
  .note {
    font-size: 11.5px;
    color: var(--muted);
    margin: 4px 12px;
  }
  .spacer {
    flex: 1;
    min-height: 12px;
  }
  .elsewhere {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 9px 11px;
    margin-bottom: 8px;
    border-radius: 10px;
    border: 1px solid var(--line);
    background: var(--panel);
    text-align: left;
  }
  .elsewhere:hover {
    border-color: color-mix(in srgb, var(--accent) 60%, transparent);
  }
  .elsewhere span {
    display: flex;
    flex-direction: column;
  }
  .elsewhere small {
    color: var(--muted);
    font-size: 11px;
  }
  .scan {
    font-size: 12px;
    color: var(--muted);
    padding: 8px 12px;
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
