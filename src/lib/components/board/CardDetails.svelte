<script lang="ts">
  import type { TaskState } from "$lib/logic/board";
  import { unlocks } from "$lib/logic/tree";
  import type { Plan, PlanStep } from "$lib/types";

  let {
    plan,
    step,
    state,
    selected,
    conflicts = [],
  }: {
    plan: Plan;
    step: PlanStep;
    state: TaskState;
    selected: boolean;
    conflicts?: number[];
  } = $props();

  let needs = $derived(
    step.dependsOn.filter((d) => !plan.steps.find((s) => s.id === d)?.done),
  );
  let opens = $derived(unlocks(plan, step.id));
</script>

{#if selected}
  <p class="task">{step.task}</p>
  {#if step.verify}<code class="verify">{step.verify}</code>{/if}
  {#each step.files as f (f)}<small class="file" title={f}>{f}</small>{/each}
{:else if step.files.length}
  <small class="file" title={step.files.join("\n")}>
    {step.files[0]}{step.files.length > 1 ? ` +${step.files.length - 1}` : ""}
  </small>
{/if}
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
  .task {
    margin: 2px 0;
    white-space: pre-wrap;
    font-size: 12px;
  }
  .verify,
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
  .opens {
    color: var(--state-ready);
  }
  .conflict {
    color: var(--warning-text);
  }
</style>
