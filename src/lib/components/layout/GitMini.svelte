<script lang="ts">
  import { countDots } from "$lib/logic/gitMini";
  import { miniGraph } from "$lib/logic/gitMiniGraph";
  import { miniTree } from "$lib/logic/gitMiniTree";
  import { branchesStore as bs } from "$lib/stores/branches.svelte";
  import { configStore } from "$lib/stores/config.svelte";
  import { plansStore } from "$lib/stores/plans.svelte";
  import { sessionsStore } from "$lib/stores/sessions.svelte";
  import { untrack } from "svelte";
  import GitMiniHeader from "./GitMiniHeader.svelte";
  import GitMiniRow from "./GitMiniRow.svelte";
  import GitMiniTree from "./GitMiniTree.svelte";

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
  let snaps = $derived(bs.of(projectId));
  let graph = $derived(miniGraph(snaps, plans, sessions));
  let tree = $derived(miniTree(snaps));
  let dots = $derived(countDots(graph.counts));
  let cleaned = $derived(projectId === bs.projectId ? bs.cleaned : []);
  let view = $derived(configStore.config?.ui.gitMiniView ?? "graph");
  /** Changes when a session of the project starts, ends or changes state. */
  let pulse = $derived(sessions.map((s) => `${s.id}:${s.status}`).join(","));

  const openGit = () => (plansStore.view = "git");

  async function setView(next: "graph" | "tree") {
    const cfg = configStore.config;
    if (!cfg || cfg.ui.gitMiniView === next) return;
    try {
      await configStore.save({ ...cfg, ui: { ...cfg.ui, gitMiniView: next } });
    } catch {
      // Keep the mini-Git switcher responsive even if saving fails.
    }
  }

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

{#if graph.rows.length || tree.rows.length || cleaned.length}
  <section class="mini" aria-label="Branches">
    <GitMiniHeader {dots} {cleaned} {view} onchange={setView} />
    {#if view === "tree"}
      <GitMiniTree {tree} onopen={openGit} />
    {:else}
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
