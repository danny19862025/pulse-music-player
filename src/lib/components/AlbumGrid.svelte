<!-- Virtualised, responsive album grid. -->
<script lang="ts">
  import { api, type Album } from "../api";
  import { trackMenu } from "../actions";
  import { nav } from "../state.svelte";
  import { openMenu } from "./ContextMenu.svelte";
  import Cover from "./Cover.svelte";
  import VirtualList from "./VirtualList.svelte";

  let { albums }: { albums: Album[] } = $props();

  const MIN = 160;
  const GAP = 18;
  const TEXT = 52;
  let width = $state(800);
  const cols = $derived(Math.max(1, Math.floor((width + GAP) / (MIN + GAP))));
  const cell = $derived((width - GAP * (cols - 1)) / cols);
  const rows = $derived(Math.ceil(albums.length / cols));

  async function menu(e: MouseEvent, a: Album) {
    const tracks = await api.albumTracks(a.id);
    openMenu(e, trackMenu(tracks));
  }
</script>

<div class="grid-wrap" bind:clientWidth={width}>
  <VirtualList count={rows} rowHeight={cell + TEXT + GAP} item={(r) => albums.slice(r * cols, r * cols + cols)}>
    {#snippet row(items)}
      <div class="grid-row" style:grid-template-columns="repeat({cols}, 1fr)" style:gap="{GAP}px">
        {#each items ?? [] as a (a.id)}
          <div
            class="album"
            role="button"
            tabindex="0"
            onclick={() => nav.go({ kind: "album", album: a })}
            onkeydown={(e) => e.key === "Enter" && nav.go({ kind: "album", album: a })}
            oncontextmenu={(e) => menu(e, a)}
          >
            <div class="art">
              <Cover art={a.artwork} seed={a.artist + a.title} />
              <button
                class="play"
                aria-label="Play {a.title}"
                onclick={(e) => (e.stopPropagation(), api.playAlbum(a.id))}
              >
                ▶
              </button>
            </div>
            <b title={a.title}>{a.title}</b>
            <small title={a.artist}>{a.artist}{a.year ? ` · ${a.year}` : ""}</small>
          </div>
        {/each}
      </div>
    {/snippet}
  </VirtualList>
</div>

<style>
  .grid-wrap {
    height: 100%;
  }
  .grid-row {
    display: grid;
  }
  .album {
    cursor: pointer;
    min-width: 0;
    outline: none;
  }
  .art {
    position: relative;
    transition: transform 0.18s;
  }
  .album:hover .art,
  .album:focus-visible .art {
    transform: translateY(-3px);
  }
  .play {
    position: absolute;
    right: 8px;
    bottom: 8px;
    width: 38px;
    height: 38px;
    border-radius: 50%;
    background: var(--accent);
    color: #fff;
    opacity: 0;
    transform: translateY(4px);
    transition: 0.18s;
    box-shadow: 0 6px 18px rgb(0 0 0 / 0.4);
  }
  .album:hover .play,
  .album:focus-visible .play {
    opacity: 1;
    transform: none;
  }
  b,
  small {
    display: block;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  b {
    margin-top: 8px;
    font-weight: 600;
  }
  small {
    color: var(--muted);
  }
</style>
