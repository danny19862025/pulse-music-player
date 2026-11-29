<script lang="ts">
  import { onMount } from "svelte";
  import { api, artUrl } from "../lib/api";
  import ContextMenu from "../lib/components/ContextMenu.svelte";
  import NowPlaying from "../lib/components/NowPlaying.svelte";
  import PlayerBar from "../lib/components/PlayerBar.svelte";
  import Prompt from "../lib/components/Prompt.svelte";
  import Sidebar from "../lib/components/Sidebar.svelte";
  import { init, nav, player, sources, toasts } from "../lib/state.svelte";
  import AlbumView from "../lib/views/AlbumView.svelte";
  import AlbumsView from "../lib/views/AlbumsView.svelte";
  import ArtistView from "../lib/views/ArtistView.svelte";
  import ArtistsView from "../lib/views/ArtistsView.svelte";
  import PlaylistView from "../lib/views/PlaylistView.svelte";
  import SearchView from "../lib/views/SearchView.svelte";
  import SettingsView from "../lib/views/SettingsView.svelte";
  import SourceView from "../lib/views/SourceView.svelte";
  import SpotifyListView from "../lib/views/SpotifyListView.svelte";
  import SpotifyView from "../lib/views/SpotifyView.svelte";
  import SpotifyDevices from "../lib/components/SpotifyDevices.svelte";
  import SpotifyNowPlaying from "../lib/components/SpotifyNowPlaying.svelte";
  import SpotifyPlayerBar from "../lib/components/SpotifyPlayerBar.svelte";
  import WebAppBar from "../lib/components/WebAppBar.svelte";
  import WebAppView from "../lib/views/WebAppView.svelte";
  import { initWebApps, isWebApp, web, webapps, wTry } from "../lib/webapps.svelte";
  import YouTubeBar from "../lib/components/YouTubeBar.svelte";
  import YouTubePanel from "../lib/components/YouTubePanel.svelte";
  import YouTubeView from "../lib/views/YouTubeView.svelte";
  import { initYouTube, watchWebsiteTab, ytPlayer } from "../lib/youtube.svelte";
  import { img, initSpotify, sp, spotify, spTry } from "../lib/spotify.svelte";
  import TracksView from "../lib/views/TracksView.svelte";

  let ready = $state(false);
  let error = $state("");
  let query = $state("");
  let searchEl = $state<HTMLInputElement>();

  // Resizable side panels (saved per session for now; Phase 2 persists layouts).
  let left = $state(230);
  let right = $state(320);

  onMount(async () => {
    try {
      // Dev only: outside Tauri, use a fake backend so the UI can be checked in a browser.
      if (import.meta.env.DEV && !("__TAURI_INTERNALS__" in window && (window as any).__TAURI_INTERNALS__?.invoke)) {
        (await import("../lib/mock")).installMocks();
      }
      await init();
      await initSpotify();
      await initWebApps();
      await initYouTube();
      watchWebsiteTab();
      ready = true;
    } catch (e) {
      error = String(e);
    }
  });

  function onSearch() {
    const q = query.trim();
    if (!q) {
      if (nav.view.kind === "search") nav.back();
      return;
    }
    if (nav.view.kind === "search") nav.stack[nav.stack.length - 1] = { kind: "search", query: q };
    else nav.go({ kind: "search", query: q });
  }

  function drag(side: "left" | "right") {
    return (e: PointerEvent) => {
      const el = e.currentTarget as HTMLElement;
      el.setPointerCapture(e.pointerId);
      const move = (ev: PointerEvent) => {
        if (side === "left") left = Math.max(180, Math.min(420, ev.clientX));
        else right = Math.max(260, Math.min(520, innerWidth - ev.clientX));
      };
      const up = () => {
        el.removeEventListener("pointermove", move);
        el.removeEventListener("pointerup", up);
      };
      el.addEventListener("pointermove", move);
      el.addEventListener("pointerup", up);
    };
  }

  // Keyboard shortcuts (rebindable in Phase 2).
  function keys(e: KeyboardEvent) {
    const typing = (e.target as HTMLElement)?.matches?.("input, select, textarea");
    if (e.ctrlKey && e.key.toLowerCase() === "f") {
      e.preventDefault();
      searchEl?.focus();
      searchEl?.select();
      return;
    }
    if (e.key === "Escape" && typing) {
      (e.target as HTMLElement).blur();
      return;
    }
    if (typing) return;
    if (e.code === "Space") {
      e.preventDefault();
      if (ytApi) ytPlayer.toggle();
      else if (spotifyActive) spTry(sp.toggle());
      else api.toggle();
    } else if (e.ctrlKey && e.key === "ArrowRight") api.next();
    else if (e.ctrlKey && e.key === "ArrowLeft") api.previous();
    else if (e.ctrlKey && e.key === "ArrowUp") api.setVolume(Math.min(1, player.snap.volume + 0.05));
    else if (e.ctrlKey && e.key === "ArrowDown") api.setVolume(Math.max(0, player.snap.volume - 0.05));
    else if (e.key === "ArrowRight" && !e.ctrlKey) api.seek(player.position + 5);
    else if (e.key === "ArrowLeft" && !e.ctrlKey) api.seek(Math.max(0, player.position - 5));
    else if (e.key.toLowerCase() === "s" && !e.ctrlKey) api.setShuffle(!player.snap.shuffle);
    else if (e.key.toLowerCase() === "r" && !e.ctrlKey)
      api.setRepeat(({ off: "all", all: "one", one: "off" } as const)[player.snap.repeat]);
    else if (e.altKey && e.key === "ArrowLeft") nav.back();
    else if (e.key === "Backspace") nav.back();
  }

  // Whichever source is active owns the player bar, right panel and Space key.
  const activeId = $derived(sources.list.find((s) => s.active)?.id);
  const spotifyActive = $derived(activeId === "spotify");
  // YouTube's API player in use (its official player shows in the right panel).
  const ytApi = $derived(ytPlayer.shown);
  const webActive = $derived(isWebApp(activeId) && !(activeId === "youtube" && ytApi) ? activeId : null);
  const ambient = $derived(spotifyActive ? img(spotify.state?.item?.album?.images, 300) : artUrl(player.snap.track?.artwork));
</script>

<svelte:window onkeydown={keys} onmouseup={(e) => e.button === 3 && nav.back()} />

{#if error}
  <div class="fatal">
    <h2>Resonance couldn't start</h2>
    <p>{error}</p>
  </div>
{:else if !ready}
  <div class="fatal"><div class="logo"></div></div>
{:else}
  <div class="app" style:--left="{left}px" style:--right="{right}px">
    <div class="ambient" style:background-image={ambient ? `url("${ambient}")` : "none"}></div>

    <header class="top">
      <button class="back" aria-label="Back" disabled={nav.stack.length < 2} onclick={() => nav.back()}>‹</button>
      <div class="logo-text"><i></i>Resonance</div>
      <div class="search">
        <input
          bind:this={searchEl}
          bind:value={query}
          oninput={onSearch}
          placeholder="Search your library…  (Ctrl+F)"
          aria-label="Search"
          spellcheck="false"
        />
      </div>
    </header>

    <div class="side"><Sidebar /></div>
    <div class="gutter" role="separator" aria-orientation="vertical" onpointerdown={drag("left")}></div>
    <main class="main">
      {#key nav.view}
        {#if nav.view.kind === "albums"}<AlbumsView />
        {:else if nav.view.kind === "recent"}<AlbumsView recent />
        {:else if nav.view.kind === "album"}<AlbumView album={nav.view.album} />
        {:else if nav.view.kind === "artists"}<ArtistsView />
        {:else if nav.view.kind === "artist"}<ArtistView name={nav.view.name} />
        {:else if nav.view.kind === "tracks"}<TracksView />
        {:else if nav.view.kind === "playlist"}<PlaylistView id={nav.view.id} />
        {:else if nav.view.kind === "search"}<SearchView query={nav.view.query} />
        {:else if nav.view.kind === "settings"}<SettingsView />
        {:else if nav.view.kind === "source" && nav.view.id === "spotify"}<SpotifyView />
        {:else if nav.view.kind === "source" && nav.view.id === "youtube"}<YouTubeView />
        {:else if nav.view.kind === "source" && nav.view.id === "apple"}<WebAppView id="apple" />
        {:else if nav.view.kind === "source"}<SourceView id={nav.view.id} />
        {:else if nav.view.kind === "spotify-list"}<SpotifyListView list={nav.view.list} id={nav.view.id} title={nav.view.title} />
        {/if}
      {/key}
    </main>
    <div class="gutter" role="separator" aria-orientation="vertical" onpointerdown={drag("right")}></div>
    <div class="right">
      {#if ytApi}<YouTubePanel />
      {:else if spotifyActive}<SpotifyNowPlaying />
      {:else if webActive}
        <aside class="webpanel">
          <div class="webart" class:yt={webActive === "youtube"}>{webActive === "youtube" ? "▶" : "♪"}</div>
          <b>{webActive === "youtube" ? "YouTube Music" : "Apple Music"}</b>
          <p class="muted">Its queue and controls are in its section.</p>
          <button class="ghost" onclick={() => nav.go({ kind: "source", id: webActive! }, true)}>Show {webActive === "youtube" ? "YouTube Music" : "Apple Music"}</button>
        </aside>
      {:else}<NowPlaying />{/if}
    </div>
    <div class="bottom">
      {#if ytApi}<YouTubeBar />{:else if spotifyActive}<SpotifyPlayerBar />{:else if webActive}<WebAppBar id={webActive} />{:else}<PlayerBar />{/if}
    </div>
  </div>

  <div class="toasts" aria-live="polite">
    {#each toasts.list as t (t.id)}<div class="toast" class:error={t.kind === "error"}>{t.text}</div>{/each}
  </div>
  <ContextMenu />
  <Prompt />
  <SpotifyDevices />
{/if}

<style>
  .app {
    display: grid;
    grid-template-columns: var(--left) 6px 1fr 6px var(--right);
    grid-template-rows: 48px 1fr 84px;
    grid-template-areas:
      "top top top top top"
      "side g1 main g2 right"
      "bottom bottom bottom bottom bottom";
    height: 100vh;
    position: relative;
    isolation: isolate;
  }
  /* soft, blurred glow taken from the current cover */
  .ambient {
    position: absolute;
    inset: -80px;
    z-index: -1;
    background-size: cover;
    background-position: center;
    filter: blur(90px) saturate(1.4);
    opacity: 0.22;
    transition: background-image 0.8s;
    pointer-events: none;
  }
  .top {
    grid-area: top;
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 0 14px;
    border-bottom: 1px solid var(--line);
  }
  .back {
    font-size: 22px;
    width: 28px;
    height: 28px;
    border-radius: 8px;
    color: var(--muted);
  }
  .back:hover:not(:disabled) {
    background: var(--panel);
    color: var(--text);
  }
  .logo-text {
    font-weight: 700;
    display: flex;
    align-items: center;
    gap: 8px;
    width: calc(var(--left) - 54px);
  }
  .logo-text i,
  .logo {
    width: 18px;
    height: 18px;
    border-radius: 50%;
    background: conic-gradient(var(--accent), var(--accent-2), var(--accent));
    display: inline-block;
  }
  .search {
    flex: 0 1 460px;
  }
  .search input {
    width: 100%;
  }
  .side {
    grid-area: side;
    min-height: 0;
  }
  .main {
    grid-area: main;
    min-width: 0;
    min-height: 0;
    padding: 16px 18px 0;
    display: flex;
    flex-direction: column;
  }
  .right {
    grid-area: right;
    min-height: 0;
    min-width: 0;
  }
  .bottom {
    grid-area: bottom;
  }
  .gutter {
    cursor: col-resize;
  }
  .gutter:nth-of-type(1) {
    grid-area: g1;
  }
  .gutter:hover {
    background: color-mix(in srgb, var(--accent) 35%, transparent);
  }
  .webpanel {
    padding: 14px;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .webart {
    aspect-ratio: 1;
    border-radius: 14px;
    display: grid;
    place-items: center;
    font-size: 64px;
    color: #fff;
    background: linear-gradient(135deg, #fa2d48, #3a0d16);
  }
  .webart.yt {
    background: linear-gradient(135deg, #ff0033, #2a0008);
  }
  .toasts {
    position: fixed;
    left: 50%;
    bottom: 100px;
    transform: translateX(-50%);
    display: flex;
    flex-direction: column;
    gap: 6px;
    z-index: 150;
    pointer-events: none;
  }
  .toast {
    background: var(--bg-2);
    border: 1px solid var(--line);
    padding: 9px 16px;
    border-radius: 10px;
    box-shadow: 0 10px 30px rgb(0 0 0 / 0.45);
    max-width: 560px;
  }
  .toast.error {
    border-color: color-mix(in srgb, var(--danger) 60%, transparent);
  }
  .fatal {
    height: 100vh;
    display: grid;
    place-content: center;
    text-align: center;
    color: var(--muted);
  }
  .fatal h2 {
    color: var(--text);
  }
  .fatal .logo {
    width: 48px;
    height: 48px;
    animation: spin 1.2s linear infinite;
  }
  @keyframes spin {
    to {
      transform: rotate(1turn);
    }
  }
</style>
