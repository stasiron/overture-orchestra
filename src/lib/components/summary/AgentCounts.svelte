<script lang="ts">
  import {
    groupByAgent,
    STATE_LABELS,
    TASK_STATES,
    type TaskState,
  } from "$lib/logic/board";
  import { configStore } from "$lib/stores/config.svelte";
  import type { Plan } from "$lib/types";

  let { plan, states }: { plan: Plan; states: Record<number, TaskState> } =
    $props();

  let agents = $derived(configStore.config?.agents ?? []);
  let groups = $derived(groupByAgent(plan, states, agents));
  const label = (id: string) => agents.find((a) => a.id === id)?.label ?? id;
</script>

<section>
  <h4>By agent</h4>
  {#each groups as g (g.agentId)}
    <div class="agent">
      <span>{label(g.agentId)}</span>
      <small>
        {TASK_STATES.filter((s) => g.counts[s] > 0)
          .map((s) => `${g.counts[s]} ${STATE_LABELS[s].toLowerCase()}`)
          .join(" · ")}
      </small>
    </div>
  {/each}
</section>

<style>
  h4 {
    margin: 0 0 6px;
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-muted);
  }
  .agent {
    display: flex;
    flex-direction: column;
    margin-bottom: 6px;
  }
  small {
    color: var(--text-muted);
    font-size: 11px;
  }
</style>
