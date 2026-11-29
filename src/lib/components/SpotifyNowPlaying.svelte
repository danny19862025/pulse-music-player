<!-- Right panel while Spotify is active: Spotify's own queue (never mixed with the local queue). -->
<script lang="ts">
  import { artists, img, sp, spotify, type SpTrack } from "../spotify.svelte";

  const t = $derived(spotify.state?.item ?? null);
  let queue = $state<SpTrack[]>([]);

  // Refresh Spotify's queue when the track changes (not on every poll: API quota is shared).
  let lastUri = "";
  $effect(() => {
    const uri = t?.uri ?? "";
    if (uri !== lastUri) {
      lastUri = uri;
      sp.queue().then((q) => (queue = q.queue.slice(0, 30))).catch(() => (queue = []));
    }
  });
</script>

<aside class="np">
  {#if t}
    <div class="art">{#if img(t.album?.images, 300)}<img src={img(t.album?.images, 300)} alt="" />{/if}</div>
    <div class="title">{t.name}</div>
    <div class="artist">{artists(t)}{t.album ? ` — ${t.album.name}` : ""}</div>
    {#if t.external_urls.spotify}
      <button class="open" onclick={() => sp.open(t.external_urls.spotify!)}>Open in Spotify ↗</button>
    {/if}
  {:else}
    <div class="art empty">♫</div>
    <div class="title muted">Nothing playing on Spotify</div>
    <div class="artist">Pick a playlist or album in the Spotify section.</div>
  {/if}
  <div class="qhead"><b>Up next <small>· Spotify queue</small></b></div>
  <div class="queue">
    {#each queue as q, i (i + (q.uri ?? ""))}
      <div class="qitem">
        {#if img(q.album?.images, 64)}<img src={img(q.album?.images, 64)} alt="" />{:else}<span class="ph"></span>{/if}
        <div class="qtext"><span>{q.name}</span><small>{artists(q)}</small></div>
      </div>
    {:else}
      <p class="muted small">Spotify's queue is empty.</p>
    {/each}
  </div>
</aside>

<style>
  .np {
    --spotify: #1ed760;
    display: flex;
    flex-direction: column;
    height: 100%;
    padding: 14px;
    min-width: 0;
  }
  .art {
    width: 100%;
    max-width: 340px;
    aspect-ratio: 1;
    align-self: center;
    border-radius: 14px;
    overflow: hidden;
    margin-bottom: 14px;
    background: linear-gradient(135deg, #1ed76044, #121212);
    box-shadow: 0 20px 50px rgb(0 0 0 / 0.45);
  }
  .art img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .empty {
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
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .open {
    color: var(--spotify);
    font-size: 12.5px;
    margin: 6px 0;
    align-self: flex-start;
  }
  .qhead {
    margin: 10px 0 8px;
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
    padding: 6px;
    border-radius: 8px;
  }
  .qitem img,
  .ph {
    width: 36px;
    height: 36px;
    border-radius: 5px;
    flex: none;
    background: var(--panel);
  }
  .qtext {
    min-width: 0;
    display: flex;
    flex-direction: column;
  }
  .qtext span,
  .qtext small {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .qtext small {
    color: var(--muted);
  }
  .small {
    font-size: 12.5px;
  }
</style>
