<script lang="ts">
  import { confirmWarning } from "$lib/api/dialog";
  import {
    hiddenSessions,
    idleToHide,
    mergedTaskSessions,
  } from "$lib/logic/terminalsTidy";
  import { branchesStore } from "$lib/stores/branches.svelte";
  import { plansStore as ps } from "$lib/stores/plans.svelte";
  import { sessionsStore as ss } from "$lib/stores/sessions.svelte";
  import type { Project } from "$lib/types";

  let { project }: { project: Project } = $props();

  let scoped = $derived(ss.scoped(project.id));
  let idleIds = $derived(idleToHide(scoped, ss.hidden));
  let hidden = $derived(hiddenSessions(scoped, ss.hidden));
  let merged = $derived(
    mergedTaskSessions(scoped, ps.plans, ps.projectId ?? undefined),
  );
  let show = $derived(
    idleIds.length > 0 || hidden.length > 0 || merged.length > 0,
  );

  async function closeMerged() {
    const list = merged;
    if (!list.length) return;
    const ok = await confirmWarning(
      `Close ${list.length} terminal${list.length === 1 ? "" : "s"} for steps already merged into the plan? Conversations stay in History.`,
      "Close merged terminals",
    );
    if (!ok) return;
    await Promise.all(list.map((s) => ss.close(s.id)));
    branchesStore.load(project.id);
  }
</script>

{#if show}
  <div class="tidy" role="toolbar" aria-label="Tidy terminals">
    {#if idleIds.length > 0}
      <button
        title="Hide terminals that are not running (they stay open)"
        onclick={() => ss.hide(idleIds)}
      >
        Hide idle
      </button>
    {/if}
    {#if hidden.length > 0}
      <button
        class="hidden-btn"
        title="Show hidden terminals"
        onclick={() => ss.unhide(hidden.map((s) => s.id))}
      >
        Hidden ({hidden.length})
      </button>
    {/if}
    {#if merged.length > 0}
      <button
        class="danger"
        title="Close terminals of steps already merged into the plan"
        onclick={closeMerged}
      >
        Close merged ({merged.length})
      </button>
    {/if}
  </div>
{/if}

<style>
  .tidy {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 8px;
    flex: none;
  }
  button {
    font-size: 12px;
    padding: 3px 10px;
  }
  .hidden-btn {
    background: var(--bg-selected);
    color: var(--text);
  }
  button.danger:hover {
    background: var(--danger-bg);
  }
</style>
