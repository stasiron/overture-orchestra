<script lang="ts">
  import type { TaskState } from "$lib/logic/board";
  import { editableWaveSteps } from "$lib/logic/stepSkills";
  import type { PlanStep } from "$lib/types";

  let {
    index,
    steps,
    states,
    closed,
    onhover,
    onskills,
  }: {
    index: number;
    steps: PlanStep[];
    states: Record<number, TaskState>;
    closed: boolean;
    onhover: (ids: number[] | null) => void;
    onskills: (editable: PlanStep[], opener: HTMLElement | null) => void;
  } = $props();

  let editable = $derived(editableWaveSteps(steps, states));
</script>

<header>
  <h4
    onmouseenter={() => onhover(steps.map((s) => s.id))}
    onmouseleave={() => onhover(null)}
  >
    Wave {index + 1}
    {#if closed}<span class="closed" title="Wave closed">✓</span>{/if}
    <small>{index === 0 ? "no dependencies" : `after wave ${index}`}</small>
  </h4>
  <button
    type="button"
    class="skills-btn"
    disabled={editable.length === 0}
    title={editable.length === 0
      ? "No editable steps in this wave"
      : `Choose skills for ${editable.length} editable step${editable.length === 1 ? "" : "s"} in this wave`}
    onclick={(e) => onskills(editable, e.currentTarget)}
  >
    Skills…
  </button>
</header>

<style>
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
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
  .skills-btn {
    padding: 1px 6px;
    font-size: 11px;
  }
</style>
