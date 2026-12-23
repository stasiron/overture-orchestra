<script lang="ts">
  import { onMount } from "svelte";
  import {
    INSTALL_OLLAMA_COMMAND,
    bestVramGb,
    formatGb,
    pullModelCommand,
  } from "$lib/logic/localModels";
  import { configStore } from "$lib/stores/config.svelte";
  import { localStore } from "$lib/stores/local.svelte";
  import LocalModelForm from "./LocalModelForm.svelte";
  import LocalModelRoles from "./LocalModelRoles.svelte";
  import LocalModelTable from "./LocalModelTable.svelte";

  // Always re-read: Ollama may have started, or a model been downloaded, since the last visit.
  onMount(() => {
    localStore.refresh();
  });

  let vramGb = $derived(bestVramGb(localStore.hardware?.gpus ?? []));
  let downloaded = $derived(localStore.models?.downloaded ?? []);
  let ollamaVersion = $derived(localStore.models?.ollamaVersion ?? null);

  function download(name: string) {
    const cmd = configStore.config?.localModel.command ?? "ollama";
    localStore.runInTerminal(pullModelCommand(cmd, name));
  }
</script>

<fieldset>
  <legend>Local model</legend>

  <div class="status-row">
    {#if localStore.hardware}
      {#if localStore.hardware.gpus.length > 0}
        {#each localStore.hardware.gpus as gpu (gpu.name)}
          <span class="chip">
            {gpu.name}{#if gpu.vramMb}
              · {formatGb(gpu.vramMb)} VRAM{/if}
          </span>
        {/each}
      {:else}
        <span class="chip muted">No dedicated GPU detected</span>
      {/if}
      {#if localStore.hardware.ramMb > 0}
        <span class="chip muted">
          {formatGb(localStore.hardware.ramMb)} RAM
        </span>
      {/if}
    {:else if localStore.loading}
      <span class="muted">Checking hardware and Ollama…</span>
    {/if}
  </div>

  <div class="status-row">
    {#if localStore.models}
      {#if ollamaVersion}
        <span class="ok">Ollama · {ollamaVersion}</span>
        {#if downloaded.length === 0 && !localStore.loading}
          <span class="muted">
            No models found. Start Ollama if it is not running, then check
            again.
          </span>
        {/if}
      {:else}
        <span class="muted">Ollama not installed</span>
        <button
          class="primary"
          onclick={() => localStore.runInTerminal(INSTALL_OLLAMA_COMMAND)}
        >
          Install Ollama
        </button>
      {/if}
      <button
        disabled={localStore.loading}
        onclick={() => localStore.refresh()}
      >
        Check again
      </button>
    {/if}
  </div>

  {#if localStore.models}
    <LocalModelTable
      catalog={localStore.models.catalog}
      {downloaded}
      {vramGb}
      ollamaInstalled={ollamaVersion !== null}
      onDownload={download}
    />
    <LocalModelRoles models={localStore.models.models} {vramGb} />
  {/if}

  <LocalModelForm {downloaded} />

  {#if localStore.error}
    <p class="error">{localStore.error}</p>
  {/if}
</fieldset>

<style>
  fieldset {
    border: 1px solid var(--border);
    border-radius: var(--radius);
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .status-row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }
  .chip {
    font-size: 12px;
    padding: 2px 8px;
    border-radius: var(--radius);
    background: var(--bg-elevated);
  }
  .ok {
    font-size: 13px;
    color: var(--meter-ok);
  }
  .muted {
    margin: 0;
    color: var(--text-muted);
    font-size: 12px;
  }
</style>
