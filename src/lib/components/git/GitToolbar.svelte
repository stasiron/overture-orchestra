<script lang="ts">
  import { githubBadge } from "$lib/logic/gitLabels";
  import { repoLabel } from "$lib/logic/repos";
  import { gitStore as gs } from "$lib/stores/git.svelte";

  let {
    githubEnabled,
    onrefresh,
    oncleanup,
  }: { githubEnabled: boolean; onrefresh: () => void; oncleanup: () => void } =
    $props();

  let badge = $derived(githubBadge(gs.github));
  const choose = async (repo: string) => {
    await gs.chooseRepo(repo);
    await gs.loadPrs(githubEnabled);
  };
</script>

<div class="toolbar">
  {#if gs.repos.length > 1}
    <div class="segmented" role="group" aria-label="Repository">
      {#each gs.repos as r (r)}
        <button class:on={gs.repo === r} onclick={() => choose(r)}>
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
  {#if gs.mode === "graph"}
    <div class="segmented" role="group" aria-label="Graph branches">
      <button
        class:on={!gs.includeRemote}
        onclick={() => gs.setIncludeRemote(false)}
      >
        Local
      </button>
      <button
        class:on={gs.includeRemote}
        onclick={() => gs.setIncludeRemote(true)}
      >
        All
      </button>
    </div>
  {/if}
  <span class="spacer"></span>
  <span class="gh" class:ok={badge.ok} title={badge.hint}>{badge.text}</span>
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
  .gh {
    font-size: 12px;
    padding: 2px 10px;
    border-radius: 999px;
    color: var(--text-muted);
    background: var(--bg-elevated);
  }
  .gh.ok {
    color: var(--state-done);
  }
  .spacer {
    flex: 1;
  }
</style>
