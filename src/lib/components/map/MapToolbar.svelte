<script lang="ts">
  import { openLink } from "$lib/api/deploy";
  import Icon from "$lib/components/ui/Icon.svelte";
  import {
    commitsBehindLabel,
    formatAnalyzedAt,
    MAP_PROMPT,
  } from "$lib/logic/codemap";
  import { launcherStore } from "$lib/stores/launcher.svelte";
  import { plansStore } from "$lib/stores/plans.svelte";
  import type { Project } from "$lib/types";
  import type { MapStatus } from "$lib/types-codemap";

  let {
    project,
    status,
    url,
    sessionId,
  }: {
    project: Project;
    status: MapStatus;
    url: string | null;
    sessionId: string | null;
  } = $props();

  let analyzed = $derived(formatAnalyzedAt(status.analyzedAt));
  let behind = $derived(commitsBehindLabel(status.commitsBehind));
  let stale = $derived((status.commitsBehind ?? 0) > 0);

  function updateMap() {
    launcherStore.open({
      projectId: project.id,
      allowAgents: true,
      agentsOnly: true,
      prompt: MAP_PROMPT,
      onStarted: (external) => {
        if (!external) plansStore.view = "terminals";
      },
    });
  }
</script>

<div class="bar">
  <div class="meta">
    {#if analyzed}
      <span class="date">Analyzed {analyzed}</span>
    {/if}
    {#if behind}
      <span class="badge" class:stale>{behind}</span>
    {/if}
  </div>
  <div class="actions">
    <button onclick={updateMap}>Update map</button>
    {#if sessionId}
      <button onclick={() => plansStore.showTerminal(sessionId)}>
        Viewer terminal
      </button>
    {/if}
    <button
      class="inline"
      disabled={!url}
      title={url ? "Open the map in your browser" : "Open map first"}
      onclick={() => url && openLink(url)}
    >
      <Icon name="popout" size={14} /> Open in browser
    </button>
  </div>
</div>

<style>
  .bar {
    flex: none;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    padding: 8px 14px;
    border-bottom: 1px solid var(--border);
    background: var(--bg-sidebar);
  }
  .meta,
  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }
  .date {
    color: var(--text-muted);
    font-size: 12px;
  }
  .badge {
    font-size: 12px;
    padding: 2px 8px;
    border-radius: 999px;
    background: var(--bg-elevated);
    color: var(--text-muted);
  }
  .badge.stale {
    background: var(--warning-bg);
    color: var(--warning-text);
  }
  .inline {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }
  button:disabled {
    opacity: 0.45;
    cursor: default;
  }
</style>
