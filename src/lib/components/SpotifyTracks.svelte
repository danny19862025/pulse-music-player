<!-- Track rows for Spotify lists. Double-click plays from that track. -->
<script lang="ts">
  import { formatDuration } from "../format";
  import { artists, sp, spotify, spTry, type SpTrack } from "../spotify.svelte";
  import { openMenu } from "./ContextMenu.svelte";

  let { tracks, onplay, showAlbum = true }: { tracks: SpTrack[]; onplay: (i: number) => void; showAlbum?: boolean } = $props();
  const current = $derived(spotify.state?.item?.uri);

  function menu(e: MouseEvent, t: SpTrack, i: number) {
    openMenu(e, [
      { label: "Play", action: () => onplay(i) },
      ...(t.uri ? [{ label: "Add to Spotify queue", action: () => spTry(sp.addToQueue(t.uri!)) }] : []),
      ...(t.external_urls.spotify ? [{ label: "Open in Spotify", action: () => sp.open(t.external_urls.spotify!) }] : []),
    ]);
  }
</script>

<div class="rows" class:no-album={!showAlbum}>
  <div class="head"><span>#</span><span>Title</span><span>Artist</span>{#if showAlbum}<span>Album</span>{/if}<span class="time">Time</span></div>
  {#each tracks as t, i (i + (t.uri ?? ""))}
    <div
      class="tr"
      class:playing={t.uri && t.uri === current}
      class:unplayable={t.is_local || !t.uri}
      role="row"
      tabindex="-1"
      ondblclick={() => onplay(i)}
      oncontextmenu={(e) => menu(e, t, i)}
      onkeydown={(e) => e.key === "Enter" && onplay(i)}
    >
      <span class="num">{i + 1}</span>
      <span class="title">{t.name}{#if t.explicit}<span class="e" title="Explicit">E</span>{/if}</span>
      <span class="muted ellipsis">{artists(t)}</span>
      {#if showAlbum}<span class="muted ellipsis">{t.album?.name ?? ""}</span>{/if}
      <span class="time muted">{formatDuration(t.duration_ms / 1000)}</span>
    </div>
  {:else}
    <p class="muted empty-note">Nothing here.</p>
  {/each}
</div>

<style>
  .rows {
    --cols: 40px minmax(160px, 2fr) minmax(120px, 1.2fr) minmax(120px, 1.2fr) 56px;
  }
  .no-album {
    --cols: 40px minmax(160px, 2fr) minmax(120px, 1.2fr) 56px;
  }
  .head,
  .tr {
    display: grid;
    grid-template-columns: var(--cols);
    gap: 10px;
    align-items: center;
    padding: 0 10px;
  }
  .head {
    height: 32px;
    color: var(--muted);
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.6px;
    border-bottom: 1px solid var(--line);
  }
  .tr {
    height: 36px;
    border-radius: 8px;
    user-select: none;
  }
  .tr:hover {
    background: var(--panel);
  }
  .tr.playing .title {
    color: var(--spotify);
  }
  .tr.unplayable {
    opacity: 0.45;
  }
  .num,
  .time {
    text-align: right;
    font-variant-numeric: tabular-nums;
    color: var(--muted);
  }
  .title,
  .ellipsis {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .e {
    font-size: 9px;
    margin-left: 6px;
    padding: 0 4px;
    border-radius: 3px;
    background: var(--muted);
    color: var(--bg);
    vertical-align: 1px;
  }
  .empty-note {
    padding: 12px;
  }
</style>
