<script lang="ts">
  import {
    deriveStates,
    groupByAgent,
    progress,
    STATE_LABELS,
    TASK_STATES,
  } from "$lib/logic/board";
  import { configStore } from "$lib/stores/config.svelte";
  import { plansStore as ps } from "$lib/stores/plans.svelte";
  import { sessionsStore as ss } from "$lib/stores/sessions.svelte";
  import type { Plan } from "$lib/types";

  let { plan }: { plan: Plan } = $props();

  let agents = $derived(configStore.config?.agents ?? []);
  let sessions = $derived(ss.list.filter((s) => s.projectId === ps.projectId));
  let states = $derived(deriveStates(plan, sessions));
  let groups = $derived(groupByAgent(plan, states, agents));
  let pr = $derived(progress(plan));
  let waiting = $derived(sessions.filter((s) => s.status === "waiting"));
  const label = (id: string | null) =>
    agents.find((a) => a.id === id)?.label ?? id ?? "Unassigned";
</script>

<aside class="summary">
  <section>
    <h3>{plan.title}</h3>
    <p class="meta">
      {plan.status || "No status"}{plan.targetBranch
        ? ` · ${plan.targetBranch}`
        : ""}
    </p>
    <div class="bar">
      <span
        class="fill"
        style="width: {pr.total ? (100 * pr.done) / pr.total : 0}%"
      ></span>
    </div>
    <p class="meta">{pr.done} of {pr.total} steps done</p>
  </section>

  {#if waiting.length}
    <section>
      <h4>Waiting for you</h4>
      {#each waiting as s (s.id)}
        <button class="waiting" onclick={() => ps.showTerminal(s.id)}>
          {s.title}
        </button>
      {/each}
    </section>
  {/if}

  <section>
    <h4>By agent</h4>
    {#each groups as g (g.agentId ?? "-")}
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

  {#if plan.warnings.length}
    <section>
      <h4>Warnings</h4>
      {#each plan.warnings as w (w)}<p class="warn">{w}</p>{/each}
    </section>
  {/if}

  {#if plan.handoff}
    <section>
      <h4>Handoff</h4>
      <p class="handoff">{plan.handoff}</p>
    </section>
  {/if}
</aside>

<style>
  .summary {
    width: 340px;
    flex: none;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 16px;
    padding: 14px 16px;
    border-left: 1px solid var(--border);
    background: var(--bg-sidebar);
  }
  h3 {
    margin: 0 0 4px;
    font-size: 16px;
  }
  h4 {
    margin: 0 0 6px;
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-muted);
  }
  .meta {
    margin: 4px 0;
    font-size: 12px;
    color: var(--text-muted);
  }
  .bar {
    height: 6px;
    border-radius: 3px;
    background: var(--meter-track);
    overflow: hidden;
  }
  .fill {
    display: block;
    height: 100%;
    background: var(--state-done);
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
  .warn {
    margin: 0 0 4px;
    font-size: 12px;
    color: var(--warning-text);
  }
  .handoff {
    margin: 0;
    white-space: pre-wrap;
    font-size: 12px;
  }
  .waiting {
    width: 100%;
    margin-bottom: 4px;
    text-align: left;
    border-color: var(--status-waiting);
  }
</style>
