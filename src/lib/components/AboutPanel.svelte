<!-- About Pulse (Pulse style): version, author, project links, update check and credits. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import coffee from "../assets/coffee.svg";
  import github from "../assets/github.svg";
  import Logo from "./Logo.svelte";

  const PROFILE = "https://github.com/danny19862025";
  const REPO = "https://github.com/danny19862025/pulse-music-player";
  const RELEASES = `${REPO}/releases/latest`;
  const COFFEE = "https://buymeacoffee.com/danny1986";

  type Info = { version: string; os: string; arch: string };
  let info = $state<Info | null>(null);
  let status = $state("");
  let checking = $state(false);

  $effect(() => {
    invoke<Info>("app_info").then((i) => (info = i)).catch(() => {});
  });

  const osName = $derived(
    info ? ({ windows: "Windows", linux: "Linux", macos: "macOS" } as Record<string, string>)[info.os] ?? info.os : "",
  );
  const webview = $derived(!info ? "" : info.os === "windows" ? "WebView2" : info.os === "macos" ? "WKWebView" : "WebKitGTK");

  function open(url: string) {
    invoke("open_about_link", { url }).catch((e) => (status = String(e)));
  }
  function openSettingsFolder() {
    invoke("open_settings_folder").catch((e) => (status = String(e)));
  }
  async function check() {
    checking = true;
    status = "Checking GitHub for the latest release…";
    try {
      const r = await invoke<{ current: string; latest: string; newer: boolean }>("check_for_update");
      status = r.newer
        ? `Pulse ${r.latest} is available (you have ${r.current}). Open Releases to download it.`
        : `You're up to date: Pulse ${r.current} is the latest release.`;
    } catch (e) {
      status = String(e);
    } finally {
      checking = false;
    }
  }

  const CREDITS: [string, string][] = [
    ["Tauri 2", "Desktop app shell (MIT / Apache-2.0)"],
    ["Rust", "Audio engine, library and streaming core"],
    ["Svelte 5", "User interface (MIT)"],
    ["Symphonia", "Audio decoding: FLAC, MP3, AAC/ALAC, Vorbis, Opus, WAV… (MPL-2.0)"],
    ["cpal + WASAPI", "Sound output, including bit-perfect exclusive mode on Windows (Apache-2.0 / MIT)"],
    ["Rubato", "High-quality sample-rate conversion (MIT / Apache-2.0)"],
    ["SQLite (rusqlite)", "Library database with instant full-text search (public domain / MIT)"],
    ["Lofty", "Reading tags and cover art (MIT / Apache-2.0)"],
    ["souvlaki", "Media keys and the system media controls (MIT)"],
    ["keyring", "Sign-ins kept in your system's credential store (MIT / Apache-2.0)"],
    ["Spotify Web API (PKCE)", "Spotify library and playback control"],
    ["YouTube Data API & IFrame Player API", "Official YouTube playlists, search and playback"],
    ["Jellyfin & Subsonic APIs", "Streaming from your own server"],
    ["YouTube Music, Apple Music & SoundCloud websites", "Each service's own web player, inside Pulse"],
  ];
</script>

<div class="about">
  <section class="card hero">
    <div class="mark"><Logo size={110} /></div>
    <div class="text">
      <h2>Pulse Music Player</h2>
      <p class="meta">
        {#if info}Version {info.version} · Tauri 2 · {webview} · {osName} ({info.arch}){:else}Version …{/if}
      </p>
      <p>
        A fast, customisable desktop music player for your own files, your Jellyfin or Navidrome server, Spotify, YouTube
        Music, Apple Music and SoundCloud, with dedicated workspaces, one shared player bar and a live 10-band equaliser.
      </p>
      <b>Created by Danny Rudd</b>
    </div>
  </section>

  <h3>Project</h3>
  <div class="buttons">
    <button class="btn" onclick={() => open(REPO)}><img src={github} alt="" width="18" height="18" />Pulse · GitHub</button>
    <button class="btn coffee" onclick={() => open(COFFEE)}><img src={coffee} alt="" width="18" height="18" />Buy me a coffee</button>
    <button class="btn" onclick={openSettingsFolder}>📁 Open settings folder</button>
    <button class="btn" onclick={() => open(PROFILE)}>Danny on GitHub</button>
  </div>

  <h3>Updates</h3>
  <div class="buttons">
    <button class="btn" disabled={checking} onclick={check}>{checking ? "Checking…" : "Check for updates"}</button>
    <button class="btn" onclick={() => open(RELEASES)}>Releases ↗</button>
  </div>
  {#if status}<p class="status" aria-live="polite">{status}</p>{/if}

  <h3>Credits &amp; Technology</h3>
  <ul class="credits">
    {#each CREDITS as [name, what] (name)}<li><b>{name}</b> · {what}</li>{/each}
  </ul>
  <p class="foot">No account, no ads, no tracking. Your sign-ins stay on this computer.</p>
</div>

<style>
  .about {
    max-width: 860px;
    display: flex;
    flex-direction: column;
  }
  .card {
    background: color-mix(in srgb, var(--bg-2) 85%, transparent);
    border: 1px solid var(--line);
    border-radius: 18px;
    padding: 26px 28px;
  }
  .hero {
    display: flex;
    gap: 30px;
    align-items: center;
  }
  .mark {
    flex: none;
    padding: 0 18px;
  }
  .text h2 {
    font-size: 26px;
    margin: 0 0 4px;
    letter-spacing: -0.02em;
  }
  .meta {
    color: var(--muted);
    margin: 0 0 10px;
    font-size: 13px;
  }
  .text p {
    line-height: 1.55;
    margin: 0 0 10px;
  }
  h3 {
    font-size: 14px;
    margin: 22px 0 10px;
  }
  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
  }
  .btn {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    padding: 9px 16px;
    border-radius: 10px;
    border: 1px solid var(--line);
    background: var(--panel);
    font-weight: 600;
  }
  .btn:hover:not(:disabled) {
    border-color: color-mix(in srgb, var(--accent) 60%, transparent);
  }
  .btn img {
    filter: var(--icon-filter, none);
  }
  .coffee {
    background: #ffdd00;
    border-color: #ffdd00;
    color: #111;
  }
  .coffee:hover:not(:disabled) {
    border-color: #ffe866;
    background: #ffe433;
  }
  .status {
    color: var(--muted);
    margin: 10px 0 0;
  }
  .credits {
    list-style: none;
    padding: 0;
    margin: 0;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .credits li {
    color: var(--muted);
  }
  .credits b {
    color: var(--text);
    font-weight: 600;
  }
  .foot {
    color: var(--muted);
    font-size: 12px;
    margin: 18px 0 10px;
  }
</style>
