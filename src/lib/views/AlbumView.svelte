<script lang="ts">
  import { api, type Album, type Track } from "../api";
  import { trackMenu } from "../actions";
  import { openMenu } from "../components/ContextMenu.svelte";
  import Cover from "../components/Cover.svelte";
  import TrackList from "../components/TrackList.svelte";
  import { formatLong, plural } from "../format";
  import { library, nav } from "../state.svelte";

  let { album }: { album: Album } = $props();
  let tracks = $state<Track[]>([]);

  $effect(() => {
    void library.revision;
    api.albumTracks(album.id).then((t) => (tracks = t));
  });

  const discs = $derived(new Set(tracks.map((t) => t.discNo ?? 1)).size);
</script>

<div class="view">
  <header class="hero">
    <div class="art"><Cover art={album.artwork} seed={album.artist + album.title} /></div>
    <div class="meta">
      <small class="kicker">Album</small>
      <h1>{album.title}</h1>
      <p>
        <button class="link" onclick={() => nav.go({ kind: "artist", name: album.artist })}>{album.artist}</button>
        {#if album.year}· {album.year}{/if} · {plural(album.trackCount, "track")}{discs > 1 ? ` on ${discs} discs` : ""} ·
        {formatLong(album.durationMs)} · <span class="fmt">{album.format}</span>
      </p>
      <div class="actions">
        <button class="primary" onclick={() => api.playAlbum(album.id)}>▶ Play</button>
        <button class="ghost" onclick={() => api.setShuffle(true).then(() => api.playAlbum(album.id))}>⤨ Shuffle</button>
        <button class="ghost icon" aria-label="More" onclick={(e) => openMenu(e, trackMenu(tracks))}>⋯</button>
      </div>
    </div>
  </header>
  <div class="fill"><TrackList {tracks} showAlbum={false} onplay={(i) => api.playAlbum(album.id, i)} /></div>
</div>

<style>
  .hero {
    display: flex;
    gap: 22px;
    align-items: flex-end;
    margin-bottom: 18px;
  }
  .art {
    width: 190px;
    flex: none;
  }
  .kicker {
    text-transform: uppercase;
    letter-spacing: 1px;
    color: var(--muted);
    font-size: 11px;
  }
  h1 {
    font-size: 30px;
    margin: 4px 0 6px;
  }
  .meta p {
    color: var(--muted);
    margin: 0 0 14px;
  }
  .link {
    color: var(--text);
    font-weight: 600;
  }
  .link:hover {
    text-decoration: underline;
  }
  .actions {
    display: flex;
    gap: 8px;
  }
</style>
