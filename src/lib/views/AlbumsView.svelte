<script lang="ts">
  import AlbumGrid from "../components/AlbumGrid.svelte";
  import { formatLong, plural } from "../format";
  import { library, nav } from "../state.svelte";
  import { api, type Album } from "../api";

  let { recent = false }: { recent?: boolean } = $props();

  type Filter = "all" | "lossless" | "hires";
  let filter = $state<Filter>("all");
  let sort = $state<"artist" | "title" | "year">("artist");
  let recentAlbums = $state<Album[]>([]);

  $effect(() => {
    void library.revision;
    if (recent) api.recent(200).then((a) => (recentAlbums = a));
  });

  const shown = $derived.by(() => {
    let list = recent ? recentAlbums : library.albums;
    if (filter === "lossless") list = list.filter((a) => /FLAC|WAV|AIFF|ALAC|WavPack|APE/.test(a.format));
    if (filter === "hires") list = list.filter((a) => /\s(2[4-9]|3\d)\//.test(a.format) || /\/(8[89]|9\d|1\d\d)/.test(a.format));
    if (!recent && sort !== "artist") {
      list = [...list].sort((a, b) =>
        sort === "title" ? a.title.localeCompare(b.title) : (b.year ?? 0) - (a.year ?? 0),
      );
    }
    return list;
  });
</script>

<div class="view">
  <header>
    <h1>{recent ? "Recently added" : "Albums"}</h1>
    <p class="sub">
      Local library · {plural(library.stats.albums, "album")} · {plural(library.stats.tracks, "track")} ·
      {formatLong(library.stats.totalDurationMs)}
    </p>
    <div class="bar">
      <div class="tabs">
        <button class:on={filter === "all"} onclick={() => (filter = "all")}>All</button>
        <button class:on={filter === "lossless"} onclick={() => (filter = "lossless")}>Lossless</button>
        <button class:on={filter === "hires"} onclick={() => (filter = "hires")}>Hi-res</button>
      </div>
      {#if !recent}
        <label class="sort">
          Sort
          <select bind:value={sort}>
            <option value="artist">Artist</option>
            <option value="title">Title</option>
            <option value="year">Newest</option>
          </select>
        </label>
      {/if}
    </div>
  </header>

  {#if library.stats.tracks === 0}
    <div class="empty">
      <h2>Your library is empty</h2>
      <p>Add a music folder and Resonance will scan it for audio files.</p>
      <button class="primary" onclick={() => nav.go({ kind: "settings" }, true)}>Add a music folder</button>
    </div>
  {:else if shown.length === 0}
    <div class="empty"><p>No albums match this filter.</p></div>
  {:else}
    <div class="fill"><AlbumGrid albums={shown} /></div>
  {/if}
</div>

<style>
  .bar {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  .sort {
    display: flex;
    gap: 8px;
    align-items: center;
    color: var(--muted);
    font-size: 12.5px;
  }
</style>
