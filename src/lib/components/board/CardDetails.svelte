<script lang="ts">
  import SummaryLine from "$lib/components/SummaryLine.svelte";
  import type { TaskState } from "$lib/logic/board";
  import { canSummarize } from "$lib/logic/summary";
  import { unlocks } from "$lib/logic/tree";
  import { branchesStore as bs } from "$lib/stores/branches.svelte";
  import { plansStore as ps } from "$lib/stores/plans.svelte";
  import { summariesStore } from "$lib/stores/summaries.svelte";
  import type { BranchInfo, Plan, PlanStep } from "$lib/types";

  let {
    plan,
    step,
    state,
    branch,
    conflicts = [],
  }: {
    plan: Plan;
    step: PlanStep;
    state: TaskState;
    branch?: BranchInfo;
    conflicts?: number[];
  } = $props();

  let needs = $derived(
    step.dependsOn.filter((d) => !plan.steps.find((s) => s.id === d)?.done),
  );
  let opens = $derived(unlocks(plan, step.id));
</script>

{#if branch}
  <SummaryLine
    view={summariesStore.of(branch)}
    canRetry={canSummarize(branch) && summariesStore.enabled}
    onretry={() =>
      ps.projectId &&
      summariesStore.retry(
        ps.projectId,
        bs.repoOf(branch.name, branch.head),
        branch,
      )}
  />
{/if}
{#if step.files.length}
  <small class="file" title={step.files.join("\n")}>
    {step.files[0]}{step.files.length > 1 ? ` +${step.files.length - 1}` : ""}
  </small>
{/if}
{#if step.skills.length}
  <small class="skills">Skills: {step.skills.join(", ")}</small>
{/if}
{#if needs.length && state === "blocked"}
  <small>Needs #{needs.join(", #")}</small>
{/if}
{#if opens.length && state !== "done"}
  <small class="opens">Unlocks #{opens.join(", #")}</small>
{/if}
{#if conflicts.length}
  <small class="conflict">
    Same files as running #{conflicts.join(", #")}
  </small>
{/if}

<style>
  .file {
    font:
      11px "Cascadia Mono",
      Consolas,
      monospace;
    color: var(--text-muted);
  }
  .file {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  small {
    font-size: 11px;
    color: var(--text-muted);
  }
  .skills {
    color: var(--accent);
  }
  .opens {
    color: var(--state-ready);
  }
  .conflict {
    color: var(--warning-text);
  }
</style>
