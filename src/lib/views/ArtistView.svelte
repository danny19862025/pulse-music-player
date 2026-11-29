<script lang="ts">
  import { api, type Album } from "../api";
  import AlbumGrid from "../components/AlbumGrid.svelte";
  import { plural } from "../format";
  import { library } from "../state.svelte";

  let { name }: { name: string } = $props();
  let albums = $state<Album[]>([]);
  $effect(() => {
    void library.revision;
    api.artistAlbums(name).then((a) => (albums = a));
  });

  async function playAll(shuffle: boolean) {
    const lists = await Promise.all(albums.map((a) => api.albumTracks(a.id)));
    await api.setShuffle(shuffle);
    await api.playTracks(lists.flat().map((t) => t.id));
  }
</script>

<div class="view">
  <header>
    <small class="kicker">Artist</small>
    <h1>{name}</h1>
    <p class="sub">{plural(albums.length, "album")} · {plural(albums.reduce((n, a) => n + a.trackCount, 0), "track")}</p>
    <div class="actions">
      <button class="primary" onclick={() => playAll(false)}>▶ Play all</button>
      <button class="ghost" onclick={() => playAll(true)}>⤨ Shuffle</button>
    </div>
  </header>
  <div class="fill"><AlbumGrid {albums} /></div>
</div>

<style>
  .kicker {
    text-transform: uppercase;
    letter-spacing: 1px;
    color: var(--muted);
    font-size: 11px;
  }
  .actions {
    display: flex;
    gap: 8px;
    margin-bottom: 16px;
  }
</style>
