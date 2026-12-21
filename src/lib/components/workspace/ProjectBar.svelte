<script lang="ts">
  import Icon from "$lib/components/ui/Icon.svelte";
  import { orchestratorDialog } from "$lib/components/board/orchestrator-dialog.svelte";
  import { openChecksCount } from "$lib/logic/checks";
  import { checksStore as cs } from "$lib/stores/checks.svelte";
  import { launcherStore } from "$lib/stores/launcher.svelte";
  import { plansStore as ps } from "$lib/stores/plans.svelte";
  import { sessionsStore as ss } from "$lib/stores/sessions.svelte";
  import type { Project } from "$lib/types";

  let { project }: { project: Project } = $props();

  let here = $derived(ss.list.filter((s) => s.projectId === project.id).length);
  let openChecks = $derived(openChecksCount(ps.plans, cs.marks));
</script>

<header class="bar">
  <span class="dot" aria-hidden="true"></span>
  <div class="name">
    <h1>{project.name}</h1>
    <span class="path" title={project.path}>{project.path}</span>
  </div>
  <div class="segmented" role="group" aria-label="View">
    <button class:on={ps.view === "board"} onclick={() => (ps.view = "board")}>
      Board
    </button>
    <button
      class:on={ps.view === "terminals"}
      onclick={() => (ps.view = "terminals")}
    >
      Terminals <span class="count">{here}</span>
    </button>
    <button class:on={ps.view === "git"} onclick={() => (ps.view = "git")}>
      Git
    </button>
    <button
      class:on={ps.view === "checks"}
      onclick={() => (ps.view = "checks")}
    >
      Checks{#if openChecks > 0}
        <span class="count">{openChecks}</span>{/if}
    </button>
    <button
      class:on={ps.view === "deploy"}
      onclick={() => (ps.view = "deploy")}
    >
      Deployments
    </button>
    <button
      class:on={ps.view === "history"}
      onclick={() => (ps.view = "history")}
    >
      History
    </button>
  </div>
  {#if ps.view === "terminals"}
    <div class="segmented" role="group" aria-label="Show terminals of">
      <button
        class:on={ss.scope === "project"}
        onclick={() => (ss.scope = "project")}
      >
        This project <span class="count">{here}</span>
      </button>
      <button class:on={ss.scope === "all"} onclick={() => (ss.scope = "all")}>
        All projects <span class="count">{ss.list.length}</span>
      </button>
    </div>
  {/if}
  <button
    title="Start the orchestrator agent for this project"
    onclick={() => orchestratorDialog.open()}
  >
    Orchestrator
  </button>
  <button
    class="primary new"
    title="New terminal (Ctrl+Shift+T)"
    onclick={() => launcherStore.open({ projectId: project.id })}
  >
    <Icon name="plus" /> New terminal <kbd>Ctrl+Shift+T</kbd>
  </button>
</header>

<style>
  .bar {
    height: var(--bar-height);
    flex: none;
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 0 14px;
    border-bottom: 1px solid var(--border);
    background: var(--bg-sidebar);
  }
  .dot {
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: var(--project-color);
    flex: none;
  }
  .name {
    display: flex;
    align-items: baseline;
    gap: 10px;
    min-width: 0;
    flex: 1;
  }
  h1 {
    margin: 0;
    font-size: 16px;
    white-space: nowrap;
  }
  .path {
    color: var(--text-muted);
    font-size: 12px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .count {
    margin-left: 4px;
    color: var(--text-muted);
    font-size: 12px;
  }
  .new {
    display: inline-flex;
    align-items: center;
    gap: 8px;
  }
</style>
