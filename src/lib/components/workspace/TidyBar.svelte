<script lang="ts">
  import { confirmWarning } from "$lib/api/dialog";
  import Term from "$lib/components/ui/Term.svelte";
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
  let here = $derived(
    ss.inTerminals.filter((s) => s.projectId === project.id).length,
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

{#if ss.inTerminals.length > 0}
  <div class="tidy" role="toolbar" aria-label="Terminals">
    <div class="segmented" role="group" aria-label="Show terminals of">
      <button
        class:on={ss.scope === "project"}
        onclick={() => (ss.scope = "project")}
      >
        This project <span class="count">{here}</span>
      </button>
      <button class:on={ss.scope === "all"} onclick={() => (ss.scope = "all")}>
        All projects <span class="count">{ss.inTerminals.length}</span>
      </button>
    </div>
    {#if idleIds.length > 0}
      <span class="pair">
        <button
          title="Hide terminals that are not running (they stay open)"
          onclick={() => ss.hide(idleIds)}
        >
          Hide idle
        </button>
        <Term term="Hide idle" />
      </span>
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
      <span class="pair">
        <button
          class="danger"
          title="Close terminals of steps already merged into the plan"
          onclick={closeMerged}
        >
          Close merged ({merged.length})
        </button>
        <Term term="Close merged" />
      </span>
    {/if}
  </div>
{/if}

<style>
  .tidy {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 8px;
    margin-bottom: 8px;
    flex: none;
  }
  .pair {
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }
  button {
    font-size: 12px;
    padding: 3px 10px;
    white-space: nowrap;
  }
  .count {
    margin-left: 2px;
    color: var(--text-muted);
  }
  .hidden-btn {
    background: var(--bg-selected);
    color: var(--text);
  }
  button.danger:hover {
    background: var(--danger-bg);
  }
</style>
