<!-- Track actions menu: play, queue, add to playlist. One shared instance. -->
<script lang="ts" module>
  export type MenuItem = { label: string; action?: () => void; submenu?: MenuItem[]; danger?: boolean };
  let menuState = $state<{ x: number; y: number; items: MenuItem[] } | null>(null);
  export function openMenu(e: MouseEvent, items: MenuItem[]) {
    e.preventDefault();
    e.stopPropagation();
    menuState = { x: Math.min(e.clientX, innerWidth - 240), y: Math.min(e.clientY, innerHeight - items.length * 34 - 20), items };
  }
  export function closeMenu() {
    menuState = null;
  }
</script>

<script lang="ts">
  let open = $state<number | null>(null);
  function run(item: MenuItem) {
    if (item.action) {
      item.action();
      closeMenu();
    }
  }
</script>

<svelte:window onclick={closeMenu} onkeydown={(e) => e.key === "Escape" && closeMenu()} onblur={closeMenu} />

{#if menuState}
  <div class="menu" role="menu" tabindex="-1" style:left="{menuState.x}px" style:top="{menuState.y}px">
    {#each menuState.items as item, i (item.label + i)}
      <div class="item-wrap" role="none" onmouseenter={() => (open = item.submenu ? i : null)}>
        <button class="item" class:danger={item.danger} role="menuitem" onclick={(e) => (e.stopPropagation(), run(item))}>
          {item.label}
          {#if item.submenu}<span class="arrow">›</span>{/if}
        </button>
        {#if item.submenu && open === i}
          <div class="menu sub" role="menu">
            {#each item.submenu as s, j (s.label + j)}
              <button class="item" role="menuitem" onclick={(e) => (e.stopPropagation(), run(s))}>{s.label}</button>
            {/each}
          </div>
        {/if}
      </div>
    {/each}
  </div>
{/if}

<style>
  .menu {
    position: fixed;
    z-index: 100;
    min-width: 200px;
    max-height: 70vh;
    overflow-y: auto;
    background: var(--bg-2);
    border: 1px solid var(--line);
    border-radius: 10px;
    padding: 4px;
    box-shadow: 0 16px 48px rgb(0 0 0 / 0.5);
  }
  .sub {
    position: absolute;
    left: 100%;
    top: -4px;
  }
  .item-wrap {
    position: relative;
  }
  .item {
    display: flex;
    justify-content: space-between;
    width: 100%;
    text-align: left;
    padding: 7px 10px;
    border-radius: 6px;
  }
  .item:hover {
    background: var(--panel);
  }
  .danger {
    color: var(--danger);
  }
  .arrow {
    color: var(--muted);
  }
</style>
