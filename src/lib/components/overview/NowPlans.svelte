<script lang="ts">
  import { plansList } from "$lib/api/plans";
  import { progress } from "$lib/logic/board";
  import { configStore as cs } from "$lib/stores/config.svelte";
  import { plansStore as ps } from "$lib/stores/plans.svelte";
  import type { Plan } from "$lib/types";

  let plans = $state<Record<string, Plan[]>>({});
  let active = $derived(
    cs.projects
      .filter((p) => !p.hideAi)
      .map((p) => ({
        project: p,
        plans: (plans[p.id] ?? []).filter(
          (x) => x.status === "in_progress" || x.status === "ready",
        ),
      }))
      .filter((g) => g.plans.length > 0),
  );

  $effect(() => {
    for (const p of cs.projects) {
      if (p.hideAi) continue;
      plansList(p.id)
        .then((list) => (plans = { ...plans, [p.id]: list }))
        .catch(() => {});
    }
  });

  function openPlan(projectId: string, planId: string) {
    cs.select(projectId);
    ps.openPlan(projectId, planId);
  }
</script>

<section>
  <h2>Plans in progress</h2>
  {#if active.length === 0}<p class="muted">No plan is in progress.</p>{/if}
  {#each active as g (g.project.id)}
    <div class="group" style="--c: {g.project.color}">
      <h3>{g.project.name}</h3>
      {#each g.plans as p (p.id)}
        {@const pr = progress(p)}
        <button class="row" onclick={() => openPlan(g.project.id, p.id)}>
          <span class="title">{p.title}</span>
          <span class="bar">
            <span
              class="fill"
              style="width: {pr.total ? (100 * pr.done) / pr.total : 0}%"
            ></span>
          </span>
          <span class="state">{pr.done}/{pr.total}</span>
        </button>
      {/each}
    </div>
  {/each}
</section>

<style>
  h2 {
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-muted);
  }
  h3 {
    margin: 0 0 6px;
    font-size: 14px;
    border-left: 3px solid var(--c);
    padding-left: 8px;
  }
  .group {
    margin-bottom: 14px;
  }
  .row {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 10px;
    margin-bottom: 4px;
    text-align: left;
    background: var(--bg-elevated);
  }
  .title {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .state,
  .muted {
    color: var(--text-muted);
    font-size: 12px;
  }
  .bar {
    width: 120px;
    height: 5px;
    border-radius: 3px;
    background: var(--meter-track);
    overflow: hidden;
  }
  .fill {
    display: block;
    height: 100%;
    background: var(--state-done);
  }
</style>
