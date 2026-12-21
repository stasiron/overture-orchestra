<script lang="ts">
  import { STATE_LABELS, stepSession, type TaskState } from "$lib/logic/board";
  import { branchNote } from "$lib/logic/stepBranch";
  import { sessionsStore as ss } from "$lib/stores/sessions.svelte";
  import type { AgentProfile, BranchInfo, Plan, PlanStep } from "$lib/types";
  import CardDetails from "./CardDetails.svelte";
  import StepRunInfo from "./StepRunInfo.svelte";
  import TaskActions from "./TaskActions.svelte";

  let {
    plan,
    step,
    state,
    branch,
    agent,
    limitReached,
    conflicts = [],
    dim = false,
    selected = false,
    onselect,
    onhover,
  }: {
    plan: Plan;
    step: PlanStep;
    state: TaskState;
    branch?: BranchInfo;
    agent: AgentProfile | undefined;
    limitReached: boolean;
    conflicts?: number[];
    dim?: boolean;
    selected?: boolean;
    onselect: () => void;
    onhover: (on: boolean) => void;
  } = $props();

  let live = $derived(stepSession(plan, step.id, ss.list));
  let note = $derived(branchNote(branch, live));
  let effort = $derived(step.effort ?? agent?.defaultEffort ?? null);
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions, a11y_no_noninteractive_element_interactions -->
<article
  class="card {state}"
  class:dim
  class:selected
  data-step={step.id}
  onclick={onselect}
  onmouseenter={() => onhover(true)}
  onmouseleave={() => onhover(false)}
>
  <header>
    <span class="num">#{step.id}</span>
    <span class="badge">{STATE_LABELS[state]}</span>
  </header>
  <p class="title">{step.title}</p>
  <span class="agent" style="--agent-color: {agent?.color ?? 'var(--danger)'}">
    {agent?.label ?? `Unknown: ${step.agentId}`}{effort ? ` · ${effort}` : ""}
  </span>
  <StepRunInfo {plan} {step} />
  {#if note}<small class="note">{note}</small>{/if}
  <CardDetails {plan} {step} {state} {branch} {conflicts} />
  <TaskActions
    stepId={step.id}
    {state}
    {live}
    {branch}
    {limitReached}
    blocked={plan.errors.length > 0}
  />
</article>

<style>
  .card {
    --c: var(--state-blocked);
    display: flex;
    flex-direction: column;
    gap: 5px;
    padding: 10px 12px;
    border: 1px solid var(--border);
    border-left: 3px solid var(--c);
    border-radius: var(--radius);
    background: var(--bg-elevated);
    cursor: pointer;
    transition: opacity 0.15s;
  }
  .ready {
    --c: var(--state-ready);
  }
  .running {
    --c: var(--state-running);
  }
  .waiting {
    --c: var(--state-waiting);
  }
  .merge-pending {
    --c: var(--state-merge);
  }
  .done {
    --c: var(--state-done);
  }
  .done:not(.selected) {
    opacity: 0.65;
  }
  .dim {
    opacity: 0.3;
  }
  .selected {
    border-color: var(--c);
    box-shadow: 0 0 0 1px var(--c);
  }
  header {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  .num {
    font-weight: 700;
    color: var(--text-muted);
  }
  .badge {
    font-size: 11px;
    padding: 1px 8px;
    border-radius: 999px;
    color: var(--c);
    background: color-mix(in srgb, var(--c) 15%, transparent);
  }
  .note {
    color: var(--warning-text);
  }
  .title {
    margin: 0;
  }
  .agent {
    font-size: 11px;
    display: inline-flex;
    gap: 6px;
    align-items: center;
  }
  .agent::before {
    content: "";
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--agent-color);
  }
</style>
