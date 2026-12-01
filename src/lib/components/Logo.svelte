<!-- Animated Pulse logo: glowing halo, rings that ripple
     faster while music plays, and letters that dance. Respects reduced motion. -->
<script lang="ts">
  import { onMount } from "svelte";

  let {
    size = 42,
    playing = false,
    text = false,
    big = false,
    intro = false,
  }: { size?: number; playing?: boolean; text?: boolean; big?: boolean; /** Dance for a few seconds when shown. */ intro?: boolean } =
    $props();
  const letters = "Pulse".split("");

  // Four dance cycles (0.9 s each, plus the letter stagger), then settle unless music plays.
  let introOn = $state(false);
  onMount(() => {
    if (!intro) return;
    introOn = true;
    const t = setTimeout(() => (introOn = false), 3900);
    return () => clearTimeout(t);
  });
  const dancing = $derived(playing || introOn);
</script>

<span class="logo" class:dancing class:big>
  <span class="mark" style:width="{size}px" style:height="{size}px">
    <span class="halo"></span>
    <svg viewBox="0 0 120 120" width={size} height={size} aria-hidden="true">
      <defs>
        <linearGradient id="lg-tile" x1="10" y1="10" x2="110" y2="110" gradientUnits="userSpaceOnUse">
          <stop offset="0" stop-color="var(--accent)" />
          <stop offset="1" stop-color="var(--accent-2)" />
        </linearGradient>
      </defs>
      <rect x="10" y="10" width="100" height="100" rx="30" fill="url(#lg-tile)" />
      <rect x="10" y="10" width="100" height="46" rx="30" fill="#fff" fill-opacity="0.14" />
      <circle cx="60" cy="60" r="10" fill="#fff" />
      <g fill="none" stroke="#fff" stroke-linecap="round">
        <path class="ring r1" d="M 60 38 A 22 22 0 0 1 82 60 M 60 82 A 22 22 0 0 1 38 60" stroke-width="7" />
        <path class="ring r2" d="M 60 24 A 36 36 0 0 1 96 60 M 60 96 A 36 36 0 0 1 24 60" stroke-width="6" />
      </g>
    </svg>
  </span>
  {#if text}
    <span class="word" aria-label="Pulse">
      {#each letters as l, i (i)}<span style:animation-delay="{i * 0.08}s">{l}</span>{/each}
    </span>
  {/if}
</span>

<style>
  .logo {
    display: inline-flex;
    align-items: center;
    gap: 10px;
  }
  .mark {
    position: relative;
    display: grid;
    place-items: center;
    flex: none;
  }
  .halo {
    position: absolute;
    inset: 8%;
    border-radius: 50%;
    background: radial-gradient(circle, color-mix(in srgb, var(--accent) 55%, transparent), transparent 72%);
    filter: blur(8px);
    animation: halo 3.6s ease-in-out infinite;
  }
  svg {
    position: relative;
    overflow: visible;
  }
  .ring {
    transform-box: view-box;
    transform-origin: 60px 60px;
    animation: ripple 2.4s ease-in-out infinite;
  }
  .r2 {
    animation-delay: 0.4s;
    opacity: 0.7;
  }
  .dancing .ring {
    animation-duration: 0.9s;
  }
  .word {
    display: inline-flex;
    font-size: 17px;
    font-weight: 750;
    letter-spacing: -0.02em;
  }
  .big .word {
    font-size: 44px;
    letter-spacing: -0.03em;
  }
  .big {
    flex-direction: column;
    gap: 14px;
  }
  .word span {
    display: inline-block;
  }
  .dancing .word span {
    animation: dance 0.9s cubic-bezier(0.45, 0.05, 0.55, 0.95) infinite;
  }
  @keyframes halo {
    0%,
    100% {
      opacity: 0.6;
      transform: scale(0.94);
    }
    50% {
      opacity: 1;
      transform: scale(1.1);
    }
  }
  @keyframes ripple {
    0%,
    100% {
      transform: scale(0.9);
    }
    50% {
      transform: scale(1.06);
    }
  }
  @keyframes dance {
    0%,
    100% {
      transform: translateY(0) rotate(0) scale(1);
      color: var(--text);
      text-shadow: none;
    }
    30% {
      transform: translateY(-4px) rotate(-4deg) scale(1.08);
      color: var(--accent);
      text-shadow: 0 0 12px color-mix(in srgb, var(--accent) 60%, transparent);
    }
    60% {
      transform: translateY(1.5px) rotate(3deg) scale(0.97);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .halo,
    .ring,
    .word span {
      animation: none !important;
    }
  }
</style>
