<!-- A Spotify playlist or album. -->
<script lang="ts">
  import { untrack } from "svelte";
  import SpotifyTracks from "../components/SpotifyTracks.svelte";
  import { img, sp, spTry, type SpAlbum, type SpPlaylist, type SpTrack } from "../spotify.svelte";

  let { list, id, title }: { list: "playlist" | "album"; id: string; title: string } = $props();
  let tracks = $state<SpTrack[]>([]);
  let info = $state<SpPlaylist | SpAlbum | null>(null);
  let hidden = $state(false); // Spotify hides other people's playlist contents from personal apps
  let next = $state(false);
  let loading = $state(false);

  async function load(reset: boolean) {
    loading = true;
    if (list === "album") {
      if (reset) {
        const a = await spTry(sp.album(id));
        info = a ?? null;
        tracks = a?.tracks?.items ?? [];
        next = !!a?.tracks?.next;
      } else {
        const p = await spTry(sp.albumTracks(id, tracks.length));
        if (p) [tracks, next] = [[...tracks, ...p.items], !!p.next];
      }
    } else {
      if (reset) info = (await spTry(sp.playlist(id))) ?? null;
      try {
        const p = await sp.playlistItems(id, reset ? 0 : tracks.length);
        const items = p.items.map((x) => x.item).filter((t): t is SpTrack => !!t);
        tracks = reset ? items : [...tracks, ...items];
        next = !!p.next;
      } catch {
        hidden = true; // 403/404 for playlists you neither own nor collaborate on
      }
    }
    loading = false;
  }
  $effect(() => {
    void id;
    void list;
    untrack(() => load(true));
  });

  const uri = $derived(info?.uri ?? null);
  const cover = $derived(img(info?.images ?? null, 300));
  const sub = $derived(
    !info
      ? ""
      : "owner" in info
        ? `Playlist · ${info.owner.display_name ?? ""}${info.items?.total != null ? ` · ${info.items.total} tracks` : ""}`
        : `Album · ${info.artists.map((a) => a.name).join(", ")}${info.release_date ? ` · ${info.release_date.slice(0, 4)}` : ""}`,
  );
  const link = $derived(info?.external_urls.spotify ?? null);

  function playFrom(i: number) {
    if (uri) spTry(sp.play({ contextUri: uri, offset: i }));
  }
</script>

<div class="view sp">
  <header class="hero">
    <div class="art">{#if cover}<img src={cover} alt="" />{/if}</div>
    <div>
      <small class="kicker">Spotify</small>
      <h1>{info?.name ?? title}</h1>
      <p class="sub">{sub}</p>
      <div class="actions">
        <button class="primary spotify" disabled={!uri} onclick={() => uri && spTry(sp.play({ contextUri: uri }))}>▶ Play</button>
        {#if link}<button class="ghost" onclick={() => sp.open(link!)}>Open in Spotify</button>{/if}
      </div>
    </div>
  </header>
  <div class="scroll">
    {#if hidden}
      <p class="muted">
        Spotify only shows the track list of playlists you own or collaborate on to personal apps. You can still play
        this playlist with ▶ Play.
      </p>
    {:else}
      <SpotifyTracks {tracks} showAlbum={list === "playlist"} onplay={playFrom} />
      {#if next}<button class="ghost more" disabled={loading} onclick={() => load(false)}>Load more</button>{/if}
    {/if}
  </div>
</div>

<style>
  .sp {
    --spotify: #1ed760;
  }
  .hero {
    display: flex;
    gap: 20px;
    align-items: flex-end;
    margin-bottom: 16px;
  }
  .art {
    width: 170px;
    aspect-ratio: 1;
    flex: none;
    border-radius: var(--radius);
    overflow: hidden;
    background: linear-gradient(135deg, #1ed76055, #121212);
    box-shadow: 0 10px 30px rgb(0 0 0 / 0.4);
  }
  .art img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .kicker {
    text-transform: uppercase;
    letter-spacing: 1px;
    color: var(--spotify);
    font-size: 11px;
  }
  h1 {
    margin: 4px 0;
    font-size: 28px;
  }
  .actions {
    display: flex;
    gap: 8px;
  }
  .primary.spotify {
    background: var(--spotify);
    color: #000;
  }
  .scroll {
    overflow-y: auto;
    flex: 1;
  }
  .more {
    margin: 14px 0;
  }
</style>
