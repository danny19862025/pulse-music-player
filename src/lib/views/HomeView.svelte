<!-- Start page: pick a platform. Music keeps playing in the
     player bar while you switch. -->
<script lang="ts">
  import Logo from "../components/Logo.svelte";
  import PlatformIcon from "../components/PlatformIcon.svelte";
  import { PLATFORMS, type PlatformId } from "../platforms";
  import { library, nav, player, serverPlayer, sources } from "../state.svelte";
  import { spotify } from "../spotify.svelte";
  import { web } from "../webapps.svelte";
  import { ytPlayer } from "../youtube.svelte";

  let { playing = false }: { playing?: boolean } = $props();

  function isPlaying(id: PlatformId): boolean {
    switch (id) {
      case "local":
        return player.playing;
      case "server":
        return serverPlayer.playing;
      case "spotify":
        return !!spotify.state?.is_playing && !!sources.get("spotify")?.active;
      case "youtube":
        return ytPlayer.playing || web.of("youtube").playing;
      case "apple":
        return web.of("apple").playing;
      case "soundcloud":
        return web.of("soundcloud").playing;
    }
  }

  /** [label, tone] for the status pill. */
  function status(id: PlatformId): [string, "live" | "ok" | "plain"] {
    if (isPlaying(id)) return ["Playing", "live"];
    const s = sources.get(id);
    switch (id) {
      case "local":
        return library.stats.albums ? [`${library.stats.albums.toLocaleString()} albums`, "ok"] : ["Add your music", "plain"];
      case "apple":
      case "soundcloud":
        return web.of(id).open ? ["Open", "ok"] : ["Website", "plain"];
      case "youtube":
        return s?.connected ? ["Signed in", "ok"] : ["Sign in", "plain"];
      default:
        return s?.connected ? ["Connected", "ok"] : ["Sign in", "plain"];
    }
  }
</script>

<div class="home">
  <div class="top">
    <button class="chip" onclick={() => nav.go({ kind: "settings" }, true)}>Equalizer &amp; Settings</button>
  </div>
  <div class="center">
    <div class="hero">
      <Logo size={72} text big {playing} />
      <p class="subtitle">Choose where to listen. Everything plays through the same player bar, and only one source plays at a time.</p>
    </div>
    <div class="cards">
      {#each PLATFORMS as p (p.id)}
        {@const [label, tone] = status(p.id)}
        <button class="card" style:--pc={p.color ?? "var(--accent)"} onclick={() => nav.open(p.id)}>
          <div class="card-top">
            <span class="icon"><PlatformIcon id={p.id} /></span>
            <span class="pill {tone}">{#if tone === "live"}<i class="eq"></i>{/if}{label}</span>
          </div>
          <div class="body">
            <h2>{p.name}</h2>
            <p>{p.tagline}</p>
          </div>
          <div class="cta"><span>Open {p.name}</span><span class="arrow">→</span></div>
        </button>
      {/each}
    </div>
    <p class="foot">Amazon Music has no public API for apps, so it isn't available.</p>
  </div>
</div>

<style>
  .home {
    height: 100%;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    padding: 16px 24px 28px;
    background:
      radial-gradient(circle at 18% 8%, color-mix(in srgb, var(--accent) 14%, transparent), transparent 45%),
      radial-gradient(circle at 85% 22%, rgb(99 102 241 / 0.1), transparent 42%);
  }
  .top {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
  }
  .chip {
    font-size: 12px;
    font-weight: 600;
    padding: 6px 12px;
    border-radius: 999px;
    border: 1px solid var(--line);
    background: var(--panel);
  }
  .chip:hover {
    border-color: var(--accent);
  }
  .center {
    width: min(920px, 100%);
    margin: auto;
    display: flex;
    flex-direction: column;
    gap: 26px;
  }
  .hero {
    display: flex;
    flex-direction: column;
    align-items: center;
    text-align: center;
    gap: 10px;
  }
  .subtitle {
    color: var(--muted);
    max-width: 460px;
    line-height: 1.5;
    margin: 0;
  }
  .cards {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(260px, 1fr));
    gap: 14px;
  }
  .card {
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    gap: 12px;
    padding: 18px 20px;
    border-radius: 16px;
    border: 1px solid var(--line);
    background: color-mix(in srgb, var(--bg-2) 85%, transparent);
    text-align: left;
    transition:
      transform 0.18s ease,
      border-color 0.18s ease,
      box-shadow 0.2s ease,
      background 0.18s ease;
  }
  .card:hover {
    transform: translateY(-3px);
    border-color: color-mix(in srgb, var(--pc) 65%, transparent);
    background: linear-gradient(150deg, color-mix(in srgb, var(--pc) 14%, transparent), var(--bg-2));
    box-shadow: 0 14px 34px color-mix(in srgb, var(--pc) 16%, transparent);
  }
  .card-top {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  .icon {
    width: 46px;
    height: 46px;
    border-radius: 13px;
    display: grid;
    place-items: center;
    background: var(--panel);
    border: 1px solid var(--line);
  }
  .pill {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-size: 11px;
    font-weight: 600;
    padding: 4px 10px;
    border-radius: 999px;
    background: var(--panel);
    color: var(--muted);
  }
  .pill.ok {
    background: color-mix(in srgb, var(--pc) 18%, transparent);
    color: color-mix(in srgb, var(--pc) 70%, var(--text));
  }
  .pill.live {
    background: var(--pc);
    color: #fff;
  }
  .eq {
    width: 10px;
    height: 9px;
    background: linear-gradient(currentColor, currentColor) 0 100% / 2px 60% no-repeat,
      linear-gradient(currentColor, currentColor) 4px 100% / 2px 100% no-repeat,
      linear-gradient(currentColor, currentColor) 8px 100% / 2px 40% no-repeat;
  }
  h2 {
    font-size: 18px;
    letter-spacing: -0.02em;
    margin: 0 0 4px;
  }
  .body p {
    font-size: 12.5px;
    color: var(--muted);
    line-height: 1.45;
    margin: 0;
  }
  .cta {
    display: flex;
    justify-content: space-between;
    padding-top: 10px;
    border-top: 1px solid var(--line);
    font-size: 13px;
    font-weight: 600;
    color: color-mix(in srgb, var(--pc) 75%, var(--text));
  }
  .arrow {
    transition: transform 0.16s ease;
  }
  .card:hover .arrow {
    transform: translateX(4px);
  }
  .foot {
    text-align: center;
    font-size: 12px;
    color: var(--muted);
    margin: 0;
  }
</style>
