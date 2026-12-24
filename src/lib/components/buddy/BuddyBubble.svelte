<script lang="ts">
  import type { Bubble } from "$lib/logic/learnEngine";

  let {
    bubble,
    labels,
    onopen,
    onclose,
    onknown,
  }: {
    bubble: Bubble;
    labels: Record<string, string>;
    onopen: () => void;
    onclose: () => void;
    onknown: () => void;
  } = $props();

  let more = $state(false);
  let concept = $derived(bubble.concept);
  // A concept already known: only what happened.
  let teaches = $derived(bubble.level !== "text");

  // Escape in a terminal belongs to the agent: only from inside the bubble.
  function onkeydown(e: KeyboardEvent) {
    if (e.key !== "Escape") return;
    e.stopPropagation();
    onclose();
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions (keys come from its buttons) -->
<div
  class="bubble"
  class:open={bubble.open}
  class:important={bubble.important}
  role="status"
  {onkeydown}
>
  <!-- Stays when opened, so a keyboard user keeps the focus. -->
  <button class="title" aria-expanded={bubble.open} onclick={onopen}>
    <strong>{concept.title}</strong>
    {#if !bubble.open}<span>{labels.knock}</span>{/if}
  </button>
  {#if bubble.open}
    <p>{bubble.text}</p>
    {#if teaches}
      <p>{concept.short}</p>
      {#if bubble.level === "full"}<p>{concept.full}</p>{/if}
      {#if more}
        <h3>{labels.why}</h3>
        <p>{concept.why}</p>
        {#if concept.example}
          <h3>{labels.example}</h3>
          <p>{concept.example}</p>
        {/if}
      {/if}
    {/if}
    <div class="actions">
      {#if teaches}
        <button aria-expanded={more} onclick={() => (more = !more)}>
          {labels.more}
        </button>
        <button onclick={onknown}>{labels.known}</button>
      {/if}
      <button onclick={onclose}>{labels.close}</button>
    </div>
  {/if}
</div>

<style>
  .bubble {
    pointer-events: auto;
    border: 1px solid var(--accent);
    border-radius: var(--radius-lg);
    background: var(--bg-elevated);
    box-shadow: var(--shadow);
  }
  .bubble.important {
    border-color: var(--status-waiting);
  }
  .bubble.open {
    width: 320px;
    max-height: 45vh;
    overflow-y: auto;
    padding: 4px 4px 10px;
  }
  .title {
    display: flex;
    gap: 8px;
    border: none;
    background: transparent;
    text-align: left;
  }
  .title span {
    color: var(--text-muted);
  }
  p,
  h3,
  .actions {
    margin: 6px 8px 0;
  }
  h3 {
    font-size: 12px;
    color: var(--text-muted);
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-top: 10px;
  }
</style>
