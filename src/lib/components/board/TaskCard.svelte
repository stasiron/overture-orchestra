<script lang="ts">
  import { confirmWarning } from "$lib/api/dialog";
  import { STATE_LABELS, stepSession, type TaskState } from "$lib/logic/board";
  import { plansStore as ps } from "$lib/stores/plans.svelte";
  import { sessionsStore as ss } from "$lib/stores/sessions.svelte";
  import type { PlanStep } from "$lib/types";

  let {
    step,
    state,
    conflicts = [],
    limitReached,
  }: {
    step: PlanStep;
    state: TaskState;
    conflicts?: number[];
    limitReached: boolean;
  } = $props();

  let live = $derived(
    ps.plan ? stepSession(ps.plan, step.number, ss.list) : undefined,
  );
  let files = $derived(step.files.slice(0, 3));

  async function run() {
    if (limitReached) {
      const ok = await confirmWarning(
        "This provider already runs as many tasks as its limit allows. More parallel tasks use your plan limits faster, need more RAM and CPU (each has its own worktree and builds), and mean more reviews and merge conflicts. Run anyway?",
        "Run anyway",
      );
      if (!ok) return;
    }
    await ps.run(step.number, limitReached);
  }
</script>

<article class="card {state}">
  <header>
    <span class="num">#{step.number}</span>
    <span class="badge">{STATE_LABELS[state]}</span>
  </header>
  <p class="title">{step.title}</p>
  {#if files.length}
    <ul class="files">
      {#each files as f (f)}<li title={f}>{f}</li>{/each}
      {#if step.files.length > 3}<li class="more">
          +{step.files.length - 3} more
        </li>{/if}
    </ul>
  {/if}
  {#if step.dependsOn.length}
    <small class="deps">After step {step.dependsOn.join(", ")}</small>
  {/if}
  {#if conflicts.length}
    <small class="conflict">
      Same files as running step {conflicts.join(", ")}
    </small>
  {/if}
  {#if state === "ready"}
    <button class="primary" onclick={run}>
      {limitReached ? "Run anyway" : "Run"}
    </button>
  {:else if live}
    <button onclick={() => ps.showTerminal(live.id)}>Show terminal</button>
  {/if}
</article>

<style>
  .card {
    --c: var(--state-blocked);
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 10px 12px;
    border: 1px solid var(--border);
    border-left: 3px solid var(--c);
    border-radius: var(--radius);
    background: var(--bg-elevated);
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
    opacity: 0.7;
  }
  .unassigned {
    --c: var(--state-unassigned);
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
  .title {
    margin: 0;
  }
  .files {
    margin: 0;
    padding: 0;
    list-style: none;
    font:
      11px "Cascadia Mono",
      Consolas,
      monospace;
    color: var(--text-muted);
  }
  .files li {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  small {
    font-size: 11px;
    color: var(--text-muted);
  }
  .conflict {
    color: var(--warning-text);
  }
  button {
    align-self: flex-start;
    margin-top: 2px;
  }
</style>
