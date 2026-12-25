<script lang="ts">
  import type { Bubble } from "$lib/logic/learnEngine";

  let {
    bubble,
    folded,
    labels,
    onopen,
    onclose,
    onknown,
  }: {
    bubble: Bubble;
    /** Only a small icon, without text. */
    folded: boolean;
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
  class:folded
  class:open={bubble.open && !folded}
  class:important={bubble.important}
  role="status"
  {onkeydown}
>
  <!-- Stays when opened or folded, so a keyboard user keeps the focus. -->
  <button
    class="title"
    aria-expanded={bubble.open && !folded}
    aria-label={folded ? concept.title : undefined}
    title={folded ? concept.title : undefined}
    onclick={onopen}
  >
    {#if folded}
      <span aria-hidden="true">{bubble.important ? "!" : "…"}</span>
    {:else}
      <strong>{concept.title}</strong>
      {#if !bubble.open}<span>{labels.knock}</span>{/if}
    {/if}
  </button>
  {#if bubble.open && !folded}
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
    width: min(320px, var(--bubble-w, 320px));
    max-height: min(45vh, var(--bubble-h, 45vh));
    overflow-y: auto;
    padding: 4px 4px 10px;
  }
  .folded .title {
    min-width: 26px;
    justify-content: center;
    padding: 2px 6px;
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
