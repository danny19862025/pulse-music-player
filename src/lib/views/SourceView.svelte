<!-- Connect screen for a streaming service. Each service is its own section. -->
<script lang="ts">
  import { credentialStore } from "../os";
  import { api, type SourceId } from "../api";
  import { attempt, sources, toasts } from "../state.svelte";

  let { id }: { id: SourceId } = $props();
  const s = $derived(sources.get(id));

  type Info = { tagline: string; how: string[]; needs: string[]; step: string; terms: string };
  const INFO: Record<Exclude<SourceId, "local" | "server" | "soundcloud">, Info> = {
    spotify: {
      tagline: "Browse your Spotify library in Pulse and control the Spotify app.",
      how: [
        "Your playlists, saved albums and search appear here.",
        "Play, pause, skip, seek and volume control the Spotify app on this PC, your phone or a speaker (Spotify Connect).",
        "Sound comes from Spotify itself, so Pulse needs no DRM and never touches Spotify audio.",
      ],
      needs: ["Spotify Premium", "A free Spotify developer app (step-by-step instructions are shown when you connect)"],
      step: "Step 2b",
      terms: "Uses only the official Spotify Web API.",
    },
    apple: {
      tagline: "Play Apple Music inside Pulse with Apple's official MusicKit.",
      how: [
        "Your Apple Music library, playlists and the catalogue appear here.",
        "Playback runs in a separate, sandboxed Apple Music window. If your system can't play Apple's protected audio there, you'll get browse/search with “Open in Apple Music” instead.",
      ],
      needs: ["An Apple Music subscription", "An Apple Developer Program membership (about $99/year) to create a MusicKit key"],
      step: "Step 2d",
      terms: "Uses only Apple's official MusicKit.",
    },
    youtube: {
      tagline: "Search YouTube and play your YouTube playlists with YouTube's official player.",
      how: [
        "Videos play in YouTube's own embedded player, shown as video as YouTube's terms require (no audio-only).",
        "This is YouTube, not YouTube Music: YouTube Music has no official API.",
      ],
      needs: ["A free Google Cloud project with the YouTube Data API enabled (instructions shown when you connect)"],
      step: "Step 2e",
      terms: "Uses only the official YouTube IFrame Player and Data API.",
    },
  };
  const info = $derived(id === "local" || id === "server" || id === "soundcloud" ? null : INFO[id]);

  async function disconnect() {
    if (!s || !confirm(`Disconnect ${s.name}? Saved sign-in details are removed from ${credentialStore}.`)) return;
    if ((await attempt(api.disconnectSource(id))) !== undefined) toasts.show(`Disconnected ${s.name}`);
  }
</script>

<div class="view">
  {#if s && info}
    <header>
      <small class="kicker">Source</small>
      <h1>{s.name}</h1>
      <p class="sub">{info.tagline}</p>
      <div class="chips">
        <span class="chip" class:ok={s.available}>{s.available ? "Available" : `Coming in ${info.step}`}</span>
        <span class="chip" class:ok={s.configured}>{s.configured ? "Set up" : "Not set up"}</span>
        <span class="chip" class:ok={s.connected}>{s.connected ? "Signed in" : "Not signed in"}</span>
        {#if s.active}<span class="chip ok">Active source</span>{/if}
      </div>
    </header>

    <div class="scroll">
      <section>
        <h2>How it works</h2>
        <ul>{#each info.how as line (line)}<li>{line}</li>{/each}</ul>
      </section>
      <section>
        <h2>You'll need</h2>
        <ul>{#each info.needs as line (line)}<li>{line}</li>{/each}</ul>
      </section>
      <section>
        <h2>Your privacy and the rules</h2>
        <ul>
          <li>{info.terms} No scraping, downloading or DRM workarounds.</li>
          <li>You sign in on {s.name}'s own page in your browser. Pulse never sees your password.</li>
          <li>Sign-in tokens and keys are kept only in {credentialStore}, never in files.</li>
          <li>{s.name} has its own section, queue and player. Starting it pauses everything else, and nothing is mixed with other sources.</li>
        </ul>
      </section>
      {#if s.connected}
        <button class="ghost danger" onclick={disconnect}>Disconnect {s.name}</button>
      {/if}
    </div>
  {/if}
</div>

<style>
  .kicker {
    text-transform: uppercase;
    letter-spacing: 1px;
    color: var(--muted);
    font-size: 11px;
  }
  .chips {
    display: flex;
    gap: 6px;
    flex-wrap: wrap;
    margin-bottom: 8px;
  }
  .chip {
    font-size: 11.5px;
    padding: 3px 10px;
    border-radius: 999px;
    border: 1px solid var(--line);
    color: var(--muted);
  }
  .chip.ok {
    color: var(--accent);
    border-color: color-mix(in srgb, var(--accent) 50%, transparent);
  }
  .scroll {
    overflow-y: auto;
    flex: 1;
    max-width: 720px;
  }
  section {
    padding: 12px 0;
    border-bottom: 1px solid var(--line);
  }
  h2 {
    font-size: 15px;
    margin: 0 0 8px;
  }
  ul {
    margin: 0;
    padding-left: 18px;
    color: var(--muted);
    line-height: 1.6;
  }
  .danger {
    margin-top: 16px;
    color: var(--danger);
  }
</style>
