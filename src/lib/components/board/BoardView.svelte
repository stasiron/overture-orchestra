<script lang="ts">
  import { glossaryDialog } from "$lib/components/layout/glossary-dialog.svelte";
  import SummaryPanel from "$lib/components/summary/SummaryPanel.svelte";
  import { plansStore as ps } from "$lib/stores/plans.svelte";
  import { runsStore } from "$lib/stores/runs.svelte";
  import { sessionsStore as ss } from "$lib/stores/sessions.svelte";
  import { orchestratorDialog } from "./orchestrator-dialog.svelte";
  import PlanSelector from "./PlanSelector.svelte";
  import TaskBoard from "./TaskBoard.svelte";

  // A keyed list, not `{#if}`: the panels keep their plan object until they are removed,
  // so nothing in them reads a plan that became null while switching projects.
  let shown = $derived(ps.plan ? [ps.plan] : []);

  // Task sessions start and stop: keep the provider counters current.
  $effect(() => {
    void ss.list.map((s) => s.status).join();
    ps.refreshUsage();
    if (ps.projectId) runsStore.load(ps.projectId);
  });
</script>

<div class="view">
  <div class="main">
    {#if ps.error}
      <p class="error" role="alert">
        {ps.error}
        <button onclick={() => (ps.error = null)}>Dismiss</button>
      </p>
    {/if}
    {#if ps.plans.length === 0}
      <div class="empty">
        <h2>No plans yet</h2>
        <p>
          Start the orchestrator: it talks the task through with you and writes
          a plan (.tasks/&lt;name&gt;.plan.json in the project or a submodule).
          The board appears by itself.
        </p>
        <button class="primary" onclick={() => orchestratorDialog.open()}>
          Start orchestrator
        </button>
      </div>
    {:else}
      <div class="top-bar">
        <div class="selector"><PlanSelector /></div>
        <button
          class="help"
          type="button"
          title="Glossary (F1)"
          aria-label="Open glossary"
          onclick={() => glossaryDialog.open()}
        >
          ?
        </button>
      </div>
      {#each shown as plan (plan.id)}<TaskBoard {plan} />{/each}
    {/if}
  </div>
  {#each shown as plan (plan.id)}<SummaryPanel {plan} />{/each}
</div>

<style>
  .view {
    flex: 1;
    min-height: 0;
    display: flex;
  }
  .main {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 12px;
  }
  .top-bar {
    display: flex;
    align-items: flex-start;
    gap: 8px;
  }
  .selector {
    flex: 1;
    min-width: 0;
  }
  .help {
    flex: none;
    width: 30px;
    height: 30px;
    padding: 0;
    font-weight: 700;
    color: var(--text-muted);
  }
  .help:hover {
    color: var(--text);
  }
  .empty {
    margin: auto;
    max-width: 460px;
    text-align: center;
  }
  .empty p {
    color: var(--text-muted);
  }
  .error {
    margin: 0;
    padding: 8px 12px;
    border-radius: var(--radius);
    background: var(--danger-bg);
    color: var(--danger);
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
</style>
