<!-- Renders only the visible rows of a long, fixed-row-height list. -->
<script lang="ts" generics="T">
  import { untrack, type Snippet } from "svelte";

  let {
    count,
    rowHeight,
    item,
    row,
    overscan = 8,
    onrange,
  }: {
    count: number;
    rowHeight: number;
    /** Returns the item at an index (may be undefined while a page loads). */
    item: (i: number) => T | undefined;
    row: Snippet<[T | undefined, number]>;
    overscan?: number;
    /** Called with the visible index range (to load pages on demand). */
    onrange?: (start: number, end: number) => void;
  } = $props();

  let scrollTop = $state(0);
  let height = $state(600);

  const start = $derived(Math.max(0, Math.floor(scrollTop / rowHeight) - overscan));
  const end = $derived(Math.min(count, Math.ceil((scrollTop + height) / rowHeight) + overscan));
  const indices = $derived(Array.from({ length: Math.max(0, end - start) }, (_, k) => start + k));

  $effect(() => {
    const s = start;
    const e = end;
    // Only the visible range is a dependency, not whatever the callback reads.
    untrack(() => onrange?.(s, e));
  });
</script>

<div class="viewport" bind:clientHeight={height} onscroll={(e) => (scrollTop = e.currentTarget.scrollTop)}>
  <div class="spacer" style:height="{count * rowHeight}px">
    {#each indices as i (i)}
      <div class="row" style:top="{i * rowHeight}px" style:height="{rowHeight}px">
        {@render row(item(i), i)}
      </div>
    {/each}
  </div>
</div>

<style>
  .viewport {
    height: 100%;
    overflow-y: auto;
    contain: strict;
  }
  .spacer {
    position: relative;
  }
  .row {
    position: absolute;
    left: 0;
    right: 0;
  }
</style>
