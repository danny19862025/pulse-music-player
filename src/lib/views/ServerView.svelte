<!-- My server: your own Jellyfin or Navidrome/Subsonic server. Browsing uses the
     server's API; playback runs in Resonance's engine with its own server queue. -->
<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { server, type AlbumSort, type CmdError, type SAlbum, type SArtist, type ServerInfo, type ServerKind, type SPlaylist, type Track } from "../api";
  import Cover from "../components/Cover.svelte";
  import TrackList from "../components/TrackList.svelte";
  import { serverPlayer, sources, toasts } from "../state.svelte";

  let info = $state<ServerInfo | null>(null);

  // ── connect form ──
  let kind = $state<ServerKind>("subsonic");
  let url = $state("");
  let username = $state("");
  let password = $state("");
  let insecure = $state(false);
  let allowInsecure = $state(false);
  let urlError = $state("");
  let connecting = $state(false);

  // ── browsing ──
  type Tab = "albums" | "artists" | "playlists" | "search";
  type Open =
    | { kind: "album"; album: SAlbum }
    | { kind: "artist"; artist: SArtist }
    | { kind: "playlist"; playlist: SPlaylist };
  let tab = $state<Tab>("albums");
  let sort = $state<AlbumSort>("newest");
  let albums = $state<SAlbum[]>([]);
  let albumsDone = $state(false);
  let artists = $state<SArtist[]>([]);
  let playlists = $state<SPlaylist[]>([]);
  let open = $state<Open | null>(null);
  let openTracks = $state<Track[]>([]);
  let openAlbums = $state<SAlbum[]>([]);
  let q = $state("");
  let results = $state<{ artists: SArtist[]; albums: SAlbum[]; tracks: Track[] } | null>(null);
  let loading = $state(false);
  const PAGE = 60;

  const errMsg = (e: unknown) => (e && typeof e === "object" && "message" in e ? (e as CmdError).message : String(e));

  /** Run a server call; show failures, and drop back to the sign-in form if the login expired. */
  async function sTry<T>(p: Promise<T>): Promise<T | undefined> {
    loading = true;
    try {
      return await p;
    } catch (e) {
      toasts.show(errMsg(e), "error", 6000);
      if ((e as CmdError)?.kind === "needsReauth") await refresh();
      return undefined;
    } finally {
      loading = false;
    }
  }

  async function refresh() {
    info = await server.info();
    if (info.kind) kind = info.kind;
    if (info.url && !url) url = info.url;
    if (info.username && !username) username = info.username;
  }

  onMount(async () => {
    await refresh();
    if (info?.connected) loadAlbums();
  });

  // Live check of the address: say if the login would travel unencrypted.
  let checkTimer: ReturnType<typeof setTimeout>;
  $effect(() => {
    const u = url;
    clearTimeout(checkTimer);
    if (!u.trim()) {
      insecure = false;
      urlError = "";
      return;
    }
    checkTimer = setTimeout(async () => {
      try {
        const r = await server.checkUrl(u);
        untrack(() => {
          insecure = r.insecure;
          urlError = "";
        });
      } catch (e) {
        urlError = errMsg(e);
      }
    }, 300);
  });

  async function connect(e: Event) {
    e.preventDefault();
    connecting = true;
    try {
      info = await server.connect(kind, url, username, password, allowInsecure);
      password = "";
      toasts.show(`Connected to your ${kind === "jellyfin" ? "Jellyfin" : "Subsonic"} server`);
      await sources.refresh();
      albums = [];
      albumsDone = false;
      loadAlbums();
    } catch (e) {
      toasts.show(errMsg(e), "error", 7000);
    } finally {
      connecting = false;
    }
  }

  async function disconnect() {
    await sTry(server.disconnect());
    await refresh();
    await sources.refresh();
    albums = artists = playlists = [];
    open = null;
    results = null;
  }

  async function loadAlbums(more = false) {
    const offset = more ? albums.length : 0;
    const page = await sTry(server.albums(sort, offset, PAGE));
    if (!page) return;
    albums = more ? [...albums, ...page] : page;
    albumsDone = page.length < PAGE;
  }

  async function show(t: Tab) {
    tab = t;
    open = null;
    if (t === "albums" && !albums.length) loadAlbums();
    if (t === "artists" && !artists.length) artists = (await sTry(server.artists())) ?? [];
    if (t === "playlists" && !playlists.length) playlists = (await sTry(server.playlists())) ?? [];
  }

  async function openAlbum(album: SAlbum) {
    const r = await sTry(server.album(album.id));
    if (!r) return;
    openTracks = r.tracks;
    open = { kind: "album", album: r.album.title ? r.album : album };
  }
  async function openArtist(artist: SArtist) {
    const r = await sTry(server.artistAlbums(artist.id));
    if (!r) return;
    openAlbums = r;
    open = { kind: "artist", artist };
  }
  async function openPlaylist(playlist: SPlaylist) {
    const r = await sTry(server.playlist(playlist.id));
    if (!r) return;
    openTracks = r;
    open = { kind: "playlist", playlist };
  }

  async function search(e: Event) {
    e.preventDefault();
    if (!q.trim()) return;
    results = (await sTry(server.search(q))) ?? null;
  }

  const play = (tracks: Track[], i = 0) => serverPlayer.cmd.playTracks(tracks.map((t) => t.id), i);
  const art = (cover: string | null) => (cover ? `srv:${cover}` : null);
  const serverName = $derived(info?.kind === "jellyfin" ? "Jellyfin" : "Subsonic");
</script>

{#snippet albumGrid(list: SAlbum[])}
  <div class="grid">
    {#each list as a (a.id)}
      <button class="tile" onclick={() => openAlbum(a)} title="{a.title} — {a.artist}">
        <Cover art={art(a.cover)} seed={a.artist + a.title} />
        <b>{a.title}</b><small>{a.artist}{a.year ? ` · ${a.year}` : ""}</small>
      </button>
    {/each}
  </div>
{/snippet}

<div class="view srv">
  <header>
    <small class="kicker">Source</small>
    <h1>My server</h1>
    {#if info?.connected}
      <p class="sub">
        {serverName} · {info.username} @ {info.url} · streams into Resonance's player, with its own queue ·
        <button class="link" onclick={disconnect}>Disconnect</button>
      </p>
      {#if info.insecure}<p class="warn">⚠ This server uses plain http over the internet, so your login and music travel unencrypted. Use https if you can.</p>{/if}
    {/if}
  </header>

  {#if !info}
    <p class="muted">Loading…</p>
  {:else if !info.connected}
    <div class="scroll card">
      <form class="login" onsubmit={connect}>
        <h2>Connect to your server</h2>
        <p class="muted">Play your own music collection from Jellyfin, Navidrome or any Subsonic-compatible server.</p>
        <div class="kinds" role="radiogroup" aria-label="Server type">
          <label class:on={kind === "subsonic"}><input type="radio" bind:group={kind} value="subsonic" /> Navidrome / Subsonic</label>
          <label class:on={kind === "jellyfin"}><input type="radio" bind:group={kind} value="jellyfin" /> Jellyfin</label>
        </div>
        <label>Server address
          <input bind:value={url} placeholder={kind === "jellyfin" ? "http://192.168.1.10:8096" : "http://192.168.1.10:4533"} spellcheck="false" autocomplete="url" required />
        </label>
        {#if urlError}<p class="err">{urlError}</p>{/if}
        {#if insecure}
          <div class="warn">
            ⚠ This is plain <b>http</b> to an internet address, so your password would travel unencrypted. Use an <b>https</b> address if your server has one.
            <label class="check"><input type="checkbox" bind:checked={allowInsecure} /> I understand, connect anyway</label>
          </div>
        {/if}
        <label>Username <input bind:value={username} autocomplete="username" spellcheck="false" required /></label>
        <label>Password <input bind:value={password} type="password" autocomplete="current-password" required /></label>
        <button class="primary big" type="submit" disabled={connecting || !!urlError || (insecure && !allowInsecure)}>
          {connecting ? "Connecting…" : "Connect"}
        </button>
        <ul class="hint">
          {#if kind === "jellyfin"}
            <li>Jellyfin gives Resonance a sign-in token; your password isn't kept.</li>
          {:else}
            <li>Subsonic servers need the password to sign each request. It's kept only in Windows Credential Manager and never sent as plain text (each request uses a fresh salted hash).</li>
          {/if}
          <li>Music plays at the original quality (no transcoding), with gapless playback, ReplayGain and your EQ.</li>
        </ul>
      </form>
    </div>
  {:else}
    <div class="tabs">
      <button class:on={tab === "albums"} onclick={() => show("albums")}>Albums</button>
      <button class:on={tab === "artists"} onclick={() => show("artists")}>Artists</button>
      <button class:on={tab === "playlists"} onclick={() => show("playlists")}>Playlists</button>
      <button class:on={tab === "search"} onclick={() => show("search")}>Search</button>
    </div>

    <div class="scroll">
      {#if open}
        <div class="plhead">
          <button class="link" onclick={() => (open = null)}>‹ Back</button>
          {#if open.kind === "album"}
            <div class="hcover"><Cover art={art(open.album.cover)} seed={open.album.artist + open.album.title} radius="10px" /></div>
            <div class="htext"><h2>{open.album.title}</h2><small class="muted">{open.album.artist}{open.album.year ? ` · ${open.album.year}` : ""} · {openTracks.length} tracks</small></div>
          {:else if open.kind === "artist"}
            <div class="htext"><h2>{open.artist.name}</h2><small class="muted">{openAlbums.length} albums</small></div>
          {:else}
            <div class="htext"><h2>{open.playlist.name}</h2><small class="muted">{openTracks.length} tracks</small></div>
          {/if}
          {#if open.kind !== "artist"}
            <button class="primary" disabled={!openTracks.length} onclick={() => play(openTracks)}>▶ Play</button>
            <button class="ghost" disabled={!openTracks.length} onclick={() => serverPlayer.cmd.enqueue(openTracks.map((t) => t.id), false).then(() => toasts.show("Added to queue"))}>Add to queue</button>
          {/if}
        </div>
        {#if open.kind === "artist"}
          {@render albumGrid(openAlbums)}
        {:else}
          <div class="tracks"><TrackList tracks={openTracks} p={serverPlayer} showAlbum={open.kind === "playlist"} numbered={open.kind === "album" ? "track" : "index"} /></div>
        {/if}
      {:else if tab === "albums"}
        <div class="toolbar">
          <select bind:value={sort} onchange={() => loadAlbums()} aria-label="Sort albums">
            <option value="newest">Recently added</option>
            <option value="name">A–Z</option>
            <option value="random">Random</option>
          </select>
        </div>
        {@render albumGrid(albums)}
        {#if !albums.length && !loading}<p class="muted">No albums on this server yet.</p>{/if}
        {#if albums.length && !albumsDone}<button class="ghost more" disabled={loading} onclick={() => loadAlbums(true)}>Load more</button>{/if}
      {:else if tab === "artists"}
        <div class="list">
          {#each artists as a (a.id)}
            <button class="rowbtn" onclick={() => openArtist(a)}><span>{a.name}</span><small>{a.albumCount} albums</small></button>
          {:else}
            {#if !loading}<p class="muted">No artists found.</p>{/if}
          {/each}
        </div>
      {:else if tab === "playlists"}
        <div class="list">
          {#each playlists as p (p.id)}
            <button class="rowbtn" onclick={() => openPlaylist(p)}><span>{p.name}</span><small>{p.trackCount} tracks</small></button>
          {:else}
            {#if !loading}<p class="muted">No playlists on this server.</p>{/if}
          {/each}
        </div>
      {:else}
        <form class="searchbar" onsubmit={search}>
          <input bind:value={q} placeholder="Search your server…" spellcheck="false" />
          <button class="primary" type="submit" disabled={loading}>Search</button>
        </form>
        {#if results}
          {#if results.artists.length}
            <h3>Artists</h3>
            <div class="chips">
              {#each results.artists as a (a.id)}<button class="ghost" onclick={() => openArtist(a)}>{a.name}</button>{/each}
            </div>
          {/if}
          {#if results.albums.length}<h3>Albums</h3>{@render albumGrid(results.albums)}{/if}
          {#if results.tracks.length}
            <h3>Tracks</h3>
            <div class="tracks"><TrackList tracks={results.tracks} p={serverPlayer} numbered="index" /></div>
          {/if}
          {#if !results.artists.length && !results.albums.length && !results.tracks.length}<p class="muted">Nothing found for “{q}”.</p>{/if}
        {/if}
      {/if}
    </div>
  {/if}
</div>

<style>
  .kicker {
    text-transform: uppercase;
    letter-spacing: 1px;
    color: var(--muted);
    font-size: 11px;
  }
  .link {
    color: var(--accent);
  }
  .link:hover {
    text-decoration: underline;
  }
  .scroll {
    overflow-y: auto;
    flex: 1;
    padding-right: 6px;
    display: flex;
    flex-direction: column;
  }
  .card {
    max-width: 720px;
    line-height: 1.6;
  }
  .login {
    max-width: 460px;
    margin: 20px auto 10px;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .login label {
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: 12.5px;
    color: var(--muted);
  }
  .kinds {
    display: flex;
    gap: 8px;
  }
  .kinds label {
    flex: 1;
    flex-direction: row;
    align-items: center;
    gap: 8px;
    border: 1px solid var(--line);
    border-radius: var(--radius);
    padding: 9px 12px;
    cursor: pointer;
    color: var(--text);
  }
  .kinds label.on {
    border-color: var(--accent);
    background: color-mix(in srgb, var(--accent) 14%, transparent);
  }
  .warn {
    border: 1px solid #d9a400;
    background: #d9a40018;
    color: var(--text);
    border-radius: var(--radius);
    padding: 8px 12px;
    font-size: 12.5px;
  }
  label.check {
    flex-direction: row;
    align-items: center;
    gap: 8px;
    margin-top: 6px;
    color: var(--text);
  }
  .err {
    color: #ff6b6b;
    font-size: 12.5px;
    margin: 0;
  }
  h2 {
    font-size: 15px;
    margin: 4px 0;
  }
  h3 {
    font-size: 13px;
    margin: 16px 0 8px;
    color: var(--muted);
  }
  ul {
    padding-left: 20px;
  }
  .hint {
    color: var(--muted);
    font-size: 12.5px;
  }
  .big {
    font-size: 15px;
    padding: 10px 26px;
    margin: 6px 0;
  }
  .toolbar,
  .searchbar {
    display: flex;
    gap: 8px;
    align-items: center;
    margin: 0 0 12px;
  }
  .searchbar input {
    flex: 1;
    max-width: 460px;
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(160px, 1fr));
    gap: 18px;
  }
  .tile {
    text-align: left;
    min-width: 0;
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
  .list {
    display: flex;
    flex-direction: column;
  }
  .rowbtn {
    display: flex;
    justify-content: space-between;
    padding: 9px 10px;
    border-radius: 8px;
    text-align: left;
  }
  .rowbtn:hover {
    background: var(--panel);
  }
  .rowbtn small {
    color: var(--muted);
  }
  .chips {
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
  }
  .plhead {
    display: flex;
    align-items: center;
    gap: 14px;
    margin-bottom: 10px;
  }
  .hcover {
    width: 72px;
  }
  .htext {
    flex: 1;
    min-width: 0;
  }
  .htext h2 {
    margin: 0;
  }
  .tracks {
    flex: 1;
    min-height: 320px;
    display: flex;
    flex-direction: column;
  }
  .more {
    margin: 14px 0;
    align-self: flex-start;
  }
</style>
