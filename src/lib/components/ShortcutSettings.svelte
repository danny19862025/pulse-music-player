<!-- Keyboard shortcuts: click one, press the new keys. Conflicts and protected keys are caught. -->
<script lang="ts">
  import { ACTIONS, DEFAULT_KEYS, comboOf, conflictOf, prefs, reservedReason, type Action } from "../prefs.svelte";
  import { capturingShortcut } from "../shortcuts.svelte";

  let editing = $state<Action | null>(null);
  let message = $state("");

  function start(a: Action) {
    editing = a;
    message = "Press the new key combination… (Esc to cancel, Backspace to clear)";
    capturingShortcut.active = true;
  }
  function stop() {
    editing = null;
    capturingShortcut.active = false;
  }
  function onKey(e: KeyboardEvent) {
    if (!editing) return;
    e.preventDefault();
    e.stopPropagation();
    if (e.key === "Escape") return ((message = ""), stop());
    if (e.key === "Backspace" && !e.ctrlKey && !e.altKey) {
      prefs.keys = { ...prefs.keys, [editing]: "" };
      prefs.save();
      message = `Cleared “${ACTIONS[editing]}”.`;
      return stop();
    }
    const combo = comboOf(e);
    if (!combo) return; // still holding modifiers
    const reserved = reservedReason(combo);
    if (reserved) return void (message = `${combo} can't be used: it's ${reserved}.`);
    const clash = conflictOf(prefs.keys, editing, combo);
    const next = { ...prefs.keys, [editing]: combo };
    if (clash) next[clash] = ""; // move the shortcut; the other action becomes unassigned
    prefs.keys = next;
    prefs.save();
    message = clash ? `${combo} moved from “${ACTIONS[clash]}” (now unassigned).` : `“${ACTIONS[editing]}” is now ${combo}.`;
    stop();
  }
</script>

<svelte:window onkeydowncapture={onKey} />

<section>
  <h2>Keyboard shortcuts</h2>
  <p class="hint">Click a shortcut and press the keys you want. They work anywhere in Resonance (letters and arrows don't act while you're typing in a box).</p>
  {#if message}<p class="msg">{message}</p>{/if}
  <div class="list">
    {#each Object.entries(ACTIONS) as [action, label] (action)}
      <div class="item">
        <span>{label}</span>
        <button class="key" class:editing={editing === action} onclick={() => (editing === action ? stop() : start(action as Action))}>
          {editing === action ? "Press keys…" : prefs.keys[action as Action] || "—"}
        </button>
      </div>
    {/each}
  </div>
  <button
    class="ghost"
    onclick={() => {
      prefs.keys = { ...DEFAULT_KEYS };
      prefs.save();
      message = "All shortcuts reset to their defaults.";
    }}>Reset all to defaults</button
  >
  <p class="hint">Media keys on your keyboard always control whichever source is playing.</p>
</section>

<style>
  section {
    padding: 14px 0;
  }
  h2 {
    font-size: 15px;
    margin: 0 0 8px;
  }
  .hint {
    color: var(--muted);
    font-size: 12.5px;
  }
  .msg {
    color: var(--accent);
    font-size: 13px;
  }
  .list {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(300px, 1fr));
    gap: 4px 24px;
    margin: 10px 0 14px;
  }
  .item {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 5px 0;
    border-bottom: 1px solid var(--line);
  }
  .key {
    min-width: 120px;
    padding: 3px 10px;
    border: 1px solid var(--line);
    border-bottom-width: 2px;
    border-radius: 6px;
    font-size: 12.5px;
    font-variant-numeric: tabular-nums;
  }
  .key:hover {
    border-color: var(--accent);
  }
  .key.editing {
    border-color: var(--accent);
    color: var(--accent);
  }
</style>
