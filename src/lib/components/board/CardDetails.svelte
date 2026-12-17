<script lang="ts">
  import type { TaskState } from "$lib/logic/board";
  import { unlocks } from "$lib/logic/tree";
  import type { Plan, PlanStep } from "$lib/types";

  let {
    plan,
    step,
    state,
    conflicts = [],
  }: {
    plan: Plan;
    step: PlanStep;
    state: TaskState;
    conflicts?: number[];
  } = $props();

  let needs = $derived(
    step.dependsOn.filter((d) => !plan.steps.find((s) => s.id === d)?.done),
  );
  let opens = $derived(unlocks(plan, step.id));
</script>

{#if step.files.length}
  <small class="file" title={step.files.join("\n")}>
    {step.files[0]}{step.files.length > 1 ? ` +${step.files.length - 1}` : ""}
  </small>
{/if}
{#if step.skills.length}
  <small class="skills">Skills: {step.skills.join(", ")}</small>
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
  .skills {
    color: var(--accent);
  }
  .opens {
    color: var(--state-ready);
  }
  .conflict {
    color: var(--warning-text);
  }
</style>
