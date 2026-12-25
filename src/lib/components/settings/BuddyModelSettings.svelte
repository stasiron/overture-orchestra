<script lang="ts">
  import { onMount } from "svelte";
  import {
    automaticLabel,
    buddyGpuAdvice,
    buddySetupNotice,
    localOnlyModels,
    selectedModelMissing,
  } from "$lib/logic/buddyModel";
  import { configStore } from "$lib/stores/config.svelte";
  import { learningStore } from "$lib/stores/learning.svelte";
  import { localStore } from "$lib/stores/local.svelte";
  import type { LearningConfig } from "$lib/types-learning";

  let { cfg }: { cfg: LearningConfig } = $props();
  const STYLES: { id: LearningConfig["style"]; label: string }[] = [
    { id: "simple", label: "Simple" },
    { id: "normal", label: "Normal" },
  ];

  onMount(() => {
    localStore.refresh();
  });

  let localCfg = $derived(configStore.config?.localModel ?? null);
  let downloaded = $derived(localStore.models?.downloaded ?? []);
  let localModels = $derived(localOnlyModels(downloaded));
  let missing = $derived(selectedModelMissing(cfg.model, localModels));
  let advice = $derived(
    localStore.hardware && localStore.models
      ? buddyGpuAdvice(
          localStore.hardware.gpus,
          localStore.models.catalog,
          downloaded,
        )
      : null,
  );
  let notice = $derived(
    localCfg ? buddySetupNotice(localStore.models, cfg.model, localCfg) : null,
  );
</script>

<fieldset>
  <legend>Bit's brain</legend>
  <div class="row">
    <label for="buddy-model">Model</label>
    <select
      id="buddy-model"
      value={cfg.model}
      onchange={(e) =>
        learningStore.saveConfig({ model: e.currentTarget.value })}
    >
      <option value="">{automaticLabel(localCfg?.summaryModel ?? "")}</option>
      {#each localModels as model (model)}
        <option value={model}>{model}</option>
      {/each}
      {#if missing}
        <option value={cfg.model}>{cfg.model} (not downloaded)</option>
      {/if}
    </select>
  </div>
  {#if localStore.loading && !localStore.models}
    <p class="hint">Checking hardware and Ollama…</p>
  {:else if advice}
    <p class={advice.status === "ready" ? "hint" : "warning"}>
      {advice.message}
    </p>
  {/if}
  {#if notice}
    <div class="warning row">
      <span>{notice.text}</span>
      <button type="button" onclick={() => configStore.openSettings("local")}>
        Open Local model settings
      </button>
      {#if notice.kind === "cloud" && cfg.model.trim()}
        <button
          type="button"
          onclick={() => learningStore.saveConfig({ model: "" })}
        >
          Use Automatic
        </button>
      {/if}
    </div>
  {/if}
  <div class="row">
    <span>Writing style</span>
    <div class="segmented" role="group" aria-label="Writing style">
      {#each STYLES as s (s.id)}
        <button
          type="button"
          class:on={cfg.style === s.id}
          aria-pressed={cfg.style === s.id}
          onclick={() => learningStore.saveConfig({ style: s.id })}
        >
          {s.label}
        </button>
      {/each}
    </div>
  </div>
  <label class="inline">
    <input
      type="checkbox"
      checked={cfg.selfTalk}
      onchange={(e) =>
        learningStore.saveConfig({ selfTalk: e.currentTarget.checked })}
    />
    Bit speaks on his own
  </label>
  <p class="hint">
    Reads terminal output and code changes to comment on them, using only a
    model on this computer.
  </p>
  {#if localStore.error}<p class="error">{localStore.error}</p>{/if}
</fieldset>

<style>
  fieldset {
    display: flex;
    flex-direction: column;
    gap: 10px;
    border: 1px solid var(--border);
    border-radius: var(--radius);
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px;
  }
  label.inline {
    display: inline-flex;
    align-items: center;
    gap: 8px;
  }
  .hint {
    margin: 0;
    color: var(--text-muted);
    font-size: 12px;
  }
  .warning {
    margin: 0;
    padding: 8px 10px;
    border-radius: var(--radius);
    background: var(--warning-bg);
    color: var(--warning-text);
    font-size: 12px;
  }
</style>
