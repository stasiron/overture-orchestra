<script lang="ts">
  import {
    downloadPackCommand,
    isPackOutdated,
  } from "$lib/logic/learningDownload";
  import { configStore } from "$lib/stores/config.svelte";
  import { learningStore } from "$lib/stores/learning.svelte";
  import { localStore } from "$lib/stores/local.svelte";
  import BuddyModelSettings from "./BuddyModelSettings.svelte";
  import LearningControls from "./LearningControls.svelte";

  let actionError = $state<string | null>(null);
  let status = $derived(learningStore.status);
  let pack = $derived(learningStore.pack);
  let cfg = $derived(configStore.config?.learning ?? null);
  let outdated = $derived(
    pack !== null &&
      status !== null &&
      isPackOutdated(pack.version, status.appVersion),
  );

  async function download() {
    actionError = null;
    if (!status) return;
    try {
      const cmd = downloadPackCommand(status.path, status.url);
      const ok = await localStore.runInTerminal(cmd);
      if (!ok) actionError = localStore.error;
    } catch (e) {
      actionError = e instanceof Error ? e.message : String(e);
    }
  }
</script>

<section class="learning">
  <p class="hint">
    Educational mode adds a companion robot that explains Git, agents, and
    prompts in plain Polish, without using an AI model.
  </p>
  {#if learningStore.error}<p class="error">{learningStore.error}</p>{/if}
  {#if !pack}
    <div class="actions">
      <button class="primary" disabled={!status} onclick={download}>
        {learningStore.error ? "Download again" : "Download"}
      </button>
      <button onclick={() => learningStore.refresh()}>Check again</button>
    </div>
  {:else if cfg}
    <p class="hint">
      Installed pack: {pack.buddy.name} v{pack.version} ({pack.concepts.length}
      concepts).
    </p>
    {#if status?.error}
      <div class="actions">
        <button class="primary" onclick={download}>Download again</button>
        <button onclick={() => learningStore.refresh()}>Check again</button>
      </div>
    {:else if outdated && status}
      <div class="warning row">
        <span>
          Pack v{pack.version} differs from app v{status.appVersion}. It still
          works, or you can update it.
        </span>
        <button onclick={download}>Update</button>
        <button onclick={() => learningStore.refresh()}>Check again</button>
      </div>
    {/if}
    <LearningControls {cfg} />
    <BuddyModelSettings {cfg} />
  {/if}
  {#if actionError}<p class="error">{actionError}</p>{/if}
</section>

<style>
  .learning {
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  .actions,
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px;
  }
  .hint {
    margin: 0;
    color: var(--text-muted);
    font-size: 12px;
  }
  .warning {
    padding: 8px 10px;
    border-radius: var(--radius);
    background: var(--warning-bg);
    color: var(--warning-text);
    font-size: 12px;
  }
</style>
