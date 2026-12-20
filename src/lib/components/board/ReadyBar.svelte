<script lang="ts">
  import Term from "$lib/components/ui/Term.svelte";
  import type { TaskState } from "$lib/logic/board";
  import { runHold } from "$lib/logic/runHold";
  import { mergePrompt } from "$lib/logic/stepBranch";
  import { readyNow } from "$lib/logic/tree";
  import { typeToOrchestrator } from "$lib/stores/orchestratorInput";
  import { plansStore as ps } from "$lib/stores/plans.svelte";
  import { sessionsStore as ss } from "$lib/stores/sessions.svelte";
  import type { BranchInfo, Plan } from "$lib/types";

  let {
    plan,
    states,
    branches,
    onpick,
  }: {
    plan: Plan;
    states: Record<number, TaskState>;
    branches: Record<number, BranchInfo>;
    onpick: (id: number) => void;
  } = $props();

  let ready = $derived(readyNow(plan, states));
  let hold = $derived(runHold(ss.list, ps.projectId));
  let toMerge = $derived(
    plan.steps.filter((s) => states[s.id] === "merge-pending").map((s) => s.id),
  );

  function merge() {
    if (!ps.projectId) return;
    typeToOrchestrator(
      ps.projectId,
      mergePrompt(plan, toMerge, branches),
    ).catch((e) => (ps.error = String(e)));
  }
  const names: Record<string, string> = {
    claude: "Claude",
    antigravity: "Antigravity",
    codex: "Codex",
    custom: "Other",
  };
</script>

<div class="bar">
  <strong>
    {ready.length
      ? `Ready now: ${ready.length}`
      : plan.status === "draft"
        ? "Draft plan"
        : "Nothing ready to start"}
  </strong>
  <Term term="Ready now" />
  {#each ready as s (s.id)}
    <button class="chip" onclick={() => onpick(s.id)} title={s.title}>
      #{s.id}
      {s.title}
    </button>
  {/each}
  {#if hold}<span class="hold">{hold}</span>{/if}
  <span class="spacer"></span>
  {#if toMerge.length}
    <button
      class="merge"
      onclick={merge}
      title="Types a merge request into the orchestrator's terminal; you send it"
    >
      Merge ready steps ({toMerge.length})
    </button>
  {/if}
  {#each ps.usage.filter((u) => u.running > 0 || u.provider === "claude" || u.provider === "antigravity") as u (u.provider)}
    <span
      class="usage"
      class:full={u.running >= u.limit}
      title="Running tasks / parallel limit"
    >
      {names[u.provider]}
      {u.running}/{u.limit}
    </span>
  {/each}
</div>

<style>
  .bar {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    align-items: center;
  }
  strong {
    margin-right: 4px;
  }
  .chip {
    max-width: 240px;
    padding: 3px 10px;
    border-radius: 999px;
    font-size: 12px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    border-color: var(--state-ready);
  }
  .spacer {
    flex: 1;
  }
  .hold {
    font-size: 12px;
    color: var(--warning-text);
  }
  .merge {
    padding: 3px 10px;
    font-size: 12px;
    border-color: var(--state-merge);
  }
  .usage {
    font-size: 11px;
    padding: 2px 8px;
    border-radius: 999px;
    background: var(--bg-selected);
    font-variant-numeric: tabular-nums;
  }
  .usage.full {
    background: var(--warning-bg);
    color: var(--warning-text);
  }
</style>
