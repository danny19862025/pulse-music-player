<!-- Virtualised track table. Double-click plays from that row; right-click for actions. -->
<script lang="ts">
  import { type Track } from "../api";
  import { serverTrackMenu, trackMenu } from "../actions";
  import { formatDuration, trackFormat } from "../format";
  import { player as localPlayer, type Player } from "../state.svelte";
  import { openMenu } from "./ContextMenu.svelte";
  import VirtualList from "./VirtualList.svelte";

  let {
    tracks,
    count = tracks.length,
    showAlbum = true,
    numbered = "track",
    onrange,
    onplay,
    onremove,
    p = localPlayer,
  }: {
    /** Loaded tracks; may be sparse when paging (see `count`). */
    tracks: (Track | undefined)[];
    count?: number;
    showAlbum?: boolean;
    /** "track" = tag track number, "index" = position in list. */
    numbered?: "track" | "index";
    onrange?: (start: number, end: number) => void;
    /** Play starting at row `i` (default: play this list). */
    onplay?: (i: number) => void;
    onremove?: (i: number) => void;
    /** Which Resonance player these tracks belong to (local library or your server). */
    p?: Player;
  } = $props();
  const player = $derived(p);

  const ROW = 36;
  let selected = $state<number | null>(null);
  const currentId = $derived(player.snap.track?.id);

  function play(i: number) {
    if (onplay) return onplay(i);
    const loaded = tracks.filter((t): t is Track => !!t);
    const t = tracks[i];
    if (t) player.cmd.playTracks(
        loaded.map((x) => x.id),
        loaded.indexOf(t),
      );
  }

  function menu(e: MouseEvent, i: number) {
    const t = tracks[i];
    if (!t) return;
    selected = i;
    const context = tracks.filter((x): x is Track => !!x);
    openMenu(
      e,
      player.source === "server"
        ? serverTrackMenu([t], { context, index: context.indexOf(t) })
        : trackMenu([t], {
            context,
            index: context.indexOf(t),
            onRemove: onremove ? () => onremove(i) : undefined,
          }),
    );
  }
</script>

<div class="table" class:no-album={!showAlbum}>
  <div class="head">
    <span class="num">#</span><span>Title</span><span>Artist</span>
    {#if showAlbum}<span>Album</span>{/if}
    <span>Format</span><span class="time">Time</span>
  </div>
  <div class="body">
    <VirtualList {count} rowHeight={ROW} item={(i) => tracks[i]} {onrange}>
      {#snippet row(t, i)}
        {#if t}
          <div
            class="tr"
            class:playing={t.id === currentId}
            class:selected={selected === i}
            role="row"
            tabindex="-1"
            onclick={() => (selected = i)}
            ondblclick={() => play(i)}
            oncontextmenu={(e) => menu(e, i)}
            onkeydown={(e) => e.key === "Enter" && play(i)}
          >
            <span class="num">
              {#if t.id === currentId}<span class="eq" class:paused={!player.playing}></span>{:else}{numbered === "index"
                  ? i + 1
                  : (t.trackNo ?? "")}{/if}
            </span>
            <span class="title" title={t.title}>{t.title}</span>
            <span class="muted ellipsis" title={t.artist}>{t.artist}</span>
            {#if showAlbum}<span class="muted ellipsis" title={t.album}>{t.album}</span>{/if}
            <span><span class="fmt">{trackFormat(t)}</span></span>
            <span class="time muted">{formatDuration(t.durationMs / 1000)}</span>
          </div>
        {:else}
          <div class="tr loading"><span></span><span class="skeleton"></span></div>
        {/if}
      {/snippet}
    </VirtualList>
  </div>
</div>

<style>
  .table {
    display: flex;
    flex-direction: column;
    height: 100%;
    min-height: 200px;
    --cols: 44px minmax(160px, 2fr) minmax(120px, 1.2fr) minmax(120px, 1.2fr) 110px 56px;
  }
  .no-album {
    --cols: 44px minmax(160px, 2fr) minmax(120px, 1.2fr) 110px 56px;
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
    flex: none;
    color: var(--muted);
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.6px;
    border-bottom: 1px solid var(--line);
  }
  .body {
    flex: 1;
    min-height: 0;
  }
  .tr {
    height: 100%;
    border-radius: 8px;
    cursor: default;
    user-select: none;
  }
  .tr:hover {
    background: var(--panel);
  }
  .tr.selected {
    background: color-mix(in srgb, var(--accent) 12%, transparent);
  }
  .tr.playing .title {
    color: var(--accent);
  }
  .num {
    text-align: right;
    color: var(--muted);
    font-variant-numeric: tabular-nums;
  }
  .time {
    text-align: right;
    font-variant-numeric: tabular-nums;
  }
  .title,
  .ellipsis {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .fmt {
    font-size: 10.5px;
    color: var(--muted);
    border: 1px solid var(--line);
    border-radius: 5px;
    padding: 1px 5px;
    white-space: nowrap;
  }
  .skeleton {
    height: 10px;
    border-radius: 4px;
    background: var(--panel);
  }
  /* little animated bars for the playing row */
  .eq {
    display: inline-block;
    width: 12px;
    height: 12px;
    background: linear-gradient(var(--accent), var(--accent)) 0 100% / 3px 60% no-repeat,
      linear-gradient(var(--accent), var(--accent)) 4.5px 100% / 3px 100% no-repeat,
      linear-gradient(var(--accent), var(--accent)) 9px 100% / 3px 40% no-repeat;
    animation: bars 0.9s ease-in-out infinite alternate;
  }
  .eq.paused {
    animation: none;
  }
  @keyframes bars {
    to {
      background-size:
        3px 30%,
        3px 50%,
        3px 90%;
    }
  }
</style>
