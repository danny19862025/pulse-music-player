<!-- The Spotify section: set up → sign in → browse. Separate from the local library. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { api } from "../api";
  import SpotifyTracks from "../components/SpotifyTracks.svelte";
  import { img, sp, spTry, spotify, type SpAlbum, type SpPlaylist, type SpSearch, type SpTrack } from "../spotify.svelte";
  import { attempt, nav, sources, toasts } from "../state.svelte";

  const status = $derived(sources.get("spotify"));
  type Tab = "playlists" | "albums" | "liked" | "search";
  let tab = $state<Tab>("playlists");

  // ───────── setup ─────────
  let clientId = $state("");
  let signingIn = $state(false);
  async function saveClientId() {
    const id = clientId.trim();
    if (!/^[0-9a-f]{32}$/i.test(id)) {
      toasts.show("That doesn't look like a Spotify Client ID (32 letters and digits).", "error");
      return;
    }
    const svc = await api.services();
    svc.spotify.clientId = id;
    await attempt(api.setServices(svc));
    clientId = "";
    await sources.refresh();
    idInfo = await sp.clientIdInfo();
  }
  async function signIn() {
    signingIn = true;
    const ok = (await spTry(sp.signIn())) !== undefined;
    signingIn = false;
    if (ok) {
      toasts.show("Connected to Spotify");
      await sources.refresh();
    }
  }
  async function disconnect() {
    if (!confirm("Disconnect Spotify? Your sign-in is removed from Windows Credential Manager.")) return;
    await spTry(sp.disconnect());
    await sources.refresh();
  }
  /** Go back to the built-in Client ID (or none). A sign-in belongs to one Client ID, so sign out too. */
  async function clearOverride() {
    const svc = await api.services();
    svc.spotify.clientId = null;
    await attempt(api.setServices(svc));
    await sp.disconnect();
    await sources.refresh();
    idInfo = await sp.clientIdInfo();
  }

  // Is a Client ID built into this copy of the app (spotify.local.json)?
  let idInfo = $state<{ builtIn: boolean; overridden: boolean }>({ builtIn: false, overridden: false });
  $effect(() => {
    void status?.configured;
    untrack(() => sp.clientIdInfo().then((i) => (idInfo = i)));
  });

  // ───────── browse (each list loads page by page) ─────────
  let playlists = $state<SpPlaylist[]>([]);
  let albums = $state<SpAlbum[]>([]);
  let liked = $state<SpTrack[]>([]);
  let more = $state<Record<Tab, boolean>>({ playlists: false, albums: false, liked: false, search: false });
  let loading = $state(false);
  let me = $state<string | null>(null);

  async function load(t: Tab, reset = false) {
    if (loading) return;
    loading = true;
    if (t === "playlists") {
      const p = await spTry(sp.playlists(reset ? 0 : playlists.length));
      if (p) {
        playlists = reset ? p.items : [...playlists, ...p.items];
        more.playlists = !!p.next;
      }
    } else if (t === "albums") {
      const p = await spTry(sp.savedAlbums(reset ? 0 : albums.length));
      if (p) {
        albums = (reset ? [] : albums).concat(p.items.map((x) => x.album));
        more.albums = !!p.next;
      }
    } else if (t === "liked") {
      const p = await spTry(sp.savedTracks(reset ? 0 : liked.length));
      if (p) {
        liked = (reset ? [] : liked).concat(p.items.map((x) => x.track));
        more.liked = !!p.next;
      }
    }
    loading = false;
  }

  // Only "became connected" should trigger loading; untrack so the loader's own
  // state (loading, lists) can't re-trigger this effect in a loop.
  $effect(() => {
    if (status?.connected) {
      untrack(() => {
        sp.me().then((m) => (me = m.display_name)).catch(() => {});
        load("playlists", true);
      });
    }
  });
  function show(t: Tab) {
    tab = t;
    if (t === "albums" && !albums.length) load("albums", true);
    if (t === "liked" && !liked.length) load("liked", true);
  }

  // ───────── search (10 results per type is Spotify's limit for personal apps) ─────────
  let q = $state("");
  let results = $state<SpSearch | null>(null);
  let timer: ReturnType<typeof setTimeout>;
  function onSearch() {
    clearTimeout(timer);
    const query = q.trim();
    if (!query) return (results = null);
    timer = setTimeout(async () => (results = (await spTry(sp.search(query))) ?? null), 350);
  }

  const openPlaylist = (p: SpPlaylist) => p.id && nav.go({ kind: "spotify-list", list: "playlist", id: p.id, title: p.name });
  const openAlbum = (a: SpAlbum) => a.id && nav.go({ kind: "spotify-list", list: "album", id: a.id, title: a.name });
  const likedUris = $derived(liked.map((t) => t.uri).filter((u): u is string => !!u));
</script>

<div class="view sp">
  <header>
    <small class="kicker">Source</small>
    <h1>Spotify</h1>
    {#if status?.connected}
      <p class="sub">
        Signed in{me ? ` as ${me}` : ""} · playback runs in the Spotify app
        {#if spotify.state?.device}(on <b>{spotify.state.device.name}</b>){/if}
        · <button class="link" onclick={() => (spotify.devicePicker = true)}>Choose device</button>
        · <button class="link" onclick={disconnect}>Disconnect</button>
      </p>
    {:else}
      <p class="sub">Browse your Spotify library here and control the Spotify app, using Spotify's official API only.</p>
    {/if}
  </header>

  {#if !status?.connected}
    <div class="scroll card">
      {#if status?.configured}
        <!-- The normal case: just a login prompt -->
        <div class="login">
          <h2>Sign in to Spotify</h2>
          <p class="muted">Spotify's login page opens in your browser. Approve it, and you'll be brought back here.</p>
          <button class="primary spotify big" disabled={signingIn} onclick={signIn}>
            {signingIn ? "Waiting for your browser…" : "Sign in with Spotify"}
          </button>
          {#if signingIn}<p class="hint">Finish signing in in your browser. This waits up to 5 minutes.</p>{/if}
          <ul class="hint">
            <li>Read-only access to your playlists and saved music, plus playback control. Resonance can't change your library.</li>
            <li>Resonance never sees your password. The sign-in is kept in Windows Credential Manager.</li>
            <li>Spotify Premium is required to control playback.</li>
          </ul>
        </div>
      {:else}
        <!-- No Client ID built into this copy of the app yet -->
        <h2>One-time developer setup</h2>
        <p class="muted">
          Spotify only allows registered apps to sign in. Register Resonance once under your Spotify account. After
          that, this screen is just a “Sign in” button.
        </p>
        <ol>
          <li>Open the <button class="link" onclick={() => sp.open("https://developer.spotify.com/dashboard")}>Spotify Developer Dashboard</button> and log in.</li>
          <li>Click <b>Create app</b>. Use any name, e.g. “Resonance (personal)”.</li>
          <li>Add the Redirect URI <code>http://127.0.0.1:43821/callback</code> exactly.</li>
          <li>Tick <b>Web API</b>, accept Spotify's terms, and save. Then copy the app's <b>Client ID</b>. You don't need the secret.</li>
          <li>
            Create <code>src-tauri/spotify.local.json</code> containing <code>{`{ "clientId": "…" }`}</code> (see
            <code>spotify.local.example.json</code>) and rebuild. That file is git-ignored.
          </li>
        </ol>
      {/if}

      <details class="advanced" open={!status?.configured}>
        <summary>Advanced: Client ID</summary>
        <p class="hint">
          {#if idInfo.overridden}
            Using a Client ID saved in settings{idInfo.builtIn ? " instead of the built-in one" : ""}.
          {:else if idInfo.builtIn}
            Using the Client ID built into this copy of Resonance.
          {:else}
            No Client ID is built in. You can paste one here instead of rebuilding.
          {/if}
        </p>
        <form class="row" onsubmit={(e) => (e.preventDefault(), saveClientId())}>
          <input bind:value={clientId} placeholder="32-character Client ID" spellcheck="false" autocomplete="off" />
          <button class="ghost" type="submit">Use this ID</button>
          {#if idInfo.overridden}
            <button class="ghost" type="button" onclick={clearOverride}>{idInfo.builtIn ? "Use built-in ID" : "Remove"}</button>
          {/if}
        </form>
        <p class="hint">A Client ID is a public app identifier, not a password.</p>
      </details>
    </div>
  {:else}
    <div class="tabs">
      <button class:on={tab === "playlists"} onclick={() => show("playlists")}>Playlists</button>
      <button class:on={tab === "albums"} onclick={() => show("albums")}>Albums</button>
      <button class:on={tab === "liked"} onclick={() => show("liked")}>Liked songs</button>
      <button class:on={tab === "search"} onclick={() => show("search")}>Search</button>
    </div>

    <div class="scroll">
      {#if tab === "playlists"}
        <div class="grid">
          {#each playlists as p (p.id)}
            <div class="tile" role="button" tabindex="0" onclick={() => openPlaylist(p)} onkeydown={(e) => e.key === "Enter" && openPlaylist(p)}>
              <div class="art">
                {#if img(p.images)}<img src={img(p.images)} alt="" loading="lazy" />{/if}
                <button class="play" aria-label="Play {p.name}" onclick={(e) => (e.stopPropagation(), p.uri && spTry(sp.play({ contextUri: p.uri })))}>▶</button>
              </div>
              <b>{p.name}</b><small>{p.owner.display_name ?? ""}{p.items?.total != null ? ` · ${p.items.total} tracks` : ""}</small>
            </div>
          {/each}
        </div>
        {#if more.playlists}<button class="ghost more" disabled={loading} onclick={() => load("playlists")}>Load more</button>{/if}
      {:else if tab === "albums"}
        <div class="grid">
          {#each albums as a (a.id)}
            <div class="tile" role="button" tabindex="0" onclick={() => openAlbum(a)} onkeydown={(e) => e.key === "Enter" && openAlbum(a)}>
              <div class="art">
                {#if img(a.images)}<img src={img(a.images)} alt="" loading="lazy" />{/if}
                <button class="play" aria-label="Play {a.name}" onclick={(e) => (e.stopPropagation(), a.uri && spTry(sp.play({ contextUri: a.uri })))}>▶</button>
              </div>
              <b>{a.name}</b><small>{a.artists.map((x) => x.name).join(", ")}</small>
            </div>
          {/each}
        </div>
        {#if more.albums}<button class="ghost more" disabled={loading} onclick={() => load("albums")}>Load more</button>{/if}
      {:else if tab === "liked"}
        <SpotifyTracks tracks={liked} onplay={(i) => spTry(sp.play({ uris: likedUris.slice(i, i + 100) }))} />
        {#if more.liked}<button class="ghost more" disabled={loading} onclick={() => load("liked")}>Load more</button>{/if}
      {:else}
        <input class="search" bind:value={q} oninput={onSearch} placeholder="Search Spotify…" spellcheck="false" />
        {#if results}
          {#if results.tracks?.items.length}
            <h2>Songs</h2>
            <SpotifyTracks
              tracks={results.tracks.items}
              onplay={(i) => spTry(sp.play({ uris: results!.tracks!.items.map((t) => t.uri!).filter(Boolean).slice(i) }))}
            />
          {/if}
          {#if results.albums?.items.length}
            <h2>Albums</h2>
            <div class="grid">
              {#each results.albums.items as a (a.id)}
                <div class="tile" role="button" tabindex="0" onclick={() => openAlbum(a)} onkeydown={(e) => e.key === "Enter" && openAlbum(a)}>
                  <div class="art">{#if img(a.images)}<img src={img(a.images)} alt="" loading="lazy" />{/if}</div>
                  <b>{a.name}</b><small>{a.artists.map((x) => x.name).join(", ")}</small>
                </div>
              {/each}
            </div>
          {/if}
          {#if results.playlists?.items.some(Boolean)}
            <h2>Playlists</h2>
            <div class="grid">
              {#each results.playlists.items.filter((p): p is SpPlaylist => !!p) as p (p.id)}
                <div class="tile" role="button" tabindex="0" onclick={() => openPlaylist(p)} onkeydown={(e) => e.key === "Enter" && openPlaylist(p)}>
                  <div class="art">{#if img(p.images)}<img src={img(p.images)} alt="" loading="lazy" />{/if}</div>
                  <b>{p.name}</b><small>{p.owner.display_name ?? ""}</small>
                </div>
              {/each}
            </div>
          {/if}
        {/if}
      {/if}
    </div>
  {/if}
</div>

<style>
  .sp {
    --spotify: #1ed760;
  }
  .kicker {
    text-transform: uppercase;
    letter-spacing: 1px;
    color: var(--muted);
    font-size: 11px;
  }
  .link {
    color: var(--spotify);
  }
  .link:hover {
    text-decoration: underline;
  }
  .scroll {
    overflow-y: auto;
    flex: 1;
    padding-right: 6px;
  }
  .card {
    max-width: 680px;
    line-height: 1.6;
  }
  .card h2,
  h2 {
    font-size: 15px;
    margin: 16px 0 8px;
  }
  ol,
  ul {
    padding-left: 20px;
    color: var(--muted);
  }
  code {
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: 5px;
    padding: 1px 6px;
    color: var(--text);
    user-select: all;
  }
  .row {
    display: flex;
    gap: 8px;
    align-items: center;
    margin: 10px 0;
  }
  .row input {
    flex: 1;
    max-width: 380px;
    font-family: "Cascadia Code", Consolas, monospace;
  }
  .hint {
    color: var(--muted);
    font-size: 12.5px;
  }
  .primary.spotify {
    background: var(--spotify);
    color: #000;
  }
  .tabs button.on {
    background: var(--spotify);
    border-color: var(--spotify);
    color: #000;
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
    gap: 16px;
  }
  .tile {
    cursor: pointer;
    min-width: 0;
  }
  .art {
    position: relative;
    aspect-ratio: 1;
    border-radius: var(--radius);
    overflow: hidden;
    background: linear-gradient(135deg, #1ed76055, #121212);
    box-shadow: 0 8px 24px rgb(0 0 0 / 0.35);
  }
  .art img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .play {
    position: absolute;
    right: 8px;
    bottom: 8px;
    width: 38px;
    height: 38px;
    border-radius: 50%;
    background: var(--spotify);
    color: #000;
    opacity: 0;
    transition: 0.18s;
  }
  .tile:hover .play {
    opacity: 1;
  }
  .tile b,
  .tile small {
    display: block;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .tile b {
    margin-top: 8px;
  }
  .tile small {
    color: var(--muted);
  }
  .more {
    margin: 14px 0;
  }
  .login {
    text-align: center;
    max-width: 460px;
    margin: 40px auto 10px;
  }
  .login ul {
    text-align: left;
    margin-top: 22px;
  }
  .big {
    font-size: 15px;
    padding: 11px 26px;
    margin-top: 10px;
  }
  .advanced {
    margin-top: 26px;
    border-top: 1px solid var(--line);
    padding-top: 12px;
  }
  .advanced summary {
    cursor: pointer;
    color: var(--muted);
    font-size: 12.5px;
  }
  .search {
    width: 100%;
    max-width: 460px;
    margin-bottom: 8px;
  }
</style>
