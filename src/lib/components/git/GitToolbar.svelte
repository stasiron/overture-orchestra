<script lang="ts">
  import { repoLabel } from "$lib/logic/repos";
  import { gitStore as gs } from "$lib/stores/git.svelte";

  let {
    onrefresh,
    oncleanup,
  }: { onrefresh: () => void; oncleanup: () => void } = $props();
</script>

<div class="toolbar">
  {#if gs.repos.length > 1}
    <div class="segmented" role="group" aria-label="Repository">
      {#each gs.repos as r (r)}
        <button class:on={gs.repo === r} onclick={() => gs.chooseRepo(r)}>
          {repoLabel(r)}
        </button>
      {/each}
    </div>
  {/if}
  <button onclick={onrefresh} disabled={gs.loading}>
    {gs.loading ? "Refreshing…" : "Refresh"}
  </button>
  <div class="segmented" role="group" aria-label="Show branches as">
    <button class:on={gs.mode === "graph"} onclick={() => (gs.mode = "graph")}>
      Graph
    </button>
    <button class:on={gs.mode === "list"} onclick={() => (gs.mode = "list")}>
      List
    </button>
  </div>
  <span class="spacer"></span>
  <button
    title="Remove merged 2o/… branches and their worktrees"
    onclick={oncleanup}
  >
    Clean up…
  </button>
</div>

<style>
  .toolbar {
    display: flex;
    gap: 8px;
    align-items: center;
  }
  .spacer {
    flex: 1;
  }
</style>
