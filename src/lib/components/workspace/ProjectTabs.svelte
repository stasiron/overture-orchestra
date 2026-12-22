<script lang="ts">
  import { openChecksCount } from "$lib/logic/checks";
  import { checksStore as cs } from "$lib/stores/checks.svelte";
  import { plansStore as ps } from "$lib/stores/plans.svelte";
  import { sessionsStore as ss } from "$lib/stores/sessions.svelte";
  import type { Project } from "$lib/types";

  let { project }: { project: Project } = $props();

  let here = $derived(
    ss.inTerminals.filter((s) => s.projectId === project.id).length,
  );
  let openChecks = $derived(openChecksCount(ps.plans, cs.marks));

  /** `count: null` = no number next to the label. */
  let tabs = $derived([
    { id: "board", label: "Board", count: null },
    { id: "terminals", label: "Terminals", count: here },
    { id: "git", label: "Git", count: null },
    { id: "map", label: "Map", count: null },
    { id: "checks", label: "Checks", count: openChecks || null },
    { id: "deploy", label: "Deployments", count: null },
    { id: "history", label: "History", count: null },
  ] as const);
</script>

<div class="segmented" role="group" aria-label="View">
  {#each tabs as t (t.id)}
    <button class:on={ps.view === t.id} onclick={() => (ps.view = t.id)}>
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
