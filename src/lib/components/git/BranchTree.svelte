<script lang="ts">
  import { buildTree } from "$lib/logic/branchTree";
  import type { RepoSnapshot } from "$lib/types";
  import BranchRow from "./BranchRow.svelte";

  let { snapshot }: { snapshot: RepoSnapshot } = $props();

  let rows = $derived(buildTree(snapshot.branches, snapshot.defaultBranch));
  let firstOrphan = $derived(rows.findIndex((r) => r.orphan));
</script>

<div class="tree" role="list" aria-label="Branches">
  {#each rows as row, i (row.branch.name)}
    {#if i === firstOrphan}
      <h4 title="The base could not be found among the local branches">
        No base
      </h4>
    {/if}
    <div role="listitem">
      <BranchRow branch={row.branch} depth={row.depth} />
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
</style>
