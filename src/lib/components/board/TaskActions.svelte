<script lang="ts">
  import { confirmWarning } from "$lib/api/dialog";
  import { stepConversationContinue } from "$lib/api/stepConversation";
  import Term from "$lib/components/ui/Term.svelte";
  import type { TaskState } from "$lib/logic/board";
  import { runHold } from "$lib/logic/runHold";
  import { canContinue } from "$lib/logic/stepConversation";
  import { plansStore as ps } from "$lib/stores/plans.svelte";
  import { sessionsStore as ss } from "$lib/stores/sessions.svelte";
  import type { BranchInfo, SessionInfo } from "$lib/types";

  let {
    stepId,
    state,
    live,
    branch,
    limitReached,
    blocked,
  }: {
    stepId: number;
    state: TaskState;
    live: SessionInfo | undefined;
    /** The step's branch; its worktree may still hold the step's conversation. */
    branch: BranchInfo | undefined;
    limitReached: boolean;
    /** The plan has errors: nothing may start. */
    blocked: boolean;
  } = $props();

  let hold = $derived(runHold(ss.list, ps.projectId));

  async function run(e: MouseEvent) {
    e.stopPropagation();
    if (limitReached) {
      const ok = await confirmWarning(
        "This provider already runs as many tasks as its limit allows. More parallel tasks use your plan limits faster, need more RAM and CPU (each has its own worktree and builds), and mean more reviews and merge conflicts. Run anyway?",
        "Run anyway",
      );
      if (!ok) return;
    }
    await ps.run(stepId, limitReached);
  }

  async function continueConversation(e: MouseEvent) {
    e.stopPropagation();
    if (!ps.projectId || !ps.plan) return;
    try {
      const info = await stepConversationContinue({
        projectId: ps.projectId,
        planId: ps.plan.id,
        step: stepId,
      });
      ss.apply(info);
      ps.showTerminal(info.id);
    } catch (err) {
      ps.error = err instanceof Error ? err.message : String(err);
    }
  }
</script>

{#if state === "ready"}
  <span class="run-row">
    <button
      class="primary"
      disabled={blocked || !!hold}
      title={blocked
        ? "Fix the plan errors first"
        : (hold ?? "Start this step in its own worktree")}
      onclick={run}
    >
      {limitReached ? "Run anyway" : "Run"}
    </button>
    {#if limitReached}<Term term="Run anyway" />{/if}
  </span>
{:else if live}
  <button
    onclick={(e) => {
      e.stopPropagation();
      ps.showTerminal(live.id);
    }}
  >
    Show terminal
  </button>
{/if}
{#if canContinue(branch, live)}
  <button
    disabled={!!hold}
    title={hold ??
      "Reopen this step's last agent conversation in its worktree, e.g. to fix what the orchestrator found"}
    onclick={continueConversation}
  >
    Continue step {stepId} conversation
  </button>
{/if}

<style>
  .run-row {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    align-self: flex-start;
  }
  button {
    align-self: flex-start;
    margin-top: 2px;
  }
</style>
