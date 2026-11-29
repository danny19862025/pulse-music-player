<script lang="ts">
  import { api, placeholder, type SearchResults } from "../api";
  import Cover from "../components/Cover.svelte";
  import TrackList from "../components/TrackList.svelte";
  import { nav, library } from "../state.svelte";

  let { query }: { query: string } = $props();
  let results = $state<SearchResults>({ tracks: [], albums: [], artists: [] });
  let seq = 0;

  $effect(() => {
    void library.revision;
    const q = query;
    const mine = ++seq;
    // Debounce typing; ignore results from older keystrokes.
    const t = setTimeout(async () => {
      const r = await api.search(q);
      if (mine === seq) results = r;
    }, 120);
    return () => clearTimeout(t);
  });

  const none = $derived(!results.tracks.length && !results.albums.length && !results.artists.length);
</script>

<div class="view">
  <header>
    <h1>Search</h1>
    <p class="sub">Results for “{query}” in your local library</p>
  </header>
  {#if none}
    <div class="empty"><p>Nothing matches “{query}”.</p></div>
  {:else}
    <div class="scroll">
      {#if results.artists.length}
        <h2>Artists</h2>
        <div class="chips">
          {#each results.artists.slice(0, 12) as a (a.name)}
            <button class="chip" onclick={() => nav.go({ kind: "artist", name: a.name })}>
              <span class="dot" style:background={placeholder(a.name)}></span>{a.name}
            </button>
          {/each}
        </div>
      {/if}
      {#if results.albums.length}
        <h2>Albums</h2>
        <div class="albums">
          {#each results.albums.slice(0, 12) as a (a.id)}
            <button class="album" onclick={() => nav.go({ kind: "album", album: a })}>
              <Cover art={a.artwork} seed={a.artist + a.title} />
              <b>{a.title}</b><small>{a.artist}</small>
            </button>
          {/each}
        </div>
      {/if}
      {#if results.tracks.length}
        <h2>Tracks</h2>
        <div class="tracks" style:height="{Math.min(results.tracks.length, 12) * 36 + 34}px">
          <TrackList tracks={results.tracks} />
        </div>
      {/if}
    </div>
  {/if}
</div>

<style>
  .scroll {
    overflow-y: auto;
    flex: 1;
    padding-right: 4px;
  }
  h2 {
    font-size: 15px;
    margin: 18px 0 10px;
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .chip {
    display: flex;
    gap: 8px;
    align-items: center;
    padding: 6px 12px 6px 6px;
    border-radius: 999px;
    border: 1px solid var(--line);
    background: var(--panel);
  }
  .dot {
    width: 22px;
    height: 22px;
    border-radius: 50%;
  }
  .albums {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(130px, 1fr));
    gap: 14px;
  }
  .album {
    text-align: left;
    min-width: 0;
  }
  .album b,
  .album small {
    display: block;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .album b {
    margin-top: 6px;
  }
  .album small {
    color: var(--muted);
  }
</style>
