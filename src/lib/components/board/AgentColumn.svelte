<script lang="ts">
  import { agentSubtitle } from "$lib/logic/agents";
  import {
    STATE_LABELS,
    TASK_STATES,
    type AgentGroup,
    type TaskState,
  } from "$lib/logic/board";
  import type { AgentProfile, ProviderUsage } from "$lib/types";
  import TaskCard from "./TaskCard.svelte";

  let {
    group,
    agent,
    usage,
    states,
    conflicts,
  }: {
    group: AgentGroup;
    agent: AgentProfile | undefined;
    usage: ProviderUsage | undefined;
    states: Record<number, TaskState>;
    conflicts: Record<number, number[]>;
  } = $props();

  let limitReached = $derived(!!usage && usage.running >= usage.limit);
  let label = $derived(
    agent?.label ??
      (group.agentId ? `Unknown: ${group.agentId}` : "Unassigned"),
  );
</script>

<section
  class="column"
  style="--agent-color: {agent?.color ?? 'var(--state-unassigned)'}"
>
  <header>
    <div class="name">
      <strong>{label}</strong>
      {#if agent}<small>{agentSubtitle(agent)}</small>{/if}
    </div>
    {#if usage}
      <span
        class="usage"
        class:full={limitReached}
        title="Running tasks of this provider / parallel limit"
      >
        {usage.running}/{usage.limit}
      </span>
    {/if}
  </header>
  <div class="counts">
    {#each TASK_STATES.filter((s) => group.counts[s] > 0) as s (s)}
      <span class="count {s}">{group.counts[s]} {STATE_LABELS[s]}</span>
    {/each}
  </div>
  <div class="cards">
    {#each group.steps as step (step.number)}
      <TaskCard
        {step}
        state={states[step.number]}
        conflicts={conflicts[step.number]}
        {limitReached}
      />
    {/each}
  </div>
</section>

<style>
  .column {
    flex: none;
    width: 290px;
    display: flex;
    flex-direction: column;
    min-height: 0;
    border-radius: var(--radius-lg);
    background: var(--bg-sidebar);
    border: 1px solid var(--border);
    border-top: 3px solid var(--agent-color);
  }
  header {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    gap: 8px;
    padding: 10px 12px 4px;
  }
  .name {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  small {
    color: var(--text-muted);
    font-size: 11px;
  }
  .usage {
    font-size: 11px;
    padding: 1px 8px;
    border-radius: 999px;
    background: var(--bg-selected);
    font-variant-numeric: tabular-nums;
  }
  .usage.full {
    background: var(--warning-bg);
    color: var(--warning-text);
  }
  .counts {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    padding: 0 12px 8px;
  }
  .count {
    font-size: 10px;
    color: var(--text-muted);
  }
  .count:not(:last-child)::after {
    content: " ·";
  }
  .cards {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 0 10px 10px;
    overflow-y: auto;
    min-height: 0;
  }
</style>
