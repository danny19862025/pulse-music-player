<!-- About Pulse: version, author, links, and a check for new releases (styled like ArchEasy's About). -->
<script lang="ts" module>
  let shown = $state(false);
  export function openAbout() {
    shown = true;
  }
</script>

<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import coffee from "../assets/coffee.svg";
  import github from "../assets/github.svg";
  import Logo from "./Logo.svelte";

  const PROFILE = "https://github.com/danny19862025";
  const REPO = "https://github.com/danny19862025/pulse-music-player";
  const RELEASES = `${REPO}/releases/latest`;
  const COFFEE = "https://buymeacoffee.com/danny1986";

  let version = $state("");
  let status = $state("Check for new Pulse Music Player releases on GitHub.");
  let checking = $state(false);
  let closeBtn = $state<HTMLButtonElement>();

  $effect(() => {
    if (!shown) return;
    if (!version) invoke<{ version: string }>("app_info").then((i) => (version = i.version)).catch(() => {});
    closeBtn?.focus();
  });

  function close() {
    shown = false;
  }
  function open(url: string) {
    invoke("open_about_link", { url }).catch((e) => (status = String(e)));
  }
  async function check() {
    checking = true;
    status = "Checking GitHub for the latest stable release…";
    try {
      const r = await invoke<{ current: string; latest: string; newer: boolean }>("check_for_update");
      status = r.newer
        ? `Pulse ${r.latest} is available (you have ${r.current}). Open Releases to download it.`
        : `You're up to date — Pulse ${r.current} is the latest release.`;
    } catch (e) {
      status = String(e);
    } finally {
      checking = false;
    }
  }
</script>

{#if shown}
  <div class="backdrop" role="presentation" onclick={close}>
    <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
    <div
      class="window"
      role="dialog"
      aria-modal="true"
      aria-labelledby="about-title"
      tabindex="-1"
      onclick={(e) => e.stopPropagation()}
      onkeydown={(e) => e.key === "Escape" && (e.stopPropagation(), close())}
    >
      <header>
        <span id="about-title">About Pulse Music Player</span>
        <button class="x" aria-label="Close About" title="Close About" onclick={close}>×</button>
      </header>
      <div class="body">
        <div class="hero">
          <Logo size={72} />
          <div class="identity">
            <h2>Pulse Music Player</h2>
            <span class="muted">Version {version || "…"}</span>
            <b>Created by Danny Rudd</b>
          </div>
        </div>
        <div class="overview">
          <div class="description">
            <p>A customisable desktop music player that brings all your music into one place.</p>
            <p>
              Play your own files, stream from Jellyfin or Navidrome, and listen to Spotify, YouTube Music, SoundCloud and
              Apple Music — all through the same player bar, with only one source playing at a time.
            </p>
            <p>Change the theme, layout, equalizer and keyboard shortcuts to make it yours.</p>
            <p class="muted">Built with Rust, Tauri and Svelte.</p>
          </div>
          <div class="links">
            <button class="link" title="Open Danny Rudd’s GitHub profile" onclick={() => open(PROFILE)}>
              <img src={github} alt="" width="24" height="24" />danny19862025 · GitHub
            </button>
            <button class="link" title="Support Danny on Buy Me a Coffee" onclick={() => open(COFFEE)}>
              <img src={coffee} alt="" width="24" height="24" />Buy Me a Coffee
            </button>
          </div>
        </div>
        <div class="updates">
          <button class="link plain" onclick={() => open(REPO)}>Pulse Music Player on GitHub ↗</button>
          <div class="row">
            <button class="ghost" disabled={checking} onclick={check}>Check for updates</button>
            <button class="link plain" onclick={() => open(RELEASES)}>Releases ↗</button>
          </div>
          <p class="status" aria-live="polite">{status}</p>
        </div>
        <div class="footer"><button bind:this={closeBtn} class="ghost" onclick={close}>Close</button></div>
      </div>
    </div>
  </div>
{/if}

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    z-index: 210;
    background: rgb(0 0 0 / 0.45);
    display: grid;
    place-items: center;
    animation: fade 0.2s ease-out;
  }
  .window {
    width: min(840px, calc(100vw - 40px));
    max-height: calc(100vh - 40px);
    overflow: auto;
    background: var(--bg-2);
    border: 1px solid var(--line);
    border-radius: 14px;
    box-shadow: 0 30px 80px rgb(0 0 0 / 0.6);
    outline: none;
  }
  header {
    display: flex;
    align-items: center;
    justify-content: center;
    position: relative;
    padding: 10px 16px;
    border-bottom: 1px solid var(--line);
    font-weight: 700;
  }
  .x {
    position: absolute;
    right: 10px;
    font-size: 22px;
    line-height: 1;
    padding: 2px 10px;
    border-radius: 8px;
    color: var(--muted);
  }
  .x:hover {
    background: var(--panel);
    color: var(--text);
  }
  .body {
    display: flex;
    flex-direction: column;
    gap: 18px;
    padding: 20px 28px;
    animation: rise 0.32s cubic-bezier(0.33, 1, 0.68, 1);
  }
  .hero {
    display: flex;
    align-items: center;
    gap: 20px;
  }
  .identity {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  h2 {
    margin: 0;
    font-size: 26px;
  }
  .muted {
    color: var(--muted);
  }
  .overview {
    display: flex;
    gap: 24px;
  }
  .description {
    flex: 1;
    max-width: 72ch;
    line-height: 1.5;
    user-select: text;
  }
  .description p {
    margin: 0 0 10px;
  }
  .links {
    display: flex;
    flex-direction: column;
    gap: 12px;
    align-items: flex-start;
  }
  .link {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    color: var(--accent);
    padding: 4px 6px;
    border-radius: 8px;
    white-space: nowrap;
  }
  .link:hover {
    background: var(--panel);
    text-decoration: underline;
  }
  .link.plain {
    align-self: flex-start;
  }
  .updates {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .status {
    margin: 0;
    color: var(--muted);
  }
  .footer {
    display: flex;
    justify-content: flex-end;
  }
  @media (max-width: 700px) {
    .overview {
      flex-direction: column;
    }
  }
  @keyframes fade {
    from {
      opacity: 0;
    }
  }
  @keyframes rise {
    from {
      opacity: 0;
      transform: translateY(12px);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .backdrop,
    .body {
      animation: none;
    }
  }
</style>
