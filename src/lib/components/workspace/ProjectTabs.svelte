<script lang="ts">
  import { openChecksCount } from "$lib/logic/checks";
  import { projectTabs, type TabId } from "$lib/logic/projectAi";
  import { checksStore as cs } from "$lib/stores/checks.svelte";
  import { plansStore as ps } from "$lib/stores/plans.svelte";
  import { sessionsStore as ss } from "$lib/stores/sessions.svelte";
  import type { Project } from "$lib/types";

  let { project }: { project: Project } = $props();

  let here = $derived(
    ss.inTerminals.filter((s) => s.projectId === project.id).length,
  );
  let openChecks = $derived(openChecksCount(ps.plans, cs.marks));

  const LABELS: Record<TabId, string> = {
    board: "Board",
    terminals: "Terminals",
    git: "Git",
    map: "Map",
    checks: "Checks",
    deploy: "Deployments",
    history: "History",
  };

  /** `count: null` = no number next to the label. */
  let tabs = $derived(
    projectTabs(project.hideAi).map((id) => ({
      id,
      label: LABELS[id],
      count:
        id === "terminals" ? here : id === "checks" ? openChecks || null : null,
    })),
  );
</script>

<div class="segmented" role="group" aria-label="View">
  {#each tabs as t (t.id)}
    <button
      class:on={ps.view === t.id}
      data-learn="tab.{t.id}"
      onclick={() => (ps.view = t.id)}
    >
      {t.label}{#if t.count !== null}
        <span class="count">{t.count}</span>{/if}
    </button>
  {/each}
</div>

<style>
  /* Never wraps: when even the short bar is too wide, the tabs scroll. */
  .segmented {
    min-width: 0;
    overflow-x: auto;
    scrollbar-width: none;
  }
  button {
    flex: none;
    white-space: nowrap;
  }
  .count {
    margin-left: 4px;
    color: var(--text-muted);
    font-size: 12px;
  }
  /* Measured on the project bar (its container). */
  @container (max-width: 980px) {
    button {
      padding: 4px 8px;
    }
  }
</style>
