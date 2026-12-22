<script lang="ts">
  import { commitPanel } from "$lib/stores/commitPanel.svelte";
  import { gitStore as gs } from "$lib/stores/git.svelte";
  import { gitRemoteStore as gr } from "$lib/stores/gitRemote.svelte";
  import type { Project } from "$lib/types";
  import BranchDetail from "./BranchDetail.svelte";
  import BranchTree from "./BranchTree.svelte";
  import CommitDetail from "./CommitDetail.svelte";
  import GitGraph from "./GitGraph.svelte";
  import NotCloned from "./NotCloned.svelte";
  import RemoteBranches from "./RemoteBranches.svelte";
  import RemoteDetail from "./RemoteDetail.svelte";
  import WorkChanges from "./WorkChanges.svelte";

  let {
    project,
    notCloned,
    running,
  }: { project: Project; notCloned: boolean; running: boolean } = $props();

  let selected = $derived(
    gs.snapshot?.branches.find((b) => b.name === gs.selected),
  );
  $effect(() => commitPanel.prune());
</script>

<div class="main">
  <div class="list">
    {#if gs.snapshot}<WorkChanges {project} />{/if}
    {#if gs.snapshot && gs.mode === "graph"}
      <GitGraph commits={gs.graph} snapshot={gs.snapshot} />
    {:else if gs.snapshot}
      <BranchTree snapshot={gs.snapshot} />
      <RemoteBranches overview={gr.overview} now={gs.snapshot.takenAtMs} />
    {:else if notCloned}
      <NotCloned {project} {running} />
    {:else if !gs.error}
      <p class="empty">Reading branches…</p>
    {/if}
  </div>
  {#if commitPanel.commit}
    <CommitDetail commit={commitPanel.commit} />
  {:else if selected}
    <BranchDetail branch={selected} {project} />
  {:else if gr.selectedBranch}
    <RemoteDetail
      branch={gr.selectedBranch}
      base={gr.overview?.base ?? null}
      {project}
    />
  {/if}
</div>

<style>
  .main {
    flex: 1;
    min-height: 0;
    display: flex;
    margin: 0 -16px;
    border-top: 1px solid var(--border);
  }
  .list {
    flex: 1;
    min-width: 0;
    overflow: auto;
    padding: 8px;
  }
  .empty {
    color: var(--text-muted);
    padding: 8px;
  }
</style>
