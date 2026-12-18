<script lang="ts">
  import * as api from "$lib/api/restore";
  import * as logic from "$lib/logic/restore";
  import { configStore } from "$lib/stores/config.svelte";
  import type { OpenSession, RestoreResult } from "$lib/types";
  import RestoreChooser from "./RestoreChooser.svelte";

  let items = $state<OpenSession[]>([]);
  let skipped = $state<RestoreResult[]>([]);
  let error = $state<string | null>(null);
  let choosing = $state(false);
  let selected = $state<Set<string>>(new Set());
  let busy = $state(false);
  let loaded = false;

  let enabled = $derived(configStore.config?.ui.restoreSessions ?? false);
  let groups = $derived(logic.groupByProject(items, configStore.projects));

  $effect(() => {
    if (!enabled || loaded) return;
    loaded = true;
    api
      .restorePending()
      .then((list) => {
        items = list;
        selected = new Set(list.map((s) => s.sessionId));
      })
      .catch(() => {});
  });

  function toggle(id: string) {
    const next = new Set(selected);
    if (!next.delete(id)) next.add(id);
    selected = next;
  }

  async function runRestore(chosen: OpenSession[]) {
    busy = true;
    error = null;
    try {
      const results = await api.restoreSessions(chosen);
      items = [];
      choosing = false;
      skipped = logic.skippedResults(results);
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      busy = false;
    }
  }

  async function dismiss() {
    busy = true;
    try {
      await api.restoreDismiss();
      items = [];
      choosing = false;
    } finally {
      busy = false;
    }
  }
</script>

{#if enabled && items.length > 0}
  <div class="banner" role="region" aria-label="Restore previous sessions">
    <div class="bar">
      <span>{logic.restoreHeadline(items)}</span>
      <div class="actions">
        <button
          type="button"
          class="primary"
          disabled={busy}
          onclick={() => runRestore(items)}
        >
          Restore all
        </button>
        <button
          type="button"
          disabled={busy}
          onclick={() => (choosing = !choosing)}
        >
          Choose…
        </button>
        <button type="button" disabled={busy} onclick={dismiss}>Dismiss</button>
      </div>
    </div>
    {#if choosing}
      <RestoreChooser
        {groups}
        {selected}
        {busy}
        onToggle={toggle}
        onRestore={() => runRestore(logic.selectedSessions(items, selected))}
        onCancel={() => (choosing = false)}
      />
    {/if}
  </div>
{/if}

{#if skipped.length > 0}
  <div class="banner warning" role="status">
    <div class="bar">
      <div>
        <strong>Some sessions could not be restored:</strong>
        <ul>
          {#each skipped as s, i (`${s.title}-${i}`)}
            <li>{s.title} — {s.message}</li>
          {/each}
        </ul>
      </div>
      <button type="button" onclick={() => (skipped = [])}>Dismiss</button>
    </div>
  </div>
{/if}

{#if error}
  <div class="banner error" role="alert">
    <div class="bar">
      <span>Could not restore sessions: {error}</span>
      <button type="button" onclick={() => (error = null)}>Dismiss</button>
    </div>
  </div>
{/if}

<style>
  .banner {
    padding: 8px 16px;
    background: var(--bg-elevated);
    border-bottom: 1px solid var(--border);
  }
  .bar {
    display: flex;
    gap: 12px;
    align-items: center;
    justify-content: space-between;
  }
  .actions {
    display: flex;
    gap: 8px;
    flex-shrink: 0;
  }
  .warning {
    background: var(--warning-bg);
    color: var(--warning-text);
  }
  .banner ul {
    margin: 4px 0 0;
    padding-left: 18px;
  }
</style>
