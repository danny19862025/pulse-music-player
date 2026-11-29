<!-- Video rows for YouTube lists. Double-click plays from that row in Resonance. -->
<script lang="ts">
  import { formatDuration } from "../format";
  import { ytPlayer, type YtVideo } from "../youtube.svelte";
  import { openMenu } from "./ContextMenu.svelte";

  let { videos, onplay }: { videos: YtVideo[]; onplay: (i: number) => void } = $props();
  const current = $derived(ytPlayer.current?.id);
</script>

<div class="rows">
  {#each videos as v, i (i + v.id)}
    <div
      class="row"
      class:playing={v.id === current}
      role="row"
      tabindex="-1"
      ondblclick={() => onplay(i)}
      onkeydown={(e) => e.key === "Enter" && onplay(i)}
      oncontextmenu={(e) =>
        openMenu(e, [
          { label: "Play", action: () => onplay(i) },
          { label: "Add to YouTube queue", action: () => ytPlayer.enqueue(v) },
        ])}
    >
      <span class="n">{i + 1}</span>
      {#if v.thumbnail}<img src={v.thumbnail} alt="" loading="lazy" />{:else}<span class="ph"></span>{/if}
      <div class="t"><b>{v.title}</b><small>{v.channel}</small></div>
      <button class="play" aria-label="Play {v.title}" onclick={() => onplay(i)}>▶</button>
      <span class="d">{v.duration ? formatDuration(v.duration) : "live"}</span>
    </div>
  {:else}
    <p class="muted empty-note">Nothing here.</p>
  {/each}
</div>

<style>
  .row {
    display: grid;
    grid-template-columns: 34px 64px 1fr 34px 52px;
    gap: 10px;
    align-items: center;
    height: 52px;
    padding: 0 8px;
    border-radius: 8px;
    user-select: none;
  }
  .row:hover {
    background: var(--panel);
  }
  .row.playing b {
    color: #ff4e6a;
  }
  .n,
  .d {
    color: var(--muted);
    text-align: right;
    font-variant-numeric: tabular-nums;
  }
  img,
  .ph {
    width: 64px;
    height: 36px;
    object-fit: cover;
    border-radius: 4px;
    background: var(--panel);
  }
  .t {
    min-width: 0;
    display: flex;
    flex-direction: column;
  }
  .t b,
  .t small {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .t b {
    font-weight: 500;
  }
  .t small {
    color: var(--muted);
  }
  .play {
    opacity: 0;
    color: #ff4e6a;
  }
  .row:hover .play {
    opacity: 1;
  }
  .empty-note {
    padding: 12px;
  }
</style>
