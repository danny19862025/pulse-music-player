<script lang="ts">
  import { api, placeholder, type Artist } from "../api";
  import VirtualList from "../components/VirtualList.svelte";
  import { plural } from "../format";
  import { library, nav } from "../state.svelte";

  let artists = $state<Artist[]>([]);
  $effect(() => {
    void library.revision;
    api.artists().then((a) => (artists = a));
  });
</script>

<div class="view">
  <header>
    <h1>Artists</h1>
    <p class="sub">{plural(artists.length, "artist")}</p>
  </header>
  <div class="fill">
    <VirtualList count={artists.length} rowHeight={56} item={(i) => artists[i]}>
      {#snippet row(a)}
        {#if a}
          <button class="artist" onclick={() => nav.go({ kind: "artist", name: a.name })}>
            <span class="avatar" style:background={placeholder(a.name)}>{a.name.slice(0, 1).toUpperCase()}</span>
            <span class="name">{a.name}</span>
            <span class="muted">{plural(a.albumCount, "album")} · {plural(a.trackCount, "track")}</span>
          </button>
        {/if}
      {/snippet}
    </VirtualList>
  </div>
</div>

<style>
  .artist {
    display: flex;
    align-items: center;
    gap: 12px;
    width: 100%;
    height: 100%;
    padding: 0 10px;
    border-radius: 10px;
    text-align: left;
  }
  .artist:hover {
    background: var(--panel);
  }
  .avatar {
    width: 40px;
    height: 40px;
    border-radius: 50%;
    display: grid;
    place-items: center;
    font-weight: 700;
    color: #fff;
    flex: none;
  }
  .name {
    flex: 1;
    font-weight: 600;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
</style>
