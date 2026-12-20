<script lang="ts">
  import { countDots } from "$lib/logic/gitMini";
  import { miniGraph } from "$lib/logic/gitMiniGraph";
  import { branchesStore as bs } from "$lib/stores/branches.svelte";
  import { configStore } from "$lib/stores/config.svelte";
  import { plansStore } from "$lib/stores/plans.svelte";
  import { sessionsStore } from "$lib/stores/sessions.svelte";
  import { untrack } from "svelte";
  import GitMiniRow from "./GitMiniRow.svelte";

  const REFRESH_MS = 30_000;

  let projectId = $derived(
    configStore.view === "project" ? configStore.selectedId : null,
  );
  let plans = $derived(
    projectId && projectId === plansStore.projectId ? plansStore.plans : [],
  );
  let sessions = $derived(
    sessionsStore.list.filter((s) => s.projectId === projectId),
  );
  let graph = $derived(miniGraph(bs.of(projectId), plans, sessions));
  let dots = $derived(countDots(graph.counts));
  let cleaned = $derived(projectId === bs.projectId ? bs.cleaned : []);
  /** Changes when a session of the project starts, ends or changes state. */
  let pulse = $derived(sessions.map((s) => `${s.id}:${s.status}`).join(","));

  const openGit = () => (plansStore.view = "git");

  $effect(() => {
    const id = projectId;
    void pulse;
    if (!id) {
      untrack(() => bs.clear());
      return;
    }
    untrack(() => bs.load(id));
    const timer = setInterval(() => untrack(() => bs.load(id)), REFRESH_MS);
    return () => clearInterval(timer);
  });
</script>

{#if graph.rows.length || cleaned.length}
  <section class="mini" aria-label="Branches">
    <header class="head">
      <div class="counts">
        {#each dots as d (d.key)}
          <span class="count" title={d.title}>
            <span class="dot" style:background={d.color}></span>
            {d.count}
          </span>
        {/each}
      </div>
      {#if cleaned.length}
        <span
          class="cleaned"
          title={`Removed ${cleaned.length} merged step branch${cleaned.length === 1 ? "" : "es"}:\n${cleaned.join("\n")}`}
        >
          <svg width="11" height="11" viewBox="0 0 12 12" aria-hidden="true">
            <path
              d="M2.5 3.5 H9.5 M4.5 3.5 V2 H7.5 V3.5 M3.5 3.5 L4 10 H8 L8.5 3.5"
            />
          </svg>
          {cleaned.length}
        </span>
      {/if}
    </header>
    {#each graph.rows as row (row.key)}
      <GitMiniRow {row} onopen={openGit} />
    {/each}
    {#if graph.moreRows > 0}
      <button
        type="button"
        class="more-rows"
        title={`${graph.moreRows} more in Git`}
        onclick={openGit}
      >
        +{graph.moreRows}
      </button>
    {/if}
  </section>
{/if}

<style>
  .mini {
    margin: 10px 8px 8px;
    padding: 7px 7px 6px;
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .head,
  .counts {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .counts {
    flex-wrap: wrap;
    gap: 7px;
  }
  .count,
  .cleaned {
    display: inline-flex;
    align-items: center;
    gap: 3px;
    font-size: 11px;
    line-height: 1;
    color: var(--text-muted);
    font-variant-numeric: tabular-nums;
  }
  .dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    flex: none;
  }
  .cleaned {
    gap: 2px;
    margin-left: auto;
    flex: none;
  }
  .cleaned svg {
    fill: none;
    stroke: currentColor;
    stroke-width: 1.2;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .more-rows {
    align-self: flex-start;
    border: none;
    background: transparent;
    color: var(--text-muted);
    font-size: 11px;
    padding: 0 4px;
  }
  .more-rows:hover {
    background: var(--bg-elevated);
    color: var(--text);
  }
</style>
