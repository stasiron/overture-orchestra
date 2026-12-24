<script lang="ts">
  import SummaryPanel from "$lib/components/summary/SummaryPanel.svelte";
  import { configStore } from "$lib/stores/config.svelte";
  import { plansStore as ps } from "$lib/stores/plans.svelte";
  import { runsStore } from "$lib/stores/runs.svelte";
  import { sessionsStore as ss } from "$lib/stores/sessions.svelte";
  import { stepSkillsStore } from "$lib/stores/stepSkills.svelte";
  import { orchestratorDialog } from "./orchestrator-dialog.svelte";
  import PlanSelector from "./PlanSelector.svelte";
  import StepSkillsDialog from "./StepSkillsDialog.svelte";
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

  $effect(() => {
    if (ps.projectId) stepSkillsStore.load(ps.projectId);
  });

  $effect(() => {
    const pid = ps.projectId;
    const plan = ps.plan;
    const rulesKey = JSON.stringify(configStore.config?.skillRules ?? []);
    if (pid && plan) stepSkillsStore.loadPlan(pid, plan, rulesKey);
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
      <PlanSelector />
      {#each shown as plan (plan.id)}<TaskBoard {plan} />{/each}
    {/if}
  </div>
  {#each shown as plan (plan.id)}<SummaryPanel {plan} />{/each}
</div>
<StepSkillsDialog />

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
