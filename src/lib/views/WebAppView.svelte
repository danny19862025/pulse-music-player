<!-- YouTube Music / Apple Music / SoundCloud section: the service's own web app, shown inside Pulse. -->
<script lang="ts">
  import { onDestroy } from "svelte";
  import { sources } from "../state.svelte";
  import { web, webapps, wTry } from "../webapps.svelte";
  import { prefs } from "../prefs.svelte";

  let { id, nested = false }: { id: "youtube" | "apple" | "soundcloud"; nested?: boolean } = $props();
  const status = $derived(sources.get(id));
  const st = $derived(web.of(id));

  const INFO = {
    youtube: {
      name: "YouTube Music",
      color: "#ff0033",
      tagline: "The real YouTube Music app (your library, mixes and playlists) inside Pulse.",
      signIn: "Sign in with your Google account in YouTube Music (top-right). YouTube Music Premium is optional; without it you'll hear ads, as on the website.",
    },
    apple: {
      name: "Apple Music",
      color: "#fa2d48",
      tagline: "Apple's official Apple Music web player inside Pulse. No developer account needed.",
      signIn: "Click “Sign In” and use your Apple Account. Apple may ask for a code from one of your devices. A subscription is needed for full songs (otherwise previews).",
    },
    soundcloud: {
      name: "SoundCloud",
      color: "#ff5500",
      tagline: "SoundCloud's own website inside Pulse: search, your likes, playlists and feed, in SoundCloud's player.",
      signIn: "Click “Sign in” on SoundCloud (email, Google or Apple). Pulse never sees your password; the sign-in stays in this section only. SoundCloud Go+ is optional.",
    },
  } as const;
  const info = $derived(INFO[id]);

  // The service is a separate native view placed over this box; keep it aligned.
  let box = $state<HTMLDivElement>();
  let frame = 0;
  function place() {
    cancelAnimationFrame(frame);
    frame = requestAnimationFrame(() => {
      if (box && web.of(id).open) wTry(webapps.show(id, box.getBoundingClientRect(), prefs.theme.scale));
    });
  }
  $effect(() => {
    void prefs.theme.scale; // re-place when the interface size changes
    if (!box || !st.open) return;
    place();
    const ro = new ResizeObserver(place);
    ro.observe(box);
    addEventListener("resize", place);
    return () => {
      ro.disconnect();
      removeEventListener("resize", place);
    };
  });
  // Leaving the section hides it; music keeps playing.
  onDestroy(() => {
    cancelAnimationFrame(frame);
    if (web.of(id).open) webapps.hide(id);
  });

  async function start() {
    if (box) await wTry(webapps.show(id, box.getBoundingClientRect(), prefs.theme.scale));
  }
  async function stop() {
    await wTry(webapps.close(id));
  }
  async function clear() {
    if (!confirm(`Sign out of ${info.name} and forget its saved data on this PC? (Your ${info.name} account isn't affected.)`)) return;
    await wTry(webapps.clearData(id));
  }
</script>

<div class="view" class:nested style:--svc={info.color}>
  <header class="bar">
    <div class="title">
      <span class="dot" class:live={st.playing && !st.muted}></span>
      <b>{info.name}</b>
      {#if st.playing}<small>{st.muted ? "playing · muted" : "playing"}</small>{:else if st.open}<small>open</small>{/if}
    </div>
    {#if st.open}
      <div class="ctrls">
        <button class="ghost sm" onclick={() => wTry(webapps.setMuted(id, !st.muted))}>{st.muted ? "🔇 Unmute" : "🔊 Mute"}</button>
        <button class="ghost sm" onclick={stop} title="Close {info.name} and stop its music">■ Stop</button>
        <button class="ghost sm danger" onclick={clear}>Sign out</button>
      </div>
    {/if}
  </header>

  <!-- The service's own page is placed exactly over this box. -->
  <div class="embed" bind:this={box}>
    {#if !st.open}
      <div class="intro">
        <h1>{info.name}</h1>
        <p class="sub">{info.tagline}</p>
        <button class="primary svc" onclick={start}>Open {info.name}</button>
        <ul>
          <li>{info.signIn}</li>
          <li>It keeps playing when you switch to other sections. Use <b>■ Stop</b> to close it.</li>
          <li>When {info.name} plays, your other sources pause. When another source starts, {info.name} is muted (Pulse can't pause the page). Come back here or press Unmute to hear it again.</li>
          <li>This is {info.name}'s own website in a separate, isolated profile. Pulse doesn't read or change it, and it can't access Pulse. Links to other sites open in your browser.</li>
        </ul>
        {#if status?.active}<p class="hint">{info.name} is the active source.</p>{/if}
      </div>
    {/if}
  </div>
</div>

<style>
  .view {
    margin: -16px -18px 0; /* the embedded page uses the full content area */
  }
  .view.nested {
    margin: 0;
    height: 100%;
  }
  .bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    height: 40px;
    padding: 0 14px;
    border-bottom: 1px solid var(--line);
    flex: none;
  }
  .title {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .title small {
    color: var(--muted);
  }
  .dot {
    width: 9px;
    height: 9px;
    border-radius: 50%;
    background: var(--line);
  }
  .dot.live {
    background: var(--svc);
    box-shadow: 0 0 10px var(--svc);
  }
  .ctrls {
    display: flex;
    gap: 6px;
  }
  .sm {
    padding: 3px 10px;
    font-size: 12px;
  }
  .danger {
    color: var(--danger);
  }
  .embed {
    flex: 1;
    min-height: 0;
    position: relative;
    overflow-y: auto;
  }
  .intro {
    max-width: 640px;
    padding: 28px 22px;
  }
  .intro h1 {
    margin: 0 0 4px;
  }
  .primary.svc {
    background: var(--svc);
    font-size: 14.5px;
    padding: 10px 22px;
    margin: 6px 0 14px;
  }
  ul {
    padding-left: 18px;
    color: var(--muted);
    line-height: 1.6;
  }
  .hint {
    color: var(--svc);
  }
</style>
