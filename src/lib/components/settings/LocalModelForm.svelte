<script lang="ts">
  import { isDownloaded } from "$lib/logic/localModels";
  import { configStore } from "$lib/stores/config.svelte";
  import { localStore } from "$lib/stores/local.svelte";

  let { downloaded }: { downloaded: string[] } = $props();

  const init = () => configStore.config?.localModel;
  let enabled = $state(init()?.enabled ?? false);
  let summaryModel = $state(init()?.summaryModel ?? "");
  let codeModel = $state(init()?.codeModel ?? "");
  let language = $state(init()?.language ?? "Polish");
  let saved = $state(false);
  let error = $state<string | null>(null);

  let missingSummary = $derived(enabled && !summaryModel.trim());

  async function save() {
    const cur = configStore.config?.localModel;
    if (!cur) return;
    error = null;
    saved = false;
    try {
      await localStore.saveConfig({
        ...cur,
        enabled,
        summaryModel: summaryModel.trim(),
        codeModel: codeModel.trim(),
        language: language.trim() || "Polish",
      });
      saved = true;
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    }
  }
</script>

<div class="controls">
  <label class="inline">
    <input
      type="checkbox"
      bind:checked={enabled}
      onchange={() => (saved = false)}
    />
    Branch summaries
  </label>
  <label>
    <span>Summary model</span>
    <select bind:value={summaryModel} onchange={() => (saved = false)}>
      <option value="">None</option>
      {#each downloaded as m (m)}<option value={m}>{m}</option>{/each}
      {#if summaryModel && !isDownloaded(summaryModel, downloaded)}
        <option value={summaryModel}>{summaryModel} (not downloaded)</option>
      {/if}
    </select>
  </label>
  <label>
    <span>Coding agent model</span>
    <select bind:value={codeModel} onchange={() => (saved = false)}>
      <option value="">None</option>
      {#each downloaded as m (m)}<option value={m}>{m}</option>{/each}
      {#if codeModel && !isDownloaded(codeModel, downloaded)}
        <option value={codeModel}>{codeModel} (not downloaded)</option>
      {/if}
    </select>
  </label>
  <label>
    <span>Summary language</span>
    <input type="text" bind:value={language} oninput={() => (saved = false)} />
  </label>
</div>

{#if missingSummary}
  <p class="warning">Pick a summary model to generate branch summaries.</p>
{/if}
<div class="actions">
  <button onclick={save}>Save local model</button>
  {#if saved}<span class="hint">Saved</span>{/if}
</div>
{#if error}<p class="error">{error}</p>{/if}

<style>
  .controls {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(180px, 1fr));
    gap: 10px;
    align-items: end;
  }
  label {
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: 12px;
    color: var(--text-muted);
  }
  label.inline {
    flex-direction: row;
    align-items: center;
    gap: 8px;
    color: var(--text);
    font-size: 14px;
    padding-bottom: 4px;
  }
  .actions {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .hint {
    color: var(--text-muted);
    font-size: 12px;
  }
  .warning {
    margin: 0;
    padding: 6px 10px;
    border-radius: var(--radius);
    background: var(--warning-bg);
    color: var(--warning-text);
    font-size: 12px;
  }
</style>
