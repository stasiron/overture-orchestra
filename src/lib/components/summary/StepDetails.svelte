<script lang="ts">
  import { STATE_LABELS, type TaskState } from "$lib/logic/board";
  import { unlocks } from "$lib/logic/tree";
  import type { AgentProfile, Plan, PlanStep } from "$lib/types";

  let {
    plan,
    step,
    state,
    agent,
    onclose,
  }: {
    plan: Plan;
    step: PlanStep;
    state: TaskState;
    agent: AgentProfile | undefined;
    onclose: () => void;
  } = $props();

  let effort = $derived(step.effort ?? agent?.defaultEffort ?? null);
  let opens = $derived(unlocks(plan, step.id));
</script>

<section class="step">
  <header>
    <h4>Step #{step.id} · {STATE_LABELS[state]}</h4>
    <button
      class="close"
      title="Close"
      aria-label="Close step details"
      onclick={onclose}
    >
      ×
    </button>
  </header>
  <h3>{step.title}</h3>
  <p class="agent" style="--agent-color: {agent?.color ?? 'var(--danger)'}">
    {agent?.label ?? `Unknown: ${step.agentId}`}{effort ? ` · ${effort}` : ""}
  </p>
  {#if step.dependsOn.length}<p class="meta">
      Waits for #{step.dependsOn.join(", #")}
    </p>{/if}
  {#if opens.length && state !== "done"}<p class="meta">
      Unlocks #{opens.join(", #")}
    </p>{/if}
  <h4>Task</h4>
  <p class="task">{step.task}</p>
  {#if step.skills.length}
    <h4>Skills</h4>
    <p class="meta">{step.skills.join(", ")}</p>
  {/if}
  {#if step.verify}
    <h4>Verify</h4>
    <code>{step.verify}</code>
  {/if}
  {#if step.files.length}
    <h4>Files</h4>
    {#each step.files as f (f)}<code>{f}</code>{/each}
  {/if}
</section>

<style>
  .step {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding-bottom: 14px;
    border-bottom: 1px solid var(--border);
  }
  header {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  h3 {
    margin: 0;
    font-size: 15px;
  }
  h4 {
    margin: 6px 0 0;
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-muted);
  }
  header h4 {
    margin: 0;
  }
  .close {
    padding: 0 8px;
    font-size: 16px;
    line-height: 1.4;
  }
  .agent {
    margin: 0;
    font-size: 12px;
    display: inline-flex;
    gap: 6px;
    align-items: center;
  }
  .agent::before {
    content: "";
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--agent-color);
  }
  .meta {
    margin: 0;
    font-size: 12px;
    color: var(--text-muted);
  }
  .task {
    margin: 0;
    white-space: pre-wrap;
    font-size: 13px;
    line-height: 1.45;
  }
  code {
    font:
      12px "Cascadia Mono",
      Consolas,
      monospace;
    color: var(--text-muted);
    overflow-wrap: anywhere;
  }
</style>
