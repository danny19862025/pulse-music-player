<script lang="ts">
  import { artUrl, placeholder } from "../api";

  let { art, seed, size = "100%", radius = "var(--radius)" }: { art: string | null; seed: string; size?: string; radius?: string } =
    $props();
  let failed = $state(false);
  const url = $derived(failed ? null : artUrl(art));
</script>

<div class="cover" style:width={size} style:border-radius={radius} style:background={url ? undefined : placeholder(seed)}>
  {#if url}
    <img src={url} alt="" loading="lazy" decoding="async" onerror={() => (failed = true)} />
  {/if}
</div>

<style>
  .cover {
    aspect-ratio: 1;
    overflow: hidden;
    flex: none;
    box-shadow: 0 8px 24px rgb(0 0 0 / 0.35);
  }
  img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }
</style>
