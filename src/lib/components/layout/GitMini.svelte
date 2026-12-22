<script lang="ts">
  import { countDots, miniCounts } from "$lib/logic/gitMini";
  import { miniTree } from "$lib/logic/gitMiniTree";
  import { miniCommitGraph } from "$lib/logic/miniCommitGraph";
  import { branchesStore as bs } from "$lib/stores/branches.svelte";
  import { commitPanel } from "$lib/stores/commitPanel.svelte";
  import { configStore } from "$lib/stores/config.svelte";
  import { gitStore } from "$lib/stores/git.svelte";
  import { plansStore } from "$lib/stores/plans.svelte";
  import { sessionsStore } from "$lib/stores/sessions.svelte";
  import { untrack } from "svelte";
  import GitMiniGraph from "./GitMiniGraph.svelte";
  import GitMiniHeader from "./GitMiniHeader.svelte";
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
  let commits = $derived(bs.graphOf(projectId));
  let graphSnap = $derived(snaps.find((s) => s.repo === bs.graphRepo));
  let defaultHead = $derived(
    graphSnap?.branches.find((b) => b.name === graphSnap.defaultBranch)?.head,
  );
  let commitGraph = $derived(miniCommitGraph(commits, defaultHead));
  let tree = $derived(miniTree(snaps));
  let dots = $derived(countDots(miniCounts(snaps, plans)));
  let cleaned = $derived(projectId === bs.projectId ? bs.cleaned : []);
  let view = $derived(configStore.config?.ui.gitMiniView ?? "graph");
  /** Changes when a session of the project starts, ends or changes state. */
  let pulse = $derived(sessions.map((s) => `${s.id}:${s.status}`).join(","));

  async function openGit(hash?: string) {
    const id = projectId;
    const repo = bs.graphRepo;
    if (id && hash) {
      if (gitStore.projectId !== id || !gitStore.snapshot) {
        await gitStore.open(id);
      }
      if (gitStore.repo !== repo) await gitStore.chooseRepo(repo);
      // The mini graph may be newer than the graph of the Git tab.
      if (!gitStore.graph.some((c) => c.hash === hash)) {
        await gitStore.refresh();
      }
      if (projectId !== id) return;
      commitPanel.show(hash);
    }
    plansStore.view = "git";
  }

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

{#if commitGraph.dots.length || dots.length || tree.rows.length || cleaned.length}
  <section class="mini" aria-label="Branches">
    <GitMiniHeader {dots} {cleaned} {view} onchange={setView} />
    {#if view === "tree"}
      <GitMiniTree {tree} onopen={() => openGit()} />
    {:else}
      <GitMiniGraph graph={commitGraph} snapshot={graphSnap} onopen={openGit} />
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
</style>
