<!-- Small text-input dialog (used for naming playlists). -->
<script lang="ts" module>
  let req = $state<{ title: string; value: string; ok: string; resolve: (v: string | null) => void } | null>(null);
  export function ask(title: string, value = "", ok = "OK"): Promise<string | null> {
    return new Promise((resolve) => (req = { title, value, ok, resolve }));
  }
</script>

<script lang="ts">
  let input = $state<HTMLInputElement>();
  function done(v: string | null) {
    req?.resolve(v?.trim() ? v.trim() : null);
    req = null;
  }
  $effect(() => {
    if (req && input) {
      input.focus();
      input.select();
    }
  });
</script>

{#if req}
  <div class="backdrop" role="presentation" onclick={() => done(null)}>
    <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
    <form
      class="dialog"
      aria-label={req.title}
      onclick={(e) => e.stopPropagation()}
      onkeydown={(e) => e.key === "Escape" && done(null)}
      onsubmit={(e) => (e.preventDefault(), done(req?.value ?? null))}
    >
      <h3>{req.title}</h3>
      <input bind:this={input} bind:value={req.value} />
      <div class="buttons">
        <button type="button" class="ghost" onclick={() => done(null)}>Cancel</button>
        <button type="submit" class="primary">{req.ok}</button>
      </div>
    </form>
  </div>
{/if}

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    z-index: 200;
    background: rgb(0 0 0 / 0.45);
    display: grid;
    place-items: center;
  }
  .dialog {
    width: 360px;
    background: var(--bg-2);
    border: 1px solid var(--line);
    border-radius: 14px;
    padding: 18px;
    box-shadow: 0 30px 80px rgb(0 0 0 / 0.6);
  }
  h3 {
    margin: 0 0 12px;
    font-size: 15px;
  }
  input {
    width: 100%;
  }
  .buttons {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    margin-top: 14px;
  }
</style>
