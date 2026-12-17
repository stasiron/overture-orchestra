<script lang="ts">
  import { lastRun, runText } from "$lib/logic/stepRun";
  import { runsStore } from "$lib/stores/runs.svelte";
  import { sessionsStore as ss } from "$lib/stores/sessions.svelte";
  import { usageStore } from "$lib/stores/usage.svelte";
  import type { Plan, PlanStep } from "$lib/types";

  let { plan, step }: { plan: Plan; step: PlanStep } = $props();

  let run = $derived(lastRun(plan.id, step.id, ss.list, runsStore.sessions));
  let text = $derived(
    run
      ? runText(run, usageStore.bySession[run.sessionId], usageStore.now)
      : "",
  );
</script>

{#if text}
  <small title="Time and tokens of the step's last session">{text}</small>
{/if}

<style>
  small {
    color: var(--text-muted);
    font-size: 11px;
  }
</style>
