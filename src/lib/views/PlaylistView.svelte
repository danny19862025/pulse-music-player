<script lang="ts">
  import { save } from "@tauri-apps/plugin-dialog";
  import { api, type Track } from "../api";
  import { ask } from "../components/Prompt.svelte";
  import TrackList from "../components/TrackList.svelte";
  import { formatLong, plural } from "../format";
  import { attempt, library, nav, toasts } from "../state.svelte";

  let { id }: { id: number } = $props();
  let tracks = $state<Track[]>([]);
  const pl = $derived(library.playlists.find((p) => p.id === id));

  async function load() {
    tracks = (await attempt(api.playlistTracks(id))) ?? [];
  }
  $effect(() => {
    void library.revision;
    void id;
    load();
  });

  async function remove(i: number) {
    const ids = tracks.map((t) => t.id);
    ids.splice(i, 1);
    await attempt(api.playlistSet(id, ids));
    await load();
    await library.refreshPlaylists();
  }

  async function rename() {
    const name = await ask("Rename playlist", pl?.name ?? "", "Rename");
    if (name) {
      await attempt(api.playlistRename(id, name));
      await library.refreshPlaylists();
    }
  }

  async function del() {
    if (!pl || !confirm(`Delete the playlist “${pl.name}”? The music files are not affected.`)) return;
    await attempt(api.playlistDelete(id));
    await library.refreshPlaylists();
    nav.go({ kind: "albums" }, true);
    toasts.show(`Deleted “${pl.name}”`);
  }

  async function exportM3u() {
    const path = await save({ defaultPath: `${pl?.name ?? "playlist"}.m3u8`, filters: [{ name: "Playlist", extensions: ["m3u8", "m3u"] }] });
    if (!path) return;
    const n = await attempt(api.playlistExport(id, path));
    if (n !== undefined) toasts.show(`Exported ${plural(n, "track")}`);
  }
</script>

<div class="view">
  {#if pl}
    <header>
      <small class="kicker">Playlist</small>
      <h1>{pl.name}</h1>
      <p class="sub">{plural(pl.trackCount, "track")} · {formatLong(pl.durationMs)}</p>
      <div class="actions">
        <button class="primary" disabled={!tracks.length} onclick={() => api.playPlaylist(id)}>▶ Play</button>
        <button class="ghost" disabled={!tracks.length} onclick={() => api.setShuffle(true).then(() => api.playPlaylist(id))}>⤨ Shuffle</button>
        <button class="ghost" onclick={rename}>Rename</button>
        <button class="ghost" onclick={exportM3u}>Export M3U</button>
        <button class="ghost danger" onclick={del}>Delete</button>
      </div>
    </header>
    {#if tracks.length}
      <div class="fill">
        <TrackList {tracks} numbered="index" onplay={(i) => api.playPlaylist(id, i)} onremove={remove} />
      </div>
    {:else}
      <div class="empty"><p>This playlist is empty. Right-click any track and choose “Add to playlist”.</p></div>
    {/if}
  {/if}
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
    margin-bottom: 14px;
    flex-wrap: wrap;
  }
</style>
