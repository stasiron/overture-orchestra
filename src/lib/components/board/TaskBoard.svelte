<script lang="ts">
  import { deriveStates, fileConflicts, groupByAgent } from "$lib/logic/board";
  import { configStore } from "$lib/stores/config.svelte";
  import { plansStore as ps } from "$lib/stores/plans.svelte";
  import { sessionsStore as ss } from "$lib/stores/sessions.svelte";
  import type { Plan } from "$lib/types";
  import AgentColumn from "./AgentColumn.svelte";

  let { plan }: { plan: Plan } = $props();

  let agents = $derived(configStore.config?.agents ?? []);
  let sessions = $derived(ss.list.filter((s) => s.projectId === ps.projectId));
  let states = $derived(deriveStates(plan, sessions));
  let groups = $derived(groupByAgent(plan, states, agents));
  let conflicts = $derived(fileConflicts(plan, states));
</script>

<div class="board">
  {#each groups as g (g.agentId ?? "-")}
    {@const agent = agents.find((a) => a.id === g.agentId)}
    <AgentColumn
      group={g}
      {agent}
      usage={ps.usage.find((u) => u.provider === agent?.provider)}
      {states}
      {conflicts}
    />
  {/each}
  {#if groups.length === 0}
    <p class="empty">This plan has no steps yet.</p>
  {/if}
</div>

<style>
  .board {
    flex: 1;
    min-height: 0;
    display: flex;
    gap: 10px;
    overflow-x: auto;
    padding-bottom: 4px;
  }
  .empty {
    color: var(--text-muted);
  }
</style>
