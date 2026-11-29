<!-- Right panel while YouTube is active: YouTube's official player (must stay visible) + the YouTube queue. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { formatDuration } from "../format";
  import { ytPlayer } from "../youtube.svelte";

  let host = $state<HTMLDivElement>();
  onMount(() => {
    const el = document.createElement("div");
    host!.appendChild(el);
    ytPlayer.mount(el).catch((e) => console.error(e));
    return () => ytPlayer.unmount();
  });
  const upcoming = $derived(ytPlayer.queue.slice(ytPlayer.index + 1, ytPlayer.index + 40));
</script>

<aside class="np">
  <!-- YouTube's player: at least 200×200 and never hidden, per YouTube's terms. -->
  <div class="video" bind:this={host}></div>
  {#if ytPlayer.current}
    <div class="title">{ytPlayer.current.title}</div>
    <div class="artist">{ytPlayer.current.channel}</div>
  {:else}
    <div class="title muted">Nothing playing on YouTube</div>
    <div class="artist">Pick a playlist, liked songs or a search result.</div>
  {/if}
  <div class="qhead"><b>Up next <small>· YouTube queue</small></b></div>
  <div class="queue">
    {#each upcoming as v, k (k + v.id)}
      <button class="qitem" ondblclick={() => ytPlayer.jump(ytPlayer.index + 1 + k)}>
        {#if v.thumbnail}<img src={v.thumbnail} alt="" />{/if}
        <span class="t"><span>{v.title}</span><small>{v.channel}</small></span>
        <small class="muted">{v.duration ? formatDuration(v.duration) : ""}</small>
      </button>
    {:else}
      <p class="muted small">End of the YouTube queue.</p>
    {/each}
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
  .video {
    width: 100%;
    aspect-ratio: 16 / 9;
    min-height: 200px;
    min-width: 200px;
    border-radius: 12px;
    overflow: hidden;
    background: #000;
    margin-bottom: 12px;
  }
  .video :global(iframe) {
    width: 100%;
    height: 100%;
    border: 0;
  }
  .title {
    font-size: 16px;
    font-weight: 650;
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }
  .artist {
    color: var(--muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .qhead {
    margin: 12px 0 8px;
  }
  .qhead small {
    color: var(--muted);
    font-weight: 400;
  }
  .queue {
    flex: 1;
    overflow-y: auto;
  }
  .qitem {
    display: flex;
    gap: 10px;
    align-items: center;
    width: 100%;
    text-align: left;
    padding: 6px;
    border-radius: 8px;
  }
  .qitem:hover {
    background: var(--panel);
  }
  .qitem img {
    width: 48px;
    height: 27px;
    object-fit: cover;
    border-radius: 4px;
    flex: none;
  }
  .t {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }
  .t span,
  .t small {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .t small {
    color: var(--muted);
  }
  .small {
    font-size: 12.5px;
  }
</style>
