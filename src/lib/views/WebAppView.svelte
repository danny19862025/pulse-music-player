<!-- YouTube Music / Apple Music section: the service's own web app in its own window. -->
<script lang="ts">
  import { sources } from "../state.svelte";
  import { web, webapps, wTry } from "../webapps.svelte";

  let { id }: { id: "youtube" | "apple" } = $props();
  const status = $derived(sources.get(id));
  const st = $derived(web.of(id));

  const INFO = {
    youtube: {
      name: "YouTube Music",
      color: "#ff0033",
      tagline: "The real YouTube Music app (your library, mixes and playlists) in its own Resonance window.",
      signIn: [
        "Sign in with your Google account inside the YouTube Music window.",
        "Google sometimes blocks sign-in inside app windows (“This browser or app may not be secure”). If that happens, you can still use YouTube Music without signing in. Tell me and we can look at the YouTube API option instead.",
      ],
      account: "YouTube Music Premium is optional. Without it you'll hear ads and can't play in the background on mobile, as on the website.",
    },
    apple: {
      name: "Apple Music",
      color: "#fa2d48",
      tagline: "Apple's official Apple Music web player in its own Resonance window. No developer account needed.",
      signIn: ["Click “Sign In” in the Apple Music window and use your Apple Account. Apple may ask for a code from one of your devices."],
      account: "An Apple Music subscription is needed for full songs. Without one, Apple plays previews.",
    },
  } as const;
  const info = $derived(INFO[id]);

  async function clear() {
    if (!confirm(`Sign out of ${info.name} and forget its saved data on this PC? (Your ${info.name} account isn't affected.)`)) return;
    await wTry(webapps.clearData(id));
  }
</script>

<div class="view" style:--svc={info.color}>
  <header>
    <small class="kicker">Source</small>
    <h1>{info.name}</h1>
    <p class="sub">{info.tagline}</p>
    <div class="chips">
      <span class="chip" class:ok={st.open}>{st.open ? "Window open" : "Window closed"}</span>
      {#if st.playing}<span class="chip ok">{st.muted ? "Playing (muted)" : "Playing"}</span>{/if}
      {#if status?.active}<span class="chip ok">Active source</span>{/if}
    </div>
  </header>

  <div class="scroll">
    <div class="actions">
      <button class="primary svc" onclick={() => wTry(webapps.open(id))}>{st.open ? `Show ${info.name}` : `Open ${info.name}`}</button>
      {#if st.open}
        <button class="ghost" onclick={() => wTry(webapps.setMuted(id, !st.muted))}>{st.muted ? "Unmute" : "Mute"}</button>
        <button class="ghost" onclick={() => wTry(webapps.close(id))}>Close window</button>
      {/if}
    </div>

    <section>
      <h2>Signing in</h2>
      <ul>
        {#each info.signIn as line (line)}<li>{line}</li>{/each}
        <li>{info.account}</li>
      </ul>
    </section>

    <section>
      <h2>How it works with the rest of Resonance</h2>
      <ul>
        <li>Browse and play inside the {info.name} window. Its controls are the service's own; Resonance's player bar can show, mute or unmute it.</li>
        <li>When {info.name} starts playing, Resonance pauses your other sources. When another source starts, Resonance <b>mutes</b> this window (it can't pause the page). Click the window or <b>Unmute</b> to hear it again.</li>
        <li>Only one source plays at a time, and nothing is mixed between services.</li>
      </ul>
    </section>

    <section>
      <h2>Privacy and the rules</h2>
      <ul>
        <li>This is {info.name}'s own website. Resonance doesn't read, change or scrape the page, and the page can't access Resonance.</li>
        <li>Its sign-in and data are kept in a separate profile used only by {info.name}, isolated from Resonance and other services.</li>
        <li>Links to other websites open in your normal browser.</li>
      </ul>
      <button class="ghost danger" onclick={clear}>Sign out and forget {info.name} data on this PC</button>
    </section>
  </div>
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
  }
  .chip {
    font-size: 11.5px;
    padding: 3px 10px;
    border-radius: 999px;
    border: 1px solid var(--line);
    color: var(--muted);
  }
  .chip.ok {
    color: var(--svc);
    border-color: color-mix(in srgb, var(--svc) 55%, transparent);
  }
  .scroll {
    overflow-y: auto;
    flex: 1;
    max-width: 720px;
  }
  .actions {
    display: flex;
    gap: 8px;
    margin: 14px 0 6px;
  }
  .primary.svc {
    background: var(--svc);
    font-size: 14.5px;
    padding: 10px 22px;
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
    margin: 0 0 10px;
    padding-left: 18px;
    color: var(--muted);
    line-height: 1.6;
  }
  .danger {
    color: var(--danger);
  }
</style>
