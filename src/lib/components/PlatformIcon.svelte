<!-- Platform badges for the start page and sidebar. -->
<script lang="ts">
  import type { PlatformId } from "../platforms";
  let { id, size = 30 }: { id: PlatformId; size?: number } = $props();
</script>

<svg viewBox="0 0 28 28" width={size} height={size} fill="none" aria-hidden="true">
  {#if id === "youtube"}
    <circle cx="14" cy="14" r="13" fill="#ff0033" />
    <circle cx="14" cy="14" r="8.5" stroke="#fff" stroke-width="1.4" stroke-opacity="0.9" />
    <polygon points="11.6,9.8 18.8,14 11.6,18.2" fill="#fff" />
  {:else if id === "spotify"}
    <circle cx="14" cy="14" r="13" fill="#1db954" />
    <g stroke="#0b0b0f" stroke-linecap="round" fill="none">
      <path d="M8 10.6c4.2-1.3 8.8-.9 12.3 1.1" stroke-width="2" />
      <path d="M8.8 14.2c3.4-1 7.1-.7 10 .9" stroke-width="1.7" />
      <path d="M9.5 17.5c2.7-.7 5.4-.5 7.6.7" stroke-width="1.4" />
    </g>
  {:else if id === "apple"}
    <rect x="1" y="1" width="26" height="26" rx="7" fill="#fa233b" />
    <path d="M17.5 7.2v10.1a2.3 2.3 0 1 1-1.4-2.1V10l-5.2 1.2v7.4a2.3 2.3 0 1 1-1.4-2.1V9.6z" fill="#fff" />
  {:else if id === "soundcloud"}
    <rect x="1" y="1" width="26" height="26" rx="7" fill="#ff5500" />
    <path d="M6 17.5v-3M8.2 17.5v-4.6M10.4 17.5v-5.6M12.6 17.5v-6.4" stroke="#fff" stroke-width="1.5" stroke-linecap="round" />
    <path d="M14.6 17.5V10a4.6 4.6 0 0 1 8.6 2.1 2.7 2.7 0 0 1-.6 5.4z" fill="#fff" />
  {:else if id === "server"}
    <rect x="1" y="1" width="26" height="26" rx="7" fill="#8b5cf6" />
    <g stroke="#fff" stroke-width="1.6" fill="none">
      <rect x="7" y="7.5" width="14" height="5" rx="1.5" />
      <rect x="7" y="15.5" width="14" height="5" rx="1.5" />
    </g>
    <circle cx="10" cy="10" r="0.9" fill="#fff" />
    <circle cx="10" cy="18" r="0.9" fill="#fff" />
  {:else}
    <rect x="1" y="1" width="26" height="26" rx="7" fill="var(--accent)" />
    <g fill="none" stroke="var(--on-accent, #fff)" stroke-width="1.6">
      <circle cx="14" cy="14" r="6.5" />
      <circle cx="14" cy="14" r="1.8" fill="var(--on-accent, #fff)" />
    </g>
  {/if}
</svg>
