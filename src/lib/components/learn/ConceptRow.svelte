<script lang="ts">
  import type { ConceptItem } from "$lib/logic/learnView";

  let {
    item,
    onToggleKnown,
  }: {
    item: ConceptItem;
    onToggleKnown: (conceptId: string, known: boolean) => void;
  } = $props();

  let expanded = $state(false);
  let panelId = $derived(`concept-${item.concept.id}`);
  let stateLabel = $derived(
    item.state === "known" ? "Known" : item.state === "seen" ? "Seen" : "New",
  );
  let isKnown = $derived(item.state === "known");
</script>

<div class="row">
  <button
    type="button"
    class="head"
    aria-expanded={expanded}
    aria-controls={panelId}
    onclick={() => (expanded = !expanded)}
  >
    <span class="chevron" aria-hidden="true">{expanded ? "▾" : "▸"}</span>
    <span class="summary">
      <span class="title">{item.concept.title}</span>
      <span class="short">{item.concept.short}</span>
    </span>
    <span class="badge {item.state}">{stateLabel}</span>
  </button>
  {#if expanded}
    <div id={panelId} class="body">
      <p>{item.concept.full}</p>
      {#if item.concept.why}
        <p><span class="label">Why:</span> {item.concept.why}</p>
      {/if}
      {#if item.concept.example}
        <p><span class="label">Example:</span> {item.concept.example}</p>
      {/if}
      <div class="actions">
        <button
          type="button"
          onclick={() => onToggleKnown(item.concept.id, !isKnown)}
        >
          {isKnown ? "Undo known" : "I know this"}
        </button>
      </div>
    </div>
  {/if}
</div>

<style>
  .row {
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--bg-elevated);
  }
  .head {
    width: 100%;
    border: none;
    background: transparent;
    display: flex;
    align-items: flex-start;
    gap: 10px;
    padding: 10px 12px;
    text-align: left;
  }
  .head:hover {
    background: var(--bg-hover);
  }
  .chevron {
    color: var(--text-muted);
    width: 12px;
    flex-shrink: 0;
  }
  .summary {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .title {
    font-weight: 600;
  }
  .short {
    color: var(--text-muted);
    font-size: 13px;
  }
  .badge {
    font-size: 11px;
    padding: 2px 8px;
    border-radius: 999px;
    border: 1px solid var(--border);
    color: var(--text-muted);
    flex-shrink: 0;
  }
  .badge.seen {
    color: var(--accent);
    border-color: var(--accent);
  }
  .badge.known {
    color: var(--status-running);
    border-color: var(--status-running);
  }
  .body {
    border-top: 1px solid var(--border);
    padding: 10px 12px 12px 34px;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .body p {
    margin: 0;
  }
  .label {
    color: var(--text-muted);
    font-weight: 600;
  }
  .actions {
    padding-top: 2px;
  }
</style>
