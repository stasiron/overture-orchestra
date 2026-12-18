<script lang="ts">
  import { filterGlossary, parseGlossary } from "$lib/logic/glossary";
  import { configStore } from "$lib/stores/config.svelte";
  import { glossaryDialog as dlg } from "./glossary-dialog.svelte";

  let query = $state("");
  let entries = $derived(
    parseGlossary(configStore.config?.orchestrator.instructionsTemplate ?? ""),
  );
  let shown = $derived(filterGlossary(entries, query));

  function close() {
    query = "";
    dlg.close();
  }
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && dlg.isOpen && close()} />

{#if dlg.isOpen}
  <div
    class="overlay"
    role="presentation"
    onclick={(e) => e.target === e.currentTarget && close()}
  >
    <div class="dialog" role="dialog" aria-modal="true" aria-label="Glossary">
      <header>
        <h2>Glossary</h2>
        <button type="button" onclick={close}>Close</button>
      </header>
      <!-- svelte-ignore a11y_autofocus -->
      <input
        type="search"
        bind:value={query}
        autofocus
        placeholder="Search terms..."
        aria-label="Search glossary"
      />
      {#if entries.length === 0}
        <p class="empty">
          No glossary entries found in the orchestrator instructions (Settings →
          Orchestrator).
        </p>
      {:else if shown.length === 0}
        <p class="empty">No matching terms.</p>
      {:else}
        <dl class="list">
          {#each shown as entry, i (`${entry.term}-${i}`)}
            <div class="item">
              <dt>{entry.term}</dt>
              <dd>{entry.description}</dd>
            </div>
          {/each}
        </dl>
      {/if}
    </div>
  </div>
{/if}

<style>
  .overlay {
    position: fixed;
    inset: 0;
    z-index: 50;
    display: grid;
    place-items: start center;
    padding-top: 10vh;
    background: var(--overlay);
    backdrop-filter: blur(3px);
  }
  .dialog {
    width: min(600px, 92vw);
    max-height: 76vh;
    padding: 18px 20px;
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    background: var(--bg-sidebar);
    box-shadow: var(--shadow);
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 8px;
  }
  h2 {
    margin: 0;
    font-size: 18px;
  }
  input {
    width: 100%;
    padding: 6px 10px;
  }
  .list {
    margin: 0;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding-right: 4px;
  }
  .item {
    padding: 8px 10px;
    border-radius: var(--radius);
    background: var(--bg-elevated);
    border: 1px solid var(--border);
  }
  dt {
    font-weight: 600;
    color: var(--text);
  }
  dd {
    margin: 2px 0 0;
    color: var(--text-muted);
    font-size: 13px;
  }
  .empty {
    margin: 8px 0;
    color: var(--text-muted);
  }
</style>
