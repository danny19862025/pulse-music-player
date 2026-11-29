<!-- Right panel: big artwork, track info, and the queue of a Resonance player (local or server). -->
<script lang="ts">
  import { trackMenu } from "../actions";
  import { formatDuration } from "../format";
  import { nav, player as localPlayer, library, type Player } from "../state.svelte";
  import { openMenu } from "./ContextMenu.svelte";
  import Cover from "./Cover.svelte";
  import VirtualList from "./VirtualList.svelte";

  let { p = localPlayer }: { p?: Player } = $props();
  const player = $derived(p);
  const t = $derived(player.snap.track);
  const cur = $derived(player.queue.currentIndex ?? -1);
  const upcoming = $derived(player.queue.items.slice(cur + 1));

  let dragFrom = $state<number | null>(null);
  function drop(toUpcoming: number) {
    if (dragFrom === null) return;
    player.cmd.queueMove(cur + 1 + dragFrom, cur + 1 + toUpcoming);
    dragFrom = null;
  }

  // Server tracks link to the My server section, never to local albums.
  const isServer = $derived(player.source === "server");
  function goAlbum() {
    if (!t) return;
    if (isServer) return nav.go({ kind: "source", id: "server" }, true);
    const album = library.albums.find((a) => a.title === t.album && a.artist === t.albumArtist);
    if (album) nav.go({ kind: "album", album });
  }
</script>

<aside class="np">
  {#if t}
    <button class="art" onclick={goAlbum} aria-label="Go to album"><Cover art={t.artwork} seed={t.albumArtist + t.album} radius="14px" /></button>
    <div class="title" title={t.title}>{t.title}</div>
    <div class="artist">
      <button class="link" onclick={() => (isServer ? goAlbum() : nav.go({ kind: "artist", name: t.albumArtist }))}>{t.artist}</button> —
      <button class="link" onclick={goAlbum}>{t.album}</button>
    </div>
  {:else}
    <div class="art empty-art">♫</div>
    <div class="title muted">Nothing playing</div>
    <div class="artist">Double-click a track or press ▶ on an album.</div>
  {/if}

  <div class="qhead">
    <b>Up next <small>· {isServer ? "server queue" : "local queue"}</small></b>
    {#if player.queue.items.length}<button class="badge" onclick={() => player.cmd.queueClear()}>Clear</button>{/if}
  </div>
  <div class="queue">
    {#if upcoming.length}
      <VirtualList count={upcoming.length} rowHeight={48} item={(i) => upcoming[i]}>
        {#snippet row(q, i)}
          {#if q}
            <div
              class="qitem"
              role="listitem"
              draggable="true"
              ondragstart={() => (dragFrom = i)}
              ondragover={(e) => e.preventDefault()}
              ondrop={() => drop(i)}
              ondblclick={() => player.cmd.queueJump(q.entryId)}
              oncontextmenu={(e) =>
                openMenu(e, [
                  { label: "Play now", action: () => player.cmd.queueJump(q.entryId) },
                  { label: "Remove from queue", action: () => player.cmd.queueRemove([q.entryId]), danger: true },
                  ...(isServer ? [] : trackMenu([q.track]).slice(3)),
                ])}
            >
              <Cover art={q.track.artwork} seed={q.track.albumArtist + q.track.album} size="36px" radius="6px" />
              <div class="qtext">
                <span class="ellipsis">{q.track.title}</span>
                <small class="ellipsis">{q.track.artist}</small>
              </div>
              <small class="muted">{formatDuration(q.track.durationMs / 1000)}</small>
              <button class="x" aria-label="Remove" onclick={() => player.cmd.queueRemove([q.entryId])}>✕</button>
            </div>
          {/if}
        {/snippet}
      </VirtualList>
    {:else}
      <p class="muted small">{player.queue.items.length ? "End of queue." : "The queue is empty."}</p>
    {/if}
  </div>
</aside>

<style>
  .np {
    display: flex;
    flex-direction: column;
    height: 100%;
    padding: 14px;
    min-width: 0;
  }
  .art {
    display: block;
    width: 100%;
    max-width: 340px;
    align-self: center;
    margin-bottom: 14px;
  }
  .empty-art {
    aspect-ratio: 1;
    border-radius: 14px;
    background: var(--panel);
    display: grid;
    place-items: center;
    font-size: 48px;
    color: var(--muted);
  }
  .title {
    font-size: 17px;
    font-weight: 650;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .artist {
    color: var(--muted);
    margin-bottom: 10px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .link {
    color: inherit;
  }
  .link:hover {
    color: var(--text);
    text-decoration: underline;
  }
  .qhead {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin: 8px 0;
  }
  .qhead small {
    color: var(--muted);
    font-weight: 400;
  }
  .badge {
    font-size: 11px;
    padding: 2px 8px;
    border-radius: 6px;
    border: 1px solid var(--line);
    color: var(--muted);
  }
  .queue {
    flex: 1;
    min-height: 80px;
  }
  .qitem {
    display: flex;
    gap: 10px;
    align-items: center;
    height: 100%;
    padding: 0 6px;
    border-radius: 8px;
    cursor: grab;
  }
  .qitem:hover {
    background: var(--panel);
  }
  .qtext {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }
  .qtext small {
    color: var(--muted);
  }
  .ellipsis {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .x {
    opacity: 0;
    color: var(--muted);
    font-size: 11px;
    padding: 4px;
  }
  .qitem:hover .x {
    opacity: 1;
  }
  .small {
    font-size: 12.5px;
  }
</style>
