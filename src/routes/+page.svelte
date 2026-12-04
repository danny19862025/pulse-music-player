<script lang="ts">
  import { onMount } from "svelte";
  import { getCurrentWebview } from "@tauri-apps/api/webview";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { onMiniCommand, sendMiniState, toggleMiniPlayer, type MiniState } from "../lib/mini";
  import { applyTheme, comboOf, prefs, vividColor, type Action } from "../lib/prefs.svelte";
  import { capturingShortcut } from "../lib/shortcuts.svelte";
  import { api, artUrl } from "../lib/api";
  import ContextMenu from "../lib/components/ContextMenu.svelte";
  import NowPlaying from "../lib/components/NowPlaying.svelte";
  import PlayerBar from "../lib/components/PlayerBar.svelte";
  import About, { openAbout } from "../lib/components/About.svelte";
  import Prompt from "../lib/components/Prompt.svelte";
  import Sidebar from "../lib/components/Sidebar.svelte";
  import Icon from "../lib/components/Icon.svelte";
  import HomeView from "../lib/views/HomeView.svelte";
  import { platformById } from "../lib/platforms";
  import { init, nav, player, serverPlayer, sources, toasts } from "../lib/state.svelte";
  import AlbumView from "../lib/views/AlbumView.svelte";
  import AlbumsView from "../lib/views/AlbumsView.svelte";
  import ArtistView from "../lib/views/ArtistView.svelte";
  import ArtistsView from "../lib/views/ArtistsView.svelte";
  import PlaylistView from "../lib/views/PlaylistView.svelte";
  import SearchView from "../lib/views/SearchView.svelte";
  import ServerView from "../lib/views/ServerView.svelte";
  import SettingsView from "../lib/views/SettingsView.svelte";
  import SourceView from "../lib/views/SourceView.svelte";
  import SpotifyListView from "../lib/views/SpotifyListView.svelte";
  import SpotifyView from "../lib/views/SpotifyView.svelte";
  import SpotifyDevices from "../lib/components/SpotifyDevices.svelte";
  import SpotifyNowPlaying from "../lib/components/SpotifyNowPlaying.svelte";
  import SpotifyPlayerBar from "../lib/components/SpotifyPlayerBar.svelte";
  import WebAppBar from "../lib/components/WebAppBar.svelte";
  import WebAppView from "../lib/views/WebAppView.svelte";
  import { initWebApps, isWebApp, web, WEB_NAME, webapps, wTry } from "../lib/webapps.svelte";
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

  // Panel sizes and visibility come from the saved layout (see prefs.svelte.ts).
  const left = $derived(prefs.layout.showLeft ? prefs.layout.left : 0);
  const right = $derived(prefs.layout.showRight ? prefs.layout.right : 0);

  onMount(async () => {
    try {
      // Dev only: outside Tauri, use a fake backend so the UI can be checked in a browser.
      if (import.meta.env.DEV && !("__TAURI_INTERNALS__" in window && (window as any).__TAURI_INTERNALS__?.invoke)) {
        (await import("../lib/mock")).installMocks();
      }
      await init();
      prefs.load((await api.settings()).ui);
      await initSpotify();
      await initWebApps();
      await initYouTube();
      watchWebsiteTab();
      ready = true;
    } catch (e) {
      error = String(e);
    }
  });

  // The search bar searches the platform you're browsing.
  const plat = $derived(platformById(nav.platform));
  const isHome = $derived(nav.view.kind === "home");
  function submitSearch(e: Event) {
    e.preventDefault();
    const q = query.trim();
    if (!q || !plat) return;
    if (plat.id === "local") return onSearch();
    nav.go({ kind: "source", id: plat.id, tab: "search", q }, true);
  }
  function clearSearch() {
    query = "";
    if (plat?.id === "local") onSearch();
    searchEl?.focus();
  }

  function onSearch() {
    if (plat && plat.id !== "local") return; // other platforms search on Enter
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
        if (side === "left") prefs.layout.left = Math.max(180, Math.min(420, ev.clientX));
        else prefs.layout.right = Math.max(260, Math.min(560, innerWidth - ev.clientX));
      };
      const up = () => {
        prefs.save();
        el.removeEventListener("pointermove", move);
        el.removeEventListener("pointerup", up);
      };
      el.addEventListener("pointermove", move);
      el.addEventListener("pointerup", up);
    };
  }

  // Controls for whichever source is active (local, your server, Spotify or YouTube).
  const control = {
    toggle: () => (ytApi ? ytPlayer.toggle() : spotifyActive ? spTry(sp.toggle()) : lp.cmd.toggle()),
    next: () => (ytApi ? ytPlayer.next() : spotifyActive ? spTry(sp.next()) : lp.cmd.next()),
    previous: () => (ytApi ? ytPlayer.previous() : spotifyActive ? spTry(sp.previous()) : lp.cmd.previous()),
    seekBy: (d: number) =>
      ytApi
        ? ytPlayer.seek(Math.max(0, ytPlayer.position + d))
        : spotifyActive
          ? spTry(sp.seek((spotify.position + d) * 1000))
          : lp.cmd.seek(Math.max(0, lp.position + d)),
    volumeBy: (d: number) =>
      ytApi
        ? ytPlayer.setVolume(Math.min(100, Math.max(0, ytPlayer.volume + d * 100)))
        : spotifyActive
          ? spTry(sp.volume(Math.min(100, Math.max(0, (spotify.state?.device?.volume_percent ?? 50) + d * 100))))
          : lp.cmd.setVolume(Math.min(1, Math.max(0, lp.snap.volume + d))),
  };

  const run: Record<Action, () => unknown> = {
    togglePlay: control.toggle,
    next: control.next,
    previous: control.previous,
    seekForward: () => control.seekBy(5),
    seekBack: () => control.seekBy(-5),
    volumeUp: () => control.volumeBy(0.05),
    volumeDown: () => control.volumeBy(-0.05),
    shuffle: () => lp.cmd.setShuffle(!lp.snap.shuffle),
    repeat: () => lp.cmd.setRepeat(({ off: "all", all: "one", one: "off" } as const)[lp.snap.repeat]),
    search: () => (searchEl?.focus(), searchEl?.select()),
    back: () => nav.back(),
    miniPlayer: () => toggleMini(),
    toggleSidebar: () => ((prefs.layout.showLeft = !prefs.layout.showLeft), prefs.save()),
    togglePanel: () => ((prefs.layout.showRight = !prefs.layout.showRight), prefs.save()),
    preset1: () => prefs.presets[0] && prefs.applyPreset(prefs.presets[0]),
    preset2: () => prefs.presets[1] && prefs.applyPreset(prefs.presets[1]),
    preset3: () => prefs.presets[2] && prefs.applyPreset(prefs.presets[2]),
    preset4: () => prefs.presets[3] && prefs.applyPreset(prefs.presets[3]),
    settings: () => nav.go({ kind: "settings" }, true),
  };

  function keys(e: KeyboardEvent) {
    if (capturingShortcut.active) return; // the Shortcuts editor is recording a key
    const typing = (e.target as HTMLElement)?.matches?.("input, select, textarea, [contenteditable]");
    if (e.key === "Escape" && typing) return (e.target as HTMLElement).blur();
    const combo = comboOf(e);
    if (!combo) return;
    // While typing, only modifier shortcuts work (so letters and arrows edit text).
    if (typing && !e.ctrlKey && !e.altKey) return;
    const action = (Object.keys(prefs.keys) as Action[]).find((a) => prefs.keys[a] === combo);
    if (action) {
      e.preventDefault();
      run[action]();
    } else if (combo === "Backspace" && !typing) nav.back();
  }

  // Whichever source is active owns the player bar, right panel and Space key.
  const activeId = $derived(sources.list.find((s) => s.active)?.id);
  const spotifyActive = $derived(activeId === "spotify");
  // Pulse's own player in charge: your server's when it's active, otherwise the local one.
  const lp = $derived(activeId === "server" ? serverPlayer : player);
  // YouTube's API player in use (its official player shows in the right panel).
  const ytApi = $derived(ytPlayer.shown);
  const webActive = $derived(isWebApp(activeId) && !(activeId === "youtube" && ytApi) ? activeId : null);
  const cover = $derived(
    ytApi ? (ytPlayer.current?.thumbnail ?? null) : spotifyActive ? img(spotify.state?.item?.album?.images, 300) : artUrl(lp.snap.track?.artwork),
  );
  const ambient = $derived(prefs.theme.ambient ? cover : null);

  // Apply the theme live; tint the accent from the cover when that option is on.
  $effect(() => applyTheme(prefs.theme, prefs.artAccent, plat?.color ?? null));
  $effect(() => {
    const url = cover;
    if (!prefs.theme.accentFromArt || !url) return void (prefs.artAccent = null);
    let cancelled = false;
    vividColor(url).then((c) => !cancelled && (prefs.artAccent = c));
    return () => (cancelled = true);
  });
  // Interface size = WebView zoom (scales everything crisply).
  $effect(() => {
    const z = prefs.theme.scale;
    if ("__TAURI_INTERNALS__" in window) getCurrentWebview().setZoom(z).catch(() => {});
    else document.documentElement.style.zoom = String(z); // browser preview
  });

  // ───────── mini player: the main window owns playback and feeds the mini window ─────────
  const toggleMini = () => toggleMiniPlayer();
  const miniState = $derived<MiniState>(
    ytApi
      ? { source: "youtube", title: ytPlayer.current?.title ?? null, artist: ytPlayer.current?.channel ?? null, art: ytPlayer.current?.thumbnail ?? null, playing: ytPlayer.playing, position: ytPlayer.position, duration: ytPlayer.duration, theme: prefs.theme, artAccent: prefs.artAccent }
      : spotifyActive
        ? { source: "spotify", title: spotify.state?.item?.name ?? null, artist: spotify.state?.item?.artists.map((a) => a.name).join(", ") ?? null, art: img(spotify.state?.item?.album?.images, 160), playing: !!spotify.state?.is_playing, position: spotify.position, duration: (spotify.state?.item?.duration_ms ?? 0) / 1000, theme: prefs.theme, artAccent: prefs.artAccent }
        : webActive
          ? { source: webActive, title: WEB_NAME[webActive], artist: "Playing in its section", art: null, playing: web.of(webActive).playing, position: 0, duration: 0, theme: prefs.theme, artAccent: prefs.artAccent }
          : { source: lp.source, title: lp.snap.track?.title ?? null, artist: lp.snap.track?.artist ?? null, art: artUrl(lp.snap.track?.artwork), playing: lp.playing, position: lp.position, duration: lp.duration, theme: prefs.theme, artAccent: prefs.artAccent },
  );
  $effect(() => sendMiniState($state.snapshot(miniState) as MiniState));

  // Taskbar thumbnail buttons (Windows): keep the icon in sync and run clicks.
  $effect(() => {
    const playing = miniState.playing;
    if ("__TAURI_INTERNALS__" in window) invoke("taskbar_set_playing", { playing }).catch(() => {});
  });
  onMount(() => {
    const un = listen<"previous" | "togglePlay" | "next">("taskbar://command", (e) => {
      if (e.payload === "togglePlay") control.toggle();
      else if (e.payload === "next") control.next();
      else control.previous();
    });
    return () => void un.then((f) => f());
  });
  onMount(() => {
    const un = onMiniCommand(async (cmd, arg) => {
      if (cmd === "togglePlay") control.toggle();
      else if (cmd === "next") control.next();
      else if (cmd === "previous") control.previous();
      else if (cmd === "seek" && arg !== undefined) {
        const cur = ytApi ? ytPlayer.position : spotifyActive ? spotify.position : lp.position;
        control.seekBy(arg - cur);
      } else if (cmd === "showMain") {
        if (arg === -1) return sendMiniState($state.snapshot(miniState) as MiniState); // mini just opened
        const w = getCurrentWindow();
        await w.unminimize().catch(() => {});
        await w.show().catch(() => {});
        await w.setFocus().catch(() => {});
      }
    });
    return () => void un.then((f) => f());
  });
</script>

<svelte:window onkeydown={keys} onmouseup={(e) => e.button === 3 && nav.back()} />

{#if error}
  <div class="fatal">
    <h2>Pulse couldn't start</h2>
    <p>{error}</p>
  </div>
{:else if !ready}
  <div class="fatal"><div class="logo"></div></div>
{:else}
  <div class="app" class:no-left={!prefs.layout.showLeft} class:no-right={!prefs.layout.showRight} style:--left="{left}px" style:--right="{right}px">
    <div class="ambient" style:background-image={ambient ? `url("${ambient}")` : "none"}></div>

    {#if isHome}
      <div class="home"><HomeView playing={miniState.playing} /></div>
    {/if}
    <header class="top">
      <button class="back" aria-label="Back" disabled={nav.stack.length < 2} onclick={() => nav.back()}>‹</button>
      {#if plat?.search}
        <form class="search" onsubmit={submitSearch} role="search">
          <Icon name="search" size={17} />
          <input
            bind:this={searchEl}
            bind:value={query}
            oninput={onSearch}
            placeholder="{plat.search}  (Ctrl+F)"
            aria-label="Search"
            spellcheck="false"
          />
          {#if query}<button type="button" class="clear" aria-label="Clear search" onclick={clearSearch}>✕</button>{/if}
          <button class="go" type="submit">Search</button>
        </form>
      {:else if plat}
        <div class="title">{plat.name}</div>
      {/if}
      <button class="about" onclick={openAbout}>About</button>
    </header>

    <div class="side"><Sidebar playing={miniState.playing} /></div>
    <div class="gutter" role="separator" aria-orientation="vertical" onpointerdown={drag("left")}></div>
    <main class="main">
      {#key nav.view}
        {#if nav.view.kind === "home"}<div></div>
        {:else if nav.view.kind === "albums"}<AlbumsView />
        {:else if nav.view.kind === "recent"}<AlbumsView recent />
        {:else if nav.view.kind === "album"}<AlbumView album={nav.view.album} />
        {:else if nav.view.kind === "artists"}<ArtistsView />
        {:else if nav.view.kind === "artist"}<ArtistView name={nav.view.name} />
        {:else if nav.view.kind === "tracks"}<TracksView />
        {:else if nav.view.kind === "playlist"}<PlaylistView id={nav.view.id} />
        {:else if nav.view.kind === "search"}<SearchView query={nav.view.query} />
        {:else if nav.view.kind === "settings"}<SettingsView />
        {:else if nav.view.kind === "source" && nav.view.id === "spotify"}<SpotifyView tab={nav.view.tab} q={nav.view.q} />
        {:else if nav.view.kind === "source" && nav.view.id === "youtube"}<YouTubeView tab={nav.view.tab} q={nav.view.q} />
        {:else if nav.view.kind === "source" && nav.view.id === "apple"}<WebAppView id="apple" />
        {:else if nav.view.kind === "source" && nav.view.id === "soundcloud"}<WebAppView id="soundcloud" />
        {:else if nav.view.kind === "source" && nav.view.id === "server"}<ServerView tab={nav.view.tab} q={nav.view.q} />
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
          <div class="webart" class:yt={webActive === "youtube"} class:sc={webActive === "soundcloud"}>{webActive === "youtube" ? "▶" : webActive === "soundcloud" ? "☁" : "♪"}</div>
          <b>{WEB_NAME[webActive]}</b>
          <p class="muted">Its queue and controls are in its section.</p>
          <button class="ghost" onclick={() => nav.go({ kind: "source", id: webActive! }, true)}>Show {WEB_NAME[webActive]}</button>
        </aside>
      {:else}<NowPlaying p={lp} />{/if}
    </div>
    <div class="bottom">
      {#if ytApi}<YouTubeBar />{:else if spotifyActive}<SpotifyPlayerBar />{:else if webActive}<WebAppBar id={webActive} />{:else}<PlayerBar p={lp} />{/if}
    </div>
  </div>

  <div class="toasts" aria-live="polite">
    {#each toasts.list as t (t.id)}<div class="toast" class:error={t.kind === "error"}>{t.text}</div>{/each}
  </div>
  <ContextMenu />
  <Prompt />
  <About />
  <SpotifyDevices />
{/if}

<style>
  .app {
    display: grid;
    grid-template-columns: var(--left) 6px 1fr 6px var(--right);
    grid-template-rows: 64px 1fr 84px;
    grid-template-areas:
      "side g1 top g2 right"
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
    padding: 0 18px;
    border-bottom: 1px solid var(--line);
    min-width: 0;
  }
  /* the start page covers everything except the player bar */
  .home {
    grid-area: 1 / 1 / 3 / -1;
    z-index: 3;
    background: var(--bg);
    min-height: 0;
  }
  .title {
    font-weight: 700;
    font-size: 15px;
  }
  .about {
    margin-left: auto;
    flex: none;
    font-size: 13px;
    font-weight: 600;
    padding: 7px 14px;
    border-radius: 999px;
    border: 1px solid var(--line);
    background: var(--panel);
  }
  .about:hover {
    border-color: var(--accent);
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
  .logo {
    width: 18px;
    height: 18px;
    border-radius: 50%;
    background: conic-gradient(var(--accent), var(--accent-2), var(--accent));
    display: inline-block;
  }
  .search {
    flex: 0 1 620px;
    display: flex;
    align-items: center;
    gap: 2px;
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: 999px;
    padding: 4px 5px 4px 14px;
    color: var(--muted);
    transition:
      border-color 0.15s,
      box-shadow 0.15s;
  }
  .search:focus-within {
    border-color: color-mix(in srgb, var(--accent) 65%, transparent);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--accent) 15%, transparent);
  }
  .search input {
    flex: 1;
    min-width: 0;
    border: 0;
    background: transparent;
    padding: 7px 10px;
    outline: none;
    color: var(--text);
  }
  .search input:focus-visible {
    outline: none;
  }
  .clear {
    width: 28px;
    height: 28px;
    border-radius: 50%;
    font-size: 12px;
  }
  .clear:hover {
    background: var(--panel);
    color: var(--text);
  }
  .go {
    padding: 7px 16px;
    border-radius: 999px;
    background: var(--accent);
    color: var(--on-accent, #fff);
    font-weight: 600;
    font-size: 13px;
  }
  .go:hover {
    filter: brightness(1.08);
  }
  .side {
    grid-area: side;
    min-height: 0;
    background: color-mix(in srgb, var(--bg) 70%, transparent);
    border-right: 1px solid var(--line);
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
    border-left: 1px solid var(--line);
  }
  .bottom {
    grid-area: bottom;
  }
  .gutter {
    cursor: col-resize;
  }
  .no-left .side,
  .no-left .gutter:nth-of-type(1),
  .no-right .right,
  .no-right .gutter:nth-of-type(2) {
    display: none;
  }
  .no-left {
    grid-template-columns: 0 0 1fr 6px var(--right);
  }
  .no-right {
    grid-template-columns: var(--left) 6px 1fr 0 0;
  }
  .no-left.no-right {
    grid-template-columns: 0 0 1fr 0 0;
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
  .webart.sc {
    background: linear-gradient(135deg, #ff5500, #2a0e00);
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
