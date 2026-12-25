<script lang="ts">
  import SummaryLine from "$lib/components/SummaryLine.svelte";
  import { buildTree } from "$lib/logic/branchTree";
  import { summariesStore } from "$lib/stores/summaries.svelte";
  import type { RepoSnapshot } from "$lib/types";
  import BranchRow from "./BranchRow.svelte";

  let { snapshot }: { snapshot: RepoSnapshot } = $props();

  let rows = $derived(buildTree(snapshot.branches, snapshot.defaultBranch));
  let firstOrphan = $derived(rows.findIndex((r) => r.orphan));
</script>

<div class="tree" role="list" aria-label="Branches" data-learn="git.branches">
  {#each rows as row, i (row.branch.name)}
    {#if i === firstOrphan}
      <h4 title="The base could not be found among the local branches">
        No base
      </h4>
    {/if}
    <div role="listitem">
      <BranchRow branch={row.branch} depth={row.depth} />
      <div class="sum" style="--depth: {row.depth}">
        <SummaryLine view={summariesStore.of(row.branch)} />
      </div>
    </div>
  {/each}
</div>

<style>
  .tree {
    display: flex;
    flex-direction: column;
    gap: 1px;
  }
  h4 {
    margin: 12px 10px 4px;
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-muted);
  }
  .sum {
    padding: 0 10px 2px calc(10px + var(--depth) * 18px);
  }
  .sum:empty {
    display: none;
  }
</style>
