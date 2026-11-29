<!-- The YouTube section: official API in Resonance's UI, plus the YouTube Music website tab. -->
<script lang="ts">
  import { untrack } from "svelte";
  import YouTubeRows from "../components/YouTubeRows.svelte";
  import { sources, toasts } from "../state.svelte";
  import { yt, ytPlayer, ytTry, type YtPlaylist, type YtVideo } from "../youtube.svelte";
  import WebAppView from "./WebAppView.svelte";

  const status = $derived(sources.get("youtube"));
  type Tab = "playlists" | "liked" | "search" | "website";
  let tab = $state<Tab>("playlists");
  let me = $state<string | null>(null);

  // ───────── setup / sign-in ─────────
  let signingIn = $state(false);
  let idInfo = $state({ builtIn: false, overridden: false });
  let cid = $state("");
  let csecret = $state("");
  $effect(() => {
    void status?.configured;
    untrack(() => yt.clientInfo().then((i) => (idInfo = i)));
  });
  async function signIn() {
    signingIn = true;
    const ok = (await ytTry(yt.signIn())) !== undefined;
    signingIn = false;
    if (ok) {
      toasts.show("Signed in to YouTube");
      sources.refresh();
    }
  }
  async function saveClient() {
    if ((await ytTry(yt.setClient(cid.trim(), csecret.trim()))) !== undefined) {
      cid = csecret = "";
      idInfo = await yt.clientInfo();
      sources.refresh();
    }
  }
  async function signOut() {
    if (!confirm("Sign out of YouTube in Resonance? Your sign-in is removed from Windows Credential Manager.")) return;
    await ytTry(yt.disconnect());
    sources.refresh();
  }

  // ───────── browse ─────────
  let playlists = $state<YtPlaylist[]>([]);
  let plNext = $state<string | null>(null);
  let liked = $state<YtVideo[]>([]);
  let likedNext = $state<string | null>(null);
  let open = $state<YtPlaylist | null>(null);
  let items = $state<YtVideo[]>([]);
  let itemsNext = $state<string | null>(null);
  let loading = $state(false);

  async function loadPlaylists(more = false) {
    loading = true;
    const p = await ytTry(yt.playlists(more ? plNext : null));
    if (p) [playlists, plNext] = [more ? [...playlists, ...p.items] : p.items, p.next];
    loading = false;
  }
  async function loadLiked(more = false) {
    loading = true;
    const p = await ytTry(yt.liked(more ? likedNext : null));
    if (p) [liked, likedNext] = [more ? [...liked, ...p.items] : p.items, p.next];
    loading = false;
  }
  async function openPlaylist(p: YtPlaylist, more = false) {
    if (!more) [open, items, itemsNext] = [p, [], null];
    loading = true;
    const r = await ytTry(yt.playlistItems(p.id, more ? itemsNext : null));
    if (r) [items, itemsNext] = [more ? [...items, ...r.items] : r.items, r.next];
    loading = false;
  }
  $effect(() => {
    if (status?.connected) {
      untrack(() => {
        yt.me().then((m) => (me = m)).catch(() => {});
        loadPlaylists();
      });
    }
  });
  function show(t: Tab) {
    tab = t;
    if (t === "liked" && !liked.length) loadLiked();
  }

  // ───────── search (each search uses ~1% of the free daily quota) ─────────
  let q = $state("");
  let results = $state<YtVideo[]>([]);
  let searched = $state("");
  async function search(e: Event) {
    e.preventDefault();
    const query = q.trim();
    if (!query || query === searched) return;
    loading = true;
    const r = await ytTry(yt.search(query));
    if (r) [results, searched] = [r.items, query];
    loading = false;
  }
</script>

<div class="view yt">
  <header>
    <small class="kicker">Source</small>
    <h1>YouTube Music</h1>
    {#if status?.connected}
      <p class="sub">
        Signed in{me ? ` as ${me}` : ""} · plays in YouTube's official player, controlled by Resonance ·
        <button class="link" onclick={signOut}>Sign out</button>
      </p>
    {/if}
  </header>

  {#if !status?.connected && tab !== "website"}
    <div class="scroll card">
      {#if status?.configured}
        <div class="login">
          <h2>Sign in with Google</h2>
          <p class="muted">See your YouTube Music playlists and liked songs, search, and play them here with Resonance's controls.</p>
          <button class="primary ytb big" disabled={signingIn} onclick={signIn}>{signingIn ? "Waiting for your browser…" : "Sign in with Google"}</button>
          {#if signingIn}<p class="hint">Finish in your browser. This waits up to 5 minutes.</p>{/if}
          <ul class="hint">
            <li>Read-only access: Resonance can't change your playlists or likes.</li>
            <li>Your password stays with Google. The sign-in is kept in Windows Credential Manager.</li>
          </ul>
          <button class="link" onclick={() => (tab = "website")}>Or open the YouTube Music website instead →</button>
        </div>
      {:else}
        <h2>One-time developer setup (Google Cloud, free)</h2>
        <p class="muted">Google only lets registered apps use the YouTube API. Register once, then this screen becomes a “Sign in with Google” button.</p>
        <ol>
          <li>Go to <b>console.cloud.google.com</b>, create a project (e.g. “Resonance”).</li>
          <li><b>APIs &amp; Services → Library</b>: enable <b>YouTube Data API v3</b>.</li>
          <li><b>OAuth consent screen</b>: choose <b>External</b>, fill in the app name and your email, add the scope <code>…/auth/youtube.readonly</code>, and add <b>your Google account as a test user</b>.</li>
          <li><b>Credentials → Create credentials → OAuth client ID → Desktop app</b>. Copy the Client ID and Client secret.</li>
          <li>Click <b>Download JSON</b> and save that file as <code>src-tauri\youtube.local.json</code> (git-ignored), then restart Resonance. Or paste the ID and secret under Advanced below.</li>
        </ol>
        <p class="hint">While your Google app is in “Testing”, Google signs you out every 7 days. Publishing it (no review needed for personal use) avoids that; Google will show an “unverified app” notice you can accept.</p>
      {/if}
      <details class="advanced" open={!status?.configured}>
        <summary>Advanced: Google OAuth client</summary>
        <p class="hint">
          {idInfo.overridden ? "Using a client saved on this PC." : idInfo.builtIn ? "Using the client built into this copy of Resonance." : "No client built in."}
        </p>
        <form class="row" onsubmit={(e) => (e.preventDefault(), saveClient())}>
          <input bind:value={cid} placeholder="Client ID (….apps.googleusercontent.com)" spellcheck="false" autocomplete="off" />
          <input bind:value={csecret} type="password" placeholder="Client secret" autocomplete="off" />
          <button class="ghost" type="submit">Save</button>
          {#if idInfo.overridden}<button class="ghost" type="button" onclick={() => ytTry(yt.setClient(null, null)).then(() => yt.clientInfo().then((i) => (idInfo = i)))}>Remove</button>{/if}
        </form>
        <p class="hint">The secret is stored only in Windows Credential Manager.</p>
      </details>
    </div>
  {/if}

  {#if status?.connected || tab === "website"}
    <div class="tabs">
      {#if status?.connected}
        <button class:on={tab === "playlists"} onclick={() => show("playlists")}>Playlists</button>
        <button class:on={tab === "liked"} onclick={() => show("liked")}>Liked</button>
        <button class:on={tab === "search"} onclick={() => show("search")}>Search</button>
      {/if}
      <button class:on={tab === "website"} onclick={() => show("website")}>YouTube Music website</button>
    </div>
  {/if}

  {#if tab === "website"}
    <div class="fill"><WebAppView id="youtube" nested /></div>
  {:else if status?.connected}
    <div class="scroll">
      {#if tab === "playlists"}
        {#if open}
          <div class="plhead">
            <button class="link" onclick={() => (open = null)}>‹ All playlists</button>
            <h2>{open.title}</h2>
            <button class="primary ytb" disabled={!items.length} onclick={() => ytPlayer.play(items, 0)}>▶ Play</button>
          </div>
          <YouTubeRows videos={items} onplay={(i) => ytPlayer.play(items, i)} />
          {#if itemsNext}<button class="ghost more" disabled={loading} onclick={() => openPlaylist(open!, true)}>Load more</button>{/if}
        {:else}
          <div class="grid">
            {#each playlists as p (p.id)}
              <button class="tile" onclick={() => openPlaylist(p)}>
                <div class="art">{#if p.thumbnail}<img src={p.thumbnail} alt="" loading="lazy" />{/if}</div>
                <b>{p.title}</b><small>{p.count} videos</small>
              </button>
            {:else}
              {#if !loading}<p class="muted">No playlists found on this account.</p>{/if}
            {/each}
          </div>
          {#if plNext}<button class="ghost more" disabled={loading} onclick={() => loadPlaylists(true)}>Load more</button>{/if}
          <p class="hint">“Liked music” and auto-mixes from YouTube Music aren't available through YouTube's API. Use the Liked tab or the website tab.</p>
        {/if}
      {:else if tab === "liked"}
        <YouTubeRows videos={liked} onplay={(i) => ytPlayer.play(liked, i)} />
        {#if likedNext}<button class="ghost more" disabled={loading} onclick={() => loadLiked(true)}>Load more</button>{/if}
      {:else}
        <form class="searchbar" onsubmit={search}>
          <input bind:value={q} placeholder="Search YouTube music…" spellcheck="false" />
          <button class="primary ytb" type="submit" disabled={loading}>Search</button>
        </form>
        <p class="hint">Press Enter to search. Each search uses about 1% of the free daily YouTube quota.</p>
        <YouTubeRows videos={results} onplay={(i) => ytPlayer.play(results, i)} />
      {/if}
    </div>
  {/if}
</div>

<style>
  .yt {
    --ytc: #ff0033;
  }
  .kicker {
    text-transform: uppercase;
    letter-spacing: 1px;
    color: var(--muted);
    font-size: 11px;
  }
  .link {
    color: #ff4e6a;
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
    max-width: 720px;
    line-height: 1.6;
  }
  .login {
    text-align: center;
    max-width: 480px;
    margin: 30px auto 10px;
  }
  .login ul {
    text-align: left;
  }
  h2 {
    font-size: 15px;
    margin: 14px 0 8px;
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
  }
  .hint {
    color: var(--muted);
    font-size: 12.5px;
  }
  .primary.ytb {
    background: var(--ytc);
  }
  .big {
    font-size: 15px;
    padding: 11px 26px;
    margin: 10px 0;
  }
  .tabs button.on {
    background: var(--ytc);
    border-color: var(--ytc);
  }
  .advanced {
    margin-top: 22px;
    border-top: 1px solid var(--line);
    padding-top: 10px;
  }
  .advanced summary {
    cursor: pointer;
    color: var(--muted);
    font-size: 12.5px;
  }
  .row,
  .searchbar {
    display: flex;
    gap: 8px;
    align-items: center;
    margin: 8px 0;
    flex-wrap: wrap;
  }
  .row input {
    flex: 1;
    min-width: 200px;
  }
  .searchbar input {
    flex: 1;
    max-width: 460px;
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(170px, 1fr));
    gap: 16px;
  }
  .tile {
    text-align: left;
    min-width: 0;
  }
  .art {
    aspect-ratio: 16 / 9;
    border-radius: var(--radius);
    overflow: hidden;
    background: linear-gradient(135deg, #ff003355, #1a0006);
  }
  .art img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .tile b,
  .tile small {
    display: block;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .tile b {
    margin-top: 6px;
  }
  .tile small {
    color: var(--muted);
  }
  .plhead {
    display: flex;
    align-items: center;
    gap: 14px;
    margin-bottom: 8px;
  }
  .plhead h2 {
    margin: 0;
    flex: 1;
  }
  .more {
    margin: 12px 0;
  }
</style>
