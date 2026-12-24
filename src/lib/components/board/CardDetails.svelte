<script lang="ts">
  import SummaryLine from "$lib/components/SummaryLine.svelte";
  import type { TaskState } from "$lib/logic/board";
  import { disabledEditReason, stepSkillsSummary } from "$lib/logic/stepSkills";
  import { canSummarize } from "$lib/logic/summary";
  import { unlocks } from "$lib/logic/tree";
  import { branchesStore as bs } from "$lib/stores/branches.svelte";
  import { plansStore as ps } from "$lib/stores/plans.svelte";
  import { stepSkillsStore } from "$lib/stores/stepSkills.svelte";
  import { summariesStore } from "$lib/stores/summaries.svelte";
  import type { BranchInfo, Plan, PlanStep } from "$lib/types";
  import { stepSkillsDialog } from "./step-skills-dialog.svelte";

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
  let lockReason = $derived(disabledEditReason(state));
  let summary = $derived.by(() => {
    const pid = ps.projectId;
    const eff = pid ? stepSkillsStore.of(pid, plan.id, step.id) : undefined;
    const over = pid
      ? stepSkillsStore.hasOverride(pid, plan.id, step.id)
      : false;
    return stepSkillsSummary(eff, step, over);
  });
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
<div class="skills-row">
  <small class="skills" title={summary.text || "Default skills"}>
    {summary.text || "Default"}
    {#if summary.changed}<span class="changed"> · changed by you</span>{/if}
  </small>
  <button
    type="button"
    class="skills-btn"
    disabled={!!lockReason}
    title={lockReason ?? "Choose skills for this step"}
    onclick={(e) => {
      e.stopPropagation();
      if (ps.projectId) {
        stepSkillsDialog.openStep(ps.projectId, plan.id, step, e.currentTarget);
      }
    }}
  >
    Skills…
  </button>
</div>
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
  .skills-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 6px;
  }
  .skills {
    min-width: 0;
    color: var(--accent);
    overflow-wrap: anywhere;
  }
  .changed {
    color: var(--warning-text);
  }
  .skills-btn {
    flex: none;
    padding: 1px 6px;
    font-size: 11px;
  }
  .opens {
    color: var(--state-ready);
  }
  .conflict {
    color: var(--warning-text);
  }
</style>
