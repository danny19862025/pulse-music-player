<!-- Every track, loaded page by page as you scroll (handles very large libraries). -->
<script lang="ts">
  import { untrack } from "svelte";
  import { api, type Track } from "../api";
  import TrackList from "../components/TrackList.svelte";
  import { plural } from "../format";
  import { library } from "../state.svelte";

  const PAGE = 300;
  let tracks = $state<(Track | undefined)[]>([]);
  let loaded = new Set<number>();

  $effect(() => {
    void library.revision;
    const n = library.stats.tracks;
    untrack(() => {
      tracks = new Array(n);
      loaded = new Set();
      load(0, PAGE);
    });
  });

  function load(start: number, end: number) {
    for (let p = Math.floor(start / PAGE); p <= Math.floor(end / PAGE); p++) {
      if (loaded.has(p) || p * PAGE >= tracks.length) continue;
      loaded.add(p);
      api.tracks(PAGE, p * PAGE).then((page) => {
        page.forEach((t, k) => (tracks[p * PAGE + k] = t));
      });
    }
  }

  async function playFrom(i: number) {
    const ids = await api.trackIds();
    await api.playTracks(ids, i);
  }
</script>

<div class="view">
  <header>
    <h1>Tracks</h1>
    <p class="sub">{plural(library.stats.tracks, "track")}</p>
    <div class="actions">
      <button class="primary" onclick={() => playFrom(0)}>▶ Play all</button>
      <button class="ghost" onclick={() => api.setShuffle(true).then(() => playFrom(0))}>⤨ Shuffle all</button>
    </div>
  </header>
  <div class="fill">
    <TrackList {tracks} count={tracks.length} onrange={load} onplay={playFrom} />
  </div>
</div>

<style>
  .actions {
    display: flex;
    gap: 8px;
    margin-bottom: 14px;
  }
</style>
