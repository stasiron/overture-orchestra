<script lang="ts">
  import type { ResolvedCheck } from "$lib/logic/checks";

  let {
    item,
    onSave,
  }: {
    item: ResolvedCheck;
    onSave: (done: boolean, note: string) => void;
  } = $props();

  let note = $state("");

  $effect(() => {
    note = item.note;
  });

  function toggle(e: Event) {
    const checked = (e.currentTarget as HTMLInputElement).checked;
    onSave(checked, note);
  }

  function commitNote() {
    if (note !== item.note) onSave(item.done, note);
  }

  function onKeydown(e: KeyboardEvent) {
    if (e.key === "Enter") (e.currentTarget as HTMLInputElement).blur();
  }
</script>

<li class="item" class:done={item.done}>
  <label class="row">
    <input type="checkbox" checked={item.done} onchange={toggle} />
    <span class="body">
      <span class="text">
        {item.check.text}
        {#if item.changed}<span class="changed">changed</span>{/if}
      </span>
      {#if item.check.expect}
        <span class="expect">Expected: {item.check.expect}</span>
      {/if}
    </span>
  </label>
  <input
    type="text"
    class="note"
    class:filled={note.length > 0}
    placeholder="What went wrong?"
    aria-label={`Note for ${item.check.text}`}
    bind:value={note}
    onblur={commitNote}
    onkeydown={onKeydown}
  />
</li>

<style>
  .item {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 8px 10px;
    border-radius: var(--radius);
    background: var(--bg-elevated);
    border: 1px solid var(--border);
  }
  .item.done {
    opacity: 0.72;
  }
  .row {
    display: flex;
    align-items: flex-start;
    gap: 10px;
    cursor: pointer;
  }
  input[type="checkbox"] {
    margin-top: 3px;
    accent-color: var(--state-done);
    cursor: pointer;
    flex: none;
  }
  .body {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }
  .text {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 6px;
  }
  .item.done .text {
    text-decoration: line-through;
    color: var(--text-muted);
  }
  .changed {
    font-size: 11px;
    font-weight: 600;
    padding: 1px 6px;
    border-radius: var(--radius);
    background: var(--warning-bg);
    color: var(--warning-text);
    text-decoration: none;
  }
  .expect {
    font-size: 12px;
    color: var(--text-muted);
  }
  .note {
    margin-left: 24px;
    font-size: 12px;
    padding: 4px 8px;
    background: var(--input-bg);
    border-color: transparent;
    color: var(--text-muted);
  }
  .note.filled,
  .note:focus {
    color: var(--text);
    border-color: var(--border);
  }
</style>
