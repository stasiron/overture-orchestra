<script lang="ts">
  import {
    conceptTitleMap,
    countConcepts,
    sortLog,
  } from "$lib/logic/learnView";
  import { configStore } from "$lib/stores/config.svelte";
  import { learningStore } from "$lib/stores/learning.svelte";
  import LearnLog from "./LearnLog.svelte";
  import LearnTopics from "./LearnTopics.svelte";

  type LearnTab = "topics" | "conversation";

  let tab = $state<LearnTab>("topics");
  let pack = $derived(learningStore.pack);
  let progress = $derived(learningStore.progress);
  let counts = $derived(
    pack
      ? countConcepts(pack.concepts, progress)
      : { total: 0, new: 0, seen: 0, known: 0 },
  );
  let titles = $derived(pack ? conceptTitleMap(pack.concepts) : {});
  let logEntries = $derived(sortLog(progress?.log ?? []));
</script>

<div class="learn-view">
  <header class="header">
    <h1>Learn</h1>
    {#if pack}
      <p class="muted">
        {pack.buddy.name} · {counts.known} known · {counts.seen} seen ·
        {counts.new} new ({counts.total} total)
      </p>
    {/if}
  </header>

  {#if !pack}
    <p class="muted">Educational mode pack is not installed.</p>
    <div>
      <button onclick={() => configStore.openSettings("learning")}>
        Open Educational mode settings
      </button>
    </div>
  {:else}
    <div class="tabs" role="tablist" aria-label="Learn sections">
      <button
        role="tab"
        aria-selected={tab === "topics"}
        class:active={tab === "topics"}
        onclick={() => (tab = "topics")}
      >
        Topics
      </button>
      <button
        role="tab"
        aria-selected={tab === "conversation"}
        class:active={tab === "conversation"}
        onclick={() => (tab = "conversation")}
      >
        Conversation ({logEntries.length})
      </button>
    </div>

    {#if learningStore.error}<p class="error">{learningStore.error}</p>{/if}

    {#if tab === "topics"}
      <LearnTopics
        concepts={pack.concepts}
        {progress}
        onToggleKnown={(id, known) => learningStore.setKnown(id, known)}
      />
    {:else}
      <LearnLog entries={logEntries} {titles} />
    {/if}
  {/if}
</div>

<style>
  .learn-view {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 20px 24px;
    max-width: 960px;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  .header h1 {
    margin: 0;
    font-size: 22px;
  }
  .muted {
    margin: 0;
    color: var(--text-muted);
    font-size: 12px;
  }
  .tabs {
    display: flex;
    gap: 4px;
    border-bottom: 1px solid var(--border);
  }
  .tabs button {
    border: none;
    border-radius: var(--radius) var(--radius) 0 0;
    background: transparent;
    color: var(--text-muted);
    padding: 6px 12px;
  }
  .tabs button.active {
    background: var(--bg-elevated);
    color: var(--text);
  }
</style>
