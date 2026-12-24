<script lang="ts">
  import { REVIEW_LEVELS } from "$lib/logic/waves";
  import { configStore as store } from "$lib/stores/config.svelte";
  import type { ReviewLevel } from "$lib/types-skills";

  let error = $state<string | null>(null);

  async function save(select: HTMLSelectElement) {
    const cfg = store.config;
    if (!cfg) return;
    error = null;
    const review = select.value as ReviewLevel;
    try {
      await store.save({
        ...cfg,
        orchestrator: { ...cfg.orchestrator, review },
      });
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
      select.value = cfg.orchestrator.review;
    }
  }
</script>

{#if store.config}
  <label>
    Review when closing a wave
    <select
      value={store.config.orchestrator.review}
      onchange={(e) => save(e.currentTarget)}
    >
      {#each REVIEW_LEVELS as l (l.id)}
        <option value={l.id}>{l.label}</option>
      {/each}
    </select>
    <span class="hint">
      Auto (the orchestrator picks the level from the size and risk of the
      changes), Off, Low, Medium, High. Saved as soon as you change it.
    </span>
  </label>
  {#if error}<p class="error">{error}</p>{/if}
{/if}

<style>
  label {
    display: flex;
    flex-direction: column;
    gap: 4px;
    margin-top: 14px;
  }
  .hint {
    color: var(--text-muted);
    font-size: 12px;
  }
</style>
