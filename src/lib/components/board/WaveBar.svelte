<script lang="ts">
  import { closeOrchestrator } from "$lib/components/layout/confirm-dialog.svelte";
  import Term from "$lib/components/ui/Term.svelte";
  import ReviewSelect from "./ReviewSelect.svelte";
  import type { TaskState } from "$lib/logic/board";
  import {
    closerToOffer,
    closingWarning,
    waveToClose,
  } from "$lib/logic/waveBar";
  import type { WaveStatus } from "$lib/logic/waves";
  import { branchesStore as bs } from "$lib/stores/branches.svelte";
  import { configStore } from "$lib/stores/config.svelte";
  import { plansStore as ps } from "$lib/stores/plans.svelte";
  import { sessionsStore as ss } from "$lib/stores/sessions.svelte";
  import { waveKey, wavesStore as ws } from "$lib/stores/waves.svelte";
  import type { BranchInfo, Plan } from "$lib/types";
  import type { ReviewLevel } from "$lib/types-skills";

  let {
    plan,
    waves,
    states,
    branches,
  }: {
    plan: Plan;
    waves: WaveStatus[];
    states: Record<number, TaskState>;
    branches: Record<number, BranchInfo>;
  } = $props();

  let key = $derived(ps.projectId ? waveKey(ps.projectId, plan.id) : "");
  let next = $derived(waveToClose(waves));
  let closing = $derived(ws.closing[key]);
  let warning = $derived(closingWarning(closing, waves));
  let notice = $derived(ws.notice[key]);
  let closer = $derived(closerToOffer(ws.opened[key] ?? [], waves, ss.list));
  let busy = $state(false);
  // A change here is for this wave only; it is never saved to the config.
  let picked = $state<{ wave: string; level: ReviewLevel } | null>(null);
  let waveId = $derived(`${key}|${next?.index}`);
  let review = $derived(
    picked?.wave === waveId
      ? picked.level
      : (configStore.config?.orchestrator.review ?? "auto"),
  );

  $effect(() => {
    const id = ps.projectId;
    if (id) ws.sync(id, plan, waves, states, bs.of(id).length > 0);
  });

  async function close(wave: WaveStatus) {
    busy = true;
    await ws.close(plan, waves, wave, branches, review);
    busy = false;
  }
</script>

{#if notice}
  <div class="bar closed" role="status">
    <span class="text">✓ {notice}</span>
    {#if closer}
      <button onclick={() => closer && closeOrchestrator(closer)}>
        Close orchestrator
      </button>
    {/if}
    <button onclick={() => ws.dismiss(key)}>Dismiss</button>
  </div>
{/if}
{#if warning && closing}
  <div class="bar warn" role="alert">
    <span class="text">{warning}</span>
    <button onclick={() => ps.showTerminal(closing.sessionId)}>
      Show terminal
    </button>
    <button onclick={() => ws.drop(key)}>Dismiss</button>
  </div>
{/if}
{#if next}
  <div class="bar">
    <strong>Wave {next.index + 1} finished</strong>
    <span class="dot">·</span>
    {#if closing && !closing.stopped && closing.wave === next.index}
      <span class="text">
        The orchestrator is closing wave {next.index + 1}
      </span>
      <button onclick={() => ps.showTerminal(closing.sessionId)}>
        Show terminal
      </button>
    {:else}
      <button
        class="primary"
        data-learn="wave.close"
        disabled={busy}
        onclick={() => next && close(next)}
        title="Starts a new orchestrator that merges this wave's steps into {plan.targetBranch ??
          'the base branch'}, runs the checks and marks them done"
      >
        Close wave {next.index + 1}
      </button>
      <Term term="Close wave" />
      <ReviewSelect
        value={review}
        onpick={(level) => (picked = { wave: waveId, level })}
      />
    {/if}
  </div>
{/if}

<style>
  .bar {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    align-items: center;
    padding: 6px 10px;
    border-radius: 6px;
    border: 1px solid var(--state-merge);
    font-size: 13px;
  }
  .text {
    flex: 1;
    white-space: pre-line;
  }
  .dot {
    color: var(--text-muted);
  }
  .closed {
    border-color: var(--state-done);
  }
  .warn {
    border-color: var(--warning-text);
    background: var(--warning-bg);
    color: var(--warning-text);
  }
  button {
    padding: 3px 10px;
    font-size: 12px;
  }
</style>
