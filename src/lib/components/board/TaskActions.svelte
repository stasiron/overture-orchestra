<script lang="ts">
  import { confirmWarning } from "$lib/api/dialog";
  import type { TaskState } from "$lib/logic/board";
  import { runHold } from "$lib/logic/runHold";
  import { plansStore as ps } from "$lib/stores/plans.svelte";
  import { sessionsStore as ss } from "$lib/stores/sessions.svelte";
  import type { SessionInfo } from "$lib/types";

  let {
    stepId,
    state,
    live,
    limitReached,
    blocked,
  }: {
    stepId: number;
    state: TaskState;
    live: SessionInfo | undefined;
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
</script>

{#if state === "ready"}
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

<style>
  button {
    align-self: flex-start;
    margin-top: 2px;
  }
</style>
