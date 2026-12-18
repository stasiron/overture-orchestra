<script lang="ts">
  import { activeWave } from "$lib/logic/boardScroll";
  import { deriveStates, fileConflicts } from "$lib/logic/board";
  import { highlighted, layers } from "$lib/logic/tree";
  import { waveStatus } from "$lib/logic/waves";
  import { configStore } from "$lib/stores/config.svelte";
  import { stepBranches } from "$lib/logic/stepBranch";
  import { branchesStore as bs } from "$lib/stores/branches.svelte";
  import { plansStore as ps } from "$lib/stores/plans.svelte";
  import { sessionsStore as ss } from "$lib/stores/sessions.svelte";
  import type { Plan } from "$lib/types";
  import { scrollToWave } from "./scrollWave";
  import DependencyLines from "./DependencyLines.svelte";
  import PlanProblems from "./PlanProblems.svelte";
  import ReadyBar from "./ReadyBar.svelte";
  import TaskCard from "./TaskCard.svelte";
  import WaveBar from "./WaveBar.svelte";

  let { plan }: { plan: Plan } = $props();

  let agents = $derived(configStore.config?.agents ?? []);
  let sessions = $derived(ss.list.filter((s) => s.projectId === ps.projectId));
  let branches = $derived(stepBranches(plan, bs.of(ps.projectId)));
  let states = $derived(deriveStates(plan, sessions, branches));
  let conflicts = $derived(fileConflicts(plan, states));
  let columns = $derived(layers(plan));
  let waves = $derived(waveStatus(plan, states, branches));
  // A step of another plan (or a deleted step) is not highlighted.
  let focus = $derived(
    plan.steps.some((s) => s.id === ps.focusStep) ? ps.focusStep : null,
  );
  let tree = $state<HTMLElement>();
  // Hovered step(s) or wave: what must be done before them, in order (see `highlighted`).
  let hover = $state<number[] | null>(null);
  let lit = $derived(highlighted(plan, focus, hover));

  let active = $derived(activeWave(waves.map((w) => w.closed)));
  let scrolledTo = -1;
  // Scroll only when the active wave changes, so manual scrolling is not undone.
  $effect(() => {
    const a = active;
    if (!tree || a === scrolledTo || columns.length === 0) return;
    scrolledTo = a;
    scrollToWave(tree, a);
  });

  function limitReached(agentId: string): boolean {
    const provider = agents.find((a) => a.id === agentId)?.provider;
    const u = ps.usage.find((x) => x.provider === provider);
    return !!u && u.running >= u.limit;
  }

  function pick(id: number) {
    ps.focusStep = id;
    document
      .querySelector(`[data-step="${id}"]`)
      ?.scrollIntoView({ block: "nearest", inline: "nearest" });
  }
</script>

<div class="board">
  <PlanProblems {plan} />
  <ReadyBar {plan} {states} {branches} onpick={pick} />
  <WaveBar {plan} {waves} {states} {branches} />
  <div class="tree" bind:this={tree}>
    <DependencyLines {plan} container={tree} {lit} />
    {#each columns as col, i (i)}
      <section class="layer">
        <h4
          onmouseenter={() => (hover = col.map((s) => s.id))}
          onmouseleave={() => (hover = null)}
        >
          Wave {i + 1}
          {#if waves[i]?.closed}<span class="closed" title="Wave closed">
              ✓
            </span>{/if}
          <small>{i === 0 ? "no dependencies" : `after wave ${i}`}</small>
        </h4>
        {#each col as step (step.id)}
          <TaskCard
            {plan}
            {step}
            state={states[step.id]}
            branch={branches[step.id]}
            agent={agents.find((a) => a.id === step.agentId)}
            limitReached={limitReached(step.agentId)}
            conflicts={conflicts[step.id]}
            dim={lit !== null && !lit.has(step.id)}
            selected={focus === step.id}
            onselect={() => (ps.focusStep = focus === step.id ? null : step.id)}
            onhover={(on) => (hover = on ? [step.id] : null)}
          />
        {/each}
      </section>
    {/each}
    {#if columns.length === 0}<p class="empty">
        This plan has no steps yet.
      </p>{/if}
  </div>
</div>

<style>
  .board {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .tree {
    position: relative;
    flex: 1;
    min-height: 0;
    display: flex;
    gap: 48px;
    overflow: auto;
    padding-bottom: 4px;
  }
  .layer {
    position: relative;
    flex: none;
    width: 270px;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  h4 {
    margin: 0;
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-muted);
  }
  h4 .closed {
    color: var(--state-done);
  }
  h4 small {
    text-transform: none;
    letter-spacing: 0;
    font-weight: 400;
  }
  .empty {
    color: var(--text-muted);
  }
</style>
